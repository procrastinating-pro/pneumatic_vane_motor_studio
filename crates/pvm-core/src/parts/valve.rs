//! Zintegrowany zawór obrotowy LEWO–STOP–PRAWO w tylnej pokrywie i gniazdo szybkozłączki.
//!
//! [ZAŁ.] Cały moduł jest spoza zwiad.pdf (rozszerzenie użytkownika). Z PDF pochodzi tylko
//! zapotrzebowanie na powietrze (wzór 6) i przeliczenie na strumień rzeczywisty (wzór 18):
//!
//! ```text
//! Q_rzecz = Q_air / Π = V_g · (n_opt/60) · ε_fill · k_leak      [m³/s przy ciśnieniu wlotu]
//! v_port  = Q_rzecz / (π · d_przelot² / 4)                       ≤ 25 m/s (AUTO), > 30 m/s = dławienie
//! ```
//!
//! n_opt to punkt mocy maksymalnej — największy pobór pod obciążeniem; tak samo liczy go
//! zwiad.pdf przy sprawdzaniu węża (wzory 6, 18). Na biegu jałowym n₀ silnik bez obciążenia
//! dławi się na własnym dolocie d_in, więc V_g·n₀ zawyżałoby pobór dwukrotnie. Π skraca się,
//! bo Q_air (FAD) rośnie z ciśnieniem tak samo, jak maleje objętość sprężonego powietrza.
//!
//! Zawór: suwak obrotowy (bębenek) o osi równoległej do osi silnika, porty P/A/B na jednym
//! poziomie (P = 0°, A = +90°, B = −90° w układzie zaworu), obrót ±45°:
//! - kieszeń na obwodzie suwaka, kąty −(45° + w) … +(45° + w): łączy P z A (PRAWO) albo z B (LEWO),
//!   w STOP styka się tylko z P (zaślepiony);
//! - 4 otwory wydechowe ±90°, ±135° do osiowego kanału wydechu (wylot przez pokrętło):
//!   STOP — A i B na wydech; PRAWO — B; LEWO — A.

use std::f64::consts::PI;

use serde::{Deserialize, Serialize};

use crate::diagnostics::{DiagCode, Diagnostic, Diagnostics, Severity};
use crate::input::{PortSize, ValveInput};
use crate::parts::catalog::oring_id_range_mm;
use crate::parts::sealing::{GrooveDims, dynamic_groove, static_groove};

/// Zarys gwintu walcowego.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThreadForm {
    /// ISO 261/965, kąt 60°.
    Metric,
    /// BSPP (ISO 228-1, Whitworth), kąt 55°.
    Bspp,
}

impl ThreadForm {
    /// Kąt zarysu [°].
    pub fn angle_deg(self) -> f64 {
        match self {
            ThreadForm::Metric => 60.0,
            ThreadForm::Bspp => 55.0,
        }
    }
    /// Średnica wewnętrzna gwintu wewnętrznego D₁ = D − k·P.
    pub fn minor_d(self, d: f64, p: f64) -> f64 {
        match self {
            ThreadForm::Metric => d - 1.082_532 * p,
            ThreadForm::Bspp => d - 1.280_654 * p,
        }
    }
}

/// Wiersz tablicy gniazd szybkozłączek. Wymiary w [m].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PortThread {
    pub size: PortSize,
    pub form: ThreadForm,
    /// Średnica nominalna (zewnętrzna) gwintu D.
    pub d_major: f64,
    /// Skok P.
    pub pitch: f64,
    /// Długość gwintu w gnieździe (gwint szybkozłączki + zapas).
    pub depth: f64,
    /// Minimalna ścianka bossu wokół gwintu (druk 3D).
    pub boss_wall: f64,
    /// Przelot szybkozłączki = minimalna średnica kanałów zaworu.
    pub bore: f64,
    /// Średnica zewnętrzna węża do szybkozłączki wtykowej.
    pub tube_od: f64,
    /// Średnica obrysu korpusu szybkozłączki (wolne miejsce wokół gniazda).
    pub body_d: f64,
}

#[allow(clippy::too_many_arguments)] // wiersz tablicy
const fn row(size: PortSize, form: ThreadForm, d: f64, p: f64, depth: f64, wall: f64, bore: f64, tube: f64, body: f64) -> PortThread {
    PortThread {
        size,
        form,
        d_major: d * 1e-3,
        pitch: p * 1e-3,
        depth: depth * 1e-3,
        boss_wall: wall * 1e-3,
        bore: bore * 1e-3,
        tube_od: tube * 1e-3,
        body_d: body * 1e-3,
    }
}

/// [ZAŁ.] Tablica gniazd: gwint ISO 261 / ISO 228-1, przeloty i obrysy typowych szybkozłączek wtykowych.
pub const PORT_THREADS: [PortThread; 5] = [
    //        rozmiar          zarys            D       P      gł.   ścianka przelot wąż  obrys
    row(PortSize::M5, ThreadForm::Metric, 5.000, 0.800, 5.0, 4.0, 2.5, 4.0, 10.0),
    row(PortSize::G1_8, ThreadForm::Bspp, 9.728, 0.907, 8.0, 4.0, 4.0, 6.0, 15.0),
    row(PortSize::G1_4, ThreadForm::Bspp, 13.157, 1.337, 11.0, 5.0, 6.0, 8.0, 18.5),
    row(PortSize::G3_8, ThreadForm::Bspp, 16.662, 1.337, 12.0, 6.0, 8.0, 10.0, 22.0),
    row(PortSize::G1_2, ThreadForm::Bspp, 20.955, 1.814, 14.0, 7.5, 10.0, 12.0, 26.0),
];

/// Prędkość w przelocie, do której AUTO dobiera gniazdo [m/s].
pub const V_PORT_DESIGN: f64 = 25.0;
/// Powyżej tej prędkości przelot dławi silnik [m/s].
pub const V_PORT_MAX: f64 = 30.0;
/// Obrót suwaka z STOP do PRAWO/LEWO [°].
pub const VALVE_TURN_DEG: f64 = 45.0;
/// Największy półkąt portu na obwodzie suwaka [°] — zostawia ≥ 15° przylgi między portami.
pub const PORT_HALF_ANGLE_MAX_DEG: f64 = 15.0;
/// Ścianka między dnem kieszeni a kanałem wydechu w suwaku [m].
const SPOOL_WEB: f64 = 1.6e-3;
/// Najmniejsza średnica suwaka [m] (O-ringi i pokrętło).
const SPOOL_D_MIN: f64 = 10.0e-3;
/// Wysokość kieszeni względem średnicy kanału (szersza niż port, żeby pole przelotu ≥ π·d²/4).
const POCKET_HEIGHT_K: f64 = 1.5;
/// Grubość sznura O-ringów czołowych kanałów A/B [m].
const FACE_CS: f64 = 1.5e-3;

impl PortSize {
    pub fn label(self) -> &'static str {
        match self {
            PortSize::Auto => "AUTO",
            PortSize::M5 => "M5",
            PortSize::G1_8 => "G1/8",
            PortSize::G1_4 => "G1/4",
            PortSize::G3_8 => "G3/8",
            PortSize::G1_2 => "G1/2",
        }
    }
    pub fn thread(self) -> Option<&'static PortThread> {
        PORT_THREADS.iter().find(|t| t.size == self)
    }
}

/// O-ring metryczny wybrany z katalogu wraz z rowkiem.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ORingPick {
    pub id: f64,
    pub cs: f64,
    pub groove: GrooveDims,
    /// Naciąg montażowy na dnie rowka (suwak) albo 0 (rowek czołowy).
    pub stretch: f64,
    pub qty: u32,
}

/// Wynik doboru zaworu i gniazda szybkozłączki.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ValveDesign {
    pub port: PortThread,
    /// Rozmiar dobrany automatycznie (AUTO), a nie wymuszony.
    pub auto: bool,
    /// Średnica wewnętrzna gwintu D₁ [m].
    pub thread_minor: f64,
    /// Luz promieniowy gwintu drukowanego [m].
    pub thread_clearance: f64,
    /// Kierunek gwintu gniazda.
    pub thread_hand: crate::input::ThreadHand,
    /// Fazowanie wejścia gwintu 45° (szerokość) [m].
    pub chamfer: f64,
    /// Ścianka bossu wokół gwintu: max(tablica, 0.35·D) [m].
    pub boss_wall: f64,
    /// Zapotrzebowanie maksymalne pod obciążeniem (n_opt): FAD [m³/s] i rzeczywiste przy ciśnieniu wlotu [m³/s].
    pub q_max_fad: f64,
    pub q_max_actual: f64,
    /// Prędkość w przelocie szybkozłączki przy n_opt [m/s].
    pub v_port: f64,
    /// Średnica kanałów zaworu (P, A, B, wydech) = przelot szybkozłączki [m].
    pub channel_d: f64,
    /// Średnica suwaka (otwór korpusu nominalnie) [m].
    pub spool_d: f64,
    /// Półkąt portu na obwodzie suwaka [°].
    pub port_half_angle_deg: f64,
    /// Kieszeń P→A/B: wysokość osiowa i głębokość promieniowa [m].
    pub pocket_h: f64,
    pub pocket_depth: f64,
    /// Pole przekroju kieszeni (z fazą 45° od strony stropu) [m²] — ≥ pole przelotu.
    pub pocket_area: f64,
    /// Kanał wydechu w osi suwaka [m].
    pub exhaust_d: f64,
    /// O-ringi suwaka (2 szt., rowek dynamiczny na suwaku).
    pub spool_oring: ORingPick,
    /// O-ringi czołowe kanałów A/B na styku stator–pokrywa (2 szt., rowek statyczny).
    pub face_oring: ORingPick,
    /// Promień korpusu zaworu wokół osi suwaka (obrys pokrywy go zawiera) [m]:
    /// R_v + 1.5·d_c + 2 mm — mieszczą się w nim kanały A/B okrążające suwak.
    pub body_r: f64,
    /// Kołek ustalający suwak osiowo (styczny do rowka suwaka): Ø × L [m].
    pub pin_d: f64,
    pub pin_len: f64,
}

/// Rzeczywisty strumień objętości przy ciśnieniu wlotu [m³/s] (wzory 6 i 18).
pub fn max_actual_flow(v_g: f64, n_rpm: f64, eps_fill: f64, k_leak: f64) -> f64 {
    v_g * (n_rpm / 60.0) * eps_fill * k_leak
}

fn area(d: f64) -> f64 {
    PI * d * d / 4.0
}

/// Najmniejsze gniazdo z v ≤ `V_PORT_DESIGN`; `None` gdy nawet największe nie wystarcza.
pub fn auto_port(q_actual: f64) -> Option<&'static PortThread> {
    PORT_THREADS.iter().find(|t| q_actual / area(t.bore) <= V_PORT_DESIGN)
}

fn spool_cs(spool_d: f64) -> f64 {
    if spool_d < 14e-3 {
        1.5e-3
    } else if spool_d < 30e-3 {
        2.0e-3
    } else {
        2.5e-3
    }
}

/// O-ring na suwaku i średnica suwaka: rowek dynamiczny (obrót ręczny), naciąg 4 % na dnie rowka.
/// Średnica suwaka wynika z ID O-ringu: najmniejszy ID, dla którego D_v = 1.04·ID + 2·h ≥ `d_min`.
fn spool_with_oring(d_min: f64) -> Option<(f64, ORingPick)> {
    let cs = spool_cs(d_min);
    let groove = dynamic_groove(cs);
    let (lo, hi) = oring_id_range_mm(cs)?;
    let id_mm = (lo..=hi).map(f64::from).find(|id| id * 1e-3 * 1.04 + 2.0 * groove.depth >= d_min - 1e-9)?;
    let id = id_mm * 1e-3;
    // w górę do 0.05 mm; naciąg liczony z rzeczywistego dna rowka
    let spool_d = ((id * 1.04 + 2.0 * groove.depth) * 2e4).ceil() / 2e4;
    let d_g = spool_d - 2.0 * groove.depth;
    Some((spool_d, ORingPick { id, cs, groove, stretch: (d_g - id) / id, qty: 2 }))
}

/// O-ring czołowy wokół kanału: rowek statyczny, O-ring opiera się o ściankę zewnętrzną
/// (ciśnienie od środka), między kanałem a rowkiem zostaje ≥ 0.8 mm przylgi.
fn face_oring(channel_d: f64) -> Option<ORingPick> {
    let groove = static_groove(FACE_CS);
    let min_id = channel_d + 2.0 * 0.8e-3 + 2.0 * groove.width - 2.0 * FACE_CS;
    let (lo, hi) = oring_id_range_mm(FACE_CS)?;
    let id_mm = (lo..=hi).map(f64::from).find(|id| *id >= min_id * 1e3 - 1e-9)?;
    Some(ORingPick { id: id_mm * 1e-3, cs: FACE_CS, groove, stretch: 0.0, qty: 2 })
}

/// Dobór gniazda, kanałów, suwaka i uszczelnień.
#[allow(clippy::too_many_arguments)]
pub fn design_valve(
    input: &ValveInput,
    v_g: f64,
    n_opt_rpm: f64,
    eps_fill: f64,
    k_leak: f64,
    pi_rob: f64,
    d_ext: f64,
    diags: &mut Diagnostics,
) -> Option<ValveDesign> {
    let q = max_actual_flow(v_g, n_opt_rpm, eps_fill, k_leak);
    let (port, auto) = match input.port {
        PortSize::Auto => match auto_port(q) {
            Some(t) => (*t, true),
            None => (PORT_THREADS[PORT_THREADS.len() - 1], true),
        },
        forced => (*forced.thread()?, false),
    };
    let v = q / area(port.bore);
    if v > V_PORT_MAX {
        diags.push(
            Diagnostic::new(
                DiagCode::PortVelocityHigh,
                Severity::Warning,
                format!(
                    "Gniazdo {}: prędkość w przelocie Ø{:.1} mm {:.0} m/s > {:.0} m/s — szybkozłączka dławi silnik w punkcie mocy maksymalnej{}",
                    port.size.label(),
                    port.bore * 1e3,
                    v,
                    V_PORT_MAX,
                    if auto { " (nawet największe gniazdo z tablicy jest za małe)" } else { "; wybierz większy rozmiar albo AUTO" }
                ),
                "[ZAŁ.] zawór: v_port ≤ 25–30 m/s",
            )
            .with_values(v, V_PORT_MAX),
        );
    } else if v > V_PORT_DESIGN {
        diags.push(
            Diagnostic::new(
                DiagCode::PortVelocityHigh,
                Severity::Info,
                format!("Gniazdo {}: prędkość w przelocie {:.0} m/s (zalecane ≤ {:.0} m/s)", port.size.label(), v, V_PORT_DESIGN),
                "[ZAŁ.] zawór: v_port ≤ 25–30 m/s",
            )
            .with_values(v, V_PORT_DESIGN),
        );
    }

    let d_c = port.bore;
    let a_c = area(d_c);
    // Kieszeń: przekrój trapezowy (strop sfazowany 45°): A = h·H − h²/2 ≥ π·d²/4.
    let pocket_h = POCKET_HEIGHT_K * d_c;
    let pocket_depth = pocket_h - (pocket_h * pocket_h - 2.0 * a_c).sqrt();
    let pocket_area = pocket_depth * pocket_h - pocket_depth * pocket_depth / 2.0;
    let exhaust_d = d_c;
    // Suwak: port mieści się w półkącie 15°, a pod kieszenią zostaje ścianka do kanału wydechu.
    let r_angle = (d_c / 2.0) / PORT_HALF_ANGLE_MAX_DEG.to_radians().sin();
    let r_web = pocket_depth + exhaust_d / 2.0 + SPOOL_WEB;
    let (spool_d, spool_oring) = spool_with_oring((2.0 * r_angle.max(r_web)).max(SPOOL_D_MIN))?;
    let face_oring = face_oring(d_c)?;
    let pin_d = if spool_d < 20e-3 { 2.0e-3 } else { 3.0e-3 };
    // Kołek w ślepym otworze równoległym do osi Y przy x = +R_v (styczny do rowka suwaka):
    // wchodzi od góry pokrywy (y = +X₀ na obrysie korpusu) i sięga za punkt styku o cięciwę
    // zazębienia z rowkiem √(R_v·d) + 0.5 mm.
    let body_r = (spool_d / 2.0 + 1.5 * d_c + 2e-3).max(d_ext / 2.0);
    let half = spool_d / 2.0;
    let x0 = (body_r * body_r - half * half).max(0.0).sqrt();
    let engage = (half * pin_d).sqrt() + 0.5e-3;
    let pin_len = ((x0 + engage) * 1e3).ceil() * 1e-3;
    Some(ValveDesign {
        port,
        auto,
        thread_minor: port.form.minor_d(port.d_major, port.pitch),
        thread_clearance: input.thread_clearance,
        thread_hand: input.thread_hand,
        chamfer: (0.6 * port.pitch).max(0.5e-3),
        boss_wall: port.boss_wall.max(0.35 * port.d_major),
        q_max_fad: q * pi_rob,
        q_max_actual: q,
        v_port: v,
        channel_d: d_c,
        spool_d,
        port_half_angle_deg: ((d_c / 2.0) / (spool_d / 2.0)).asin().to_degrees(),
        pocket_h,
        pocket_depth,
        pocket_area,
        exhaust_d,
        spool_oring,
        face_oring,
        body_r,
        pin_d,
        pin_len,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_picks_smallest_port_below_design_velocity() {
        // 4 mm przelot (G1/8): 25 m/s ↔ 0.314 l/s
        let q = 0.30e-3;
        let t = auto_port(q).map(|t| t.size);
        assert_eq!(t, Some(PortSize::G1_8));
        assert_eq!(auto_port(1e-6).map(|t| t.size), Some(PortSize::M5));
        assert!(auto_port(1.0).is_none());
    }

    #[test]
    fn minor_diameters_match_standards() {
        // ISO 228-1: G1/4 D1 = 11.445 mm; ISO 965: M5 D1 = 4.134 mm
        let g14 = PortSize::G1_4.thread().map(|t| t.form.minor_d(t.d_major, t.pitch));
        assert!(g14.is_some_and(|d| (d - 11.445e-3).abs() < 2e-6));
        let m5 = PortSize::M5.thread().map(|t| t.form.minor_d(t.d_major, t.pitch));
        assert!(m5.is_some_and(|d| (d - 4.134e-3).abs() < 2e-6));
    }

    #[test]
    fn valve_sections_not_smaller_than_fitting_bore() {
        for t in PORT_THREADS {
            let input = ValveInput { enabled: true, port: t.size, thread_clearance: 0.25e-3, ..Default::default() };
            let mut d = Diagnostics::default();
            let v = design_valve(&input, 1e-6, 1000.0, 0.85, 1.4, 7.0, 70e-3, &mut d);
            let Some(v) = v else { panic!("{:?}: brak doboru", t.size) };
            let a = area(t.bore);
            assert!(v.pocket_area >= a * (1.0 - 1e-9), "{:?}", t.size);
            assert!(area(v.exhaust_d) >= a * (1.0 - 1e-9));
            assert!(v.port_half_angle_deg <= PORT_HALF_ANGLE_MAX_DEG + 1e-9);
            // przylga między kieszenią a otworem wydechowym ≥ 15°
            assert!(VALVE_TURN_DEG - 2.0 * v.port_half_angle_deg >= 15.0 - 1e-9);
            assert!((0.02..=0.06).contains(&v.spool_oring.stretch), "{:?}: {}", t.size, v.spool_oring.stretch);
            assert!(v.spool_d / 2.0 - v.pocket_depth - v.exhaust_d / 2.0 >= SPOOL_WEB - 1e-9);
        }
    }
}

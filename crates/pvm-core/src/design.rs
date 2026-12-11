//! Ścieżka (B) z pętlą (C): od D_ext do pełnego raportu projektu.
//!
//! Kolejność: geometria → przepływ i wąż (iteracja) → osiągi → wał → kolizja rowków →
//! przekładnia → łożyska → uszczelnienia → sprężarka → DFM.

use serde::{Deserialize, Serialize};

use crate::diagnostics::{DiagCode, Diagnostic, Diagnostics, Severity};
use crate::dfm::{self, DfmInputs, DfmSheet};
use crate::empirical::SizeClass;
use crate::error::{PvmError, require_non_negative, require_positive};
use crate::gearbox::{self, GearTrain};
use crate::input::{DesignInput, HOSE_SERIES, Hose};
use crate::parts::bearing::{self, BearingRole, BearingSelection};
use crate::parts::catalog::bearing_by_designation;
use crate::parts::sealing::{self, CoverOring, ShaftSeal};
use crate::parts::valve::{self, ValveDesign};
use crate::parts::shaft::{self, ShaftConnection, ShaftSelection};
use crate::physics::flow::{FlowRegime, SpeedLimit};
use crate::physics::geometry::{self, Geometry};
use crate::physics::hose::{self, FrictionModel, SupplyResult};
use crate::physics::performance::Performance;
use crate::physics::scaling::{self, SweepPoint};
use crate::units::{to_bar, to_lpm, to_mm};

/// Granica prędkości w wężu [m/s].
pub const HOSE_V_MAX: f64 = 20.0;
/// Dopuszczalny spadek na wężu jako ułamek p_komp.
pub const HOSE_DROP_MAX_RATIO: f64 = 0.15;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RotorHubCheck {
    /// Promień zajęty przez wał i wpust: d/2 + t_wpust [m].
    pub shaft_radius: f64,
    /// Ścianka piasty r_dno − (d/2 + t_wpust) [m].
    pub hub_wall: f64,
    pub t_hub_min: f64,
    /// Kolizja rowków łopatek z wałem (hub_wall < t_hub_min).
    pub collision: bool,
    /// Materiał między sąsiednimi rowkami [m] (ujemny = nachodzą).
    pub groove_web: f64,
    /// Rowki za blisko siebie (groove_web < t_hub_min) — rotor pęknie albo łopatki się zderzą.
    pub web_too_thin: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CompressorCheck {
    pub q_komp_fad: f64,
    pub deficit: bool,
    /// Czas pracy przerywanej ze zbiornika [s].
    pub run_time: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DesignReport {
    pub input: DesignInput,
    pub size_class: SizeClass,
    pub geometry: Geometry,
    pub supply: SupplyResult,
    /// `None` gdy p_rob ≤ p_th (silnik nie ruszy).
    pub performance: Option<Performance>,
    pub shaft: ShaftSelection,
    pub rotor_hub: RotorHubCheck,
    pub output_shaft: Option<ShaftSelection>,
    pub gearbox: Option<GearTrain>,
    pub bearings_motor: Option<BearingSelection>,
    pub bearings_output: Option<BearingSelection>,
    /// Łożysko satelity dla każdego stopnia (`None` = brak w katalogu).
    pub bearings_planet: Vec<Option<BearingSelection>>,
    pub cover_orings: CoverOring,
    pub shaft_seal: Option<ShaftSeal>,
    /// [ZAŁ.] Zawór rewersyjny z gniazdem szybkozłączki (`None` = wyłączony albo silnik jednokierunkowy).
    pub valve: Option<ValveDesign>,
    pub compressor: Option<CompressorCheck>,
    pub dfm: DfmSheet,
    pub diagnostics: Vec<Diagnostic>,
}

/// [ZAŁ.] Średnica sworznia satelity, gdy w katalogu nie ma łożyska [m].
pub const PLANET_PIN_D_DEFAULT: f64 = 3.0e-3;
/// [ZAŁ.] Luz osiowy kół i jarzm (`gb_ax` w cad/pvm_motor.scad) [m].
pub const GEAR_AXIAL_GAP: f64 = 0.3e-3;

/// Mocowanie satelitów jednego stopnia: sworzeń wciśnięty w jarzmo, satelita na łożysku albo
/// bezpośrednio na sworzniu. Tę samą decyzję podejmuje model CAD (`planet_hk` w pvm_motor.scad).
#[derive(Debug, Clone, PartialEq)]
pub struct PlanetMount {
    /// Łożysko w satelicie — tylko gdy ścianka pod zębami ≥ `PLANET_WALL_MIN` (spec. D24).
    pub bearing: Option<BearingSelection>,
    /// Łożysko z katalogu odrzucone przez zbyt cienką ściankę satelity.
    pub bearing_rejected: Option<BearingSelection>,
    /// Ścianka satelity nad gniazdem łożyska katalogowego [m] (jeśli łożysko istnieje).
    pub wall: Option<f64>,
    /// Średnica sworznia = otwór łożyska z katalogu, a bez katalogu `PLANET_PIN_D_DEFAULT` [m].
    pub pin_d: f64,
    /// Grubość jarzma = długość wcisku sworznia: max(2·t_min,tech, 1.5·d) [m].
    pub carrier_t: f64,
    /// Długość sworznia: wcisk + luz osiowy + szerokość koła [m].
    pub pin_len: f64,
    /// Liczba satelitów (= liczba sworzni).
    pub qty: u32,
}

impl DesignReport {
    /// Mocowanie satelitów dla każdego stopnia przekładni (pusto bez przekładni).
    pub fn planet_mounts(&self) -> Vec<PlanetMount> {
        let Some(train) = &self.gearbox else { return Vec::new() };
        train
            .stages
            .iter()
            .zip(self.input.gear_stages())
            .enumerate()
            .map(|(k, (g, spec))| {
                let catalog = self.bearings_planet.get(k).and_then(Option::as_ref);
                let wall = catalog.map(|b| (g.d_fp - b.outer_d) / 2.0);
                let fits = wall.is_some_and(|w| w >= bearing::PLANET_WALL_MIN - 1e-9);
                let pin_d = catalog.map_or(PLANET_PIN_D_DEFAULT, |b| b.d);
                let carrier_t = (2.0 * self.geometry.t_min_tech).max(1.5 * pin_d);
                PlanetMount {
                    bearing: catalog.filter(|_| fits).cloned(),
                    bearing_rejected: catalog.filter(|_| !fits).cloned(),
                    wall,
                    pin_d,
                    carrier_t,
                    pin_len: carrier_t + GEAR_AXIAL_GAP + spec.b_w,
                    qty: u32::from(spec.n_p),
                }
            })
            .collect()
    }

    pub fn has(&self, code: DiagCode) -> bool {
        self.diagnostics.iter().any(|d| d.code == code)
    }

    pub fn has_with(&self, code: DiagCode, severity: Severity) -> bool {
        self.diagnostics
            .iter()
            .any(|d| d.code == code && d.severity == severity)
    }

    pub fn has_critical(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|d| d.severity == Severity::CriticalError)
    }

    pub fn worst_severity(&self) -> Option<Severity> {
        self.diagnostics.iter().map(|d| d.severity).max()
    }

    /// Krzywa wrażliwości (ścieżka C) względem punktu projektowego p_nom = p_rob.
    pub fn pressure_sweep(
        &self,
        p_from: f64,
        p_to: f64,
        steps: usize,
    ) -> Result<Vec<SweepPoint>, PvmError> {
        let perf = self.performance.as_ref().ok_or_else(|| {
            PvmError::invalid("performance", "silnik nie rusza w punkcie projektowym")
        })?;
        scaling::pressure_sweep(
            perf,
            self.supply.p_rob,
            self.input.motor.coeffs.p_th,
            p_from,
            p_to,
            steps,
        )
    }
}

fn validate(input: &DesignInput) -> Result<(), PvmError> {
    let c = &input.motor.coeffs;
    require_positive("eta_m0", c.eta_m0)?;
    require_non_negative("p_th", c.p_th)?;
    require_positive("k_start", c.k_start)?;
    require_positive("eps_fill", c.eps_fill)?;
    require_positive("k_leak", c.k_leak)?;
    require_positive("v_tip_max", c.v_tip_max)?;
    require_positive("c_d", c.c_d)?;
    require_non_negative("p_komp", input.supply.p_komp)?;
    require_positive("hose.d", input.supply.hose.d)?;
    require_non_negative("hose.length", input.supply.hose.length)?;
    require_non_negative("hose.zeta_sum", input.supply.hose.zeta_sum)?;
    require_positive("a_ram", input.shaft.a_ram)?;
    if let Some(d) = input.shaft.d_override {
        require_positive("d_override", d)?;
    }
    if let Some(q) = input.supply.q_komp_fad {
        require_non_negative("q_komp_fad", q)?;
    }
    Ok(())
}

fn hose_ok(s: &SupplyResult, p_komp: f64) -> bool {
    s.hose.velocity <= HOSE_V_MAX && s.hose.delta_p <= HOSE_DROP_MAX_RATIO * p_komp
}

fn supply_diagnostics(
    input: &DesignInput,
    geom: &Geometry,
    s: &SupplyResult,
    diags: &mut Diagnostics,
) {
    let p_komp = input.supply.p_komp;
    diags.range_check(
        "p_komp",
        p_komp,
        crate::recommended::P_KOMP.0,
        crate::recommended::P_KOMP.1,
        |v| format!("{:.2} bar", to_bar(v)),
        "zwiad.pdf rozdz. 2",
    );
    if !HOSE_SERIES.iter().any(|d| (d - input.supply.hose.d).abs() < 1e-6) {
        diags.push(Diagnostic::new(
            DiagCode::ParameterOutOfRange,
            Severity::Info,
            format!(
                "d_wąż = {:.1} mm spoza szeregu 4/6/8/10/12 mm",
                to_mm(input.supply.hose.d)
            ),
            "zwiad.pdf rozdz. 2",
        ));
    }
    if !s.converged {
        diags.push(Diagnostic::new(
            DiagCode::HoseNotConverged,
            Severity::Warning,
            format!(
                "Pętla p_rob ↔ Δp_wąż nie zbiegła się w {} iteracjach — wynik orientacyjny",
                s.iterations
            ),
            "spec. D11",
        ));
    }
    if let FlowRegime::Subcritical { beta } = s.flow.regime {
        diags.push(
            Diagnostic::new(
                DiagCode::SubcriticalInlet,
                Severity::Info,
                format!(
                    "Przepływ podkrytyczny w dolocie (p_rob < 0.91 bar), Ψ(β = {beta:.3}) = {:.4}",
                    s.flow.flow_factor
                ),
                "zwiad.pdf Kierunek B pkt 27",
            )
            .with_values(beta, crate::constants::CRITICAL_PRESSURE_RATIO),
        );
    }
    diags.push(Diagnostic::new(
        DiagCode::SpeedLimitActive,
        Severity::Info,
        match s.flow.limit {
            SpeedLimit::TipSpeed => format!(
                "n₀ ogranicza prędkość obwodowa łopatek ({:.0} obr/min; dolot pozwoliłby na {:.0})",
                s.flow.n0_tip_rpm, s.flow.n0_flow_rpm
            ),
            SpeedLimit::InletFlow => format!(
                "n₀ ogranicza przepływ przez dolot Ø{:.1} mm ({:.0} obr/min; łopatki pozwoliłyby na {:.0})",
                to_mm(geom.d_in),
                s.flow.n0_flow_rpm,
                s.flow.n0_tip_rpm
            ),
        },
        "zwiad.pdf wzory 14–15",
    ));

    match s.hose.friction_model {
        FrictionModel::BlasiusExtrapolated => diags.push(
            Diagnostic::new(
                DiagCode::ReynoldsOutOfRange,
                Severity::Info,
                format!(
                    "Re = {:.0} > 10⁵ — wzór Blasiusa poza zakresem ważności (użyty jak w zwiad.pdf)",
                    s.hose.re
                ),
                "zwiad.pdf wzór 20, spec. D12",
            )
            .with_values(s.hose.re, 1e5),
        ),
        FrictionModel::Laminar => diags.push(
            Diagnostic::new(
                DiagCode::ReynoldsOutOfRange,
                Severity::Warning,
                format!("Re = {:.0} < 3000 — przyjęto λ = 64/Re", s.hose.re),
                "spec. D12",
            )
            .with_values(s.hose.re, 3000.0),
        ),
        FrictionModel::Blasius | FrictionModel::NoFlow => {}
    }

    let v_bad = s.hose.velocity > HOSE_V_MAX;
    let dp_bad = s.hose.delta_p > HOSE_DROP_MAX_RATIO * p_komp;
    if v_bad || dp_bad {
        let suggestion = HOSE_SERIES
            .iter()
            .filter(|d| **d > input.supply.hose.d + 1e-9)
            .find(|d| {
                let mut sup = input.supply.clone();
                sup.hose = Hose {
                    d: **d,
                    ..input.supply.hose
                };
                hose_ok(&hose::solve(geom, &input.motor.coeffs, &sup), p_komp)
            })
            .map_or_else(
                || "nawet największy wąż 12 mm nie wystarcza".to_string(),
                |d| format!("zalecany wąż d = {:.0} mm", to_mm(*d)),
            );
        if v_bad {
            diags.push(
                Diagnostic::new(
                    DiagCode::HoseVelocityHigh,
                    Severity::Warning,
                    format!(
                        "Prędkość w wężu {:.1} m/s > 20 m/s — przewód za wąski ({suggestion})",
                        s.hose.velocity
                    ),
                    "zwiad.pdf Kierunek C pkt 23",
                )
                .with_values(s.hose.velocity, HOSE_V_MAX),
            );
        }
        if dp_bad {
            diags.push(
                Diagnostic::new(
                    DiagCode::HoseDropHigh,
                    Severity::Warning,
                    format!(
                        "Spadek ciśnienia w wężu {:.2} bar > 15 % p_komp ({suggestion})",
                        to_bar(s.hose.delta_p)
                    ),
                    "zwiad.pdf Kierunek C pkt 23",
                )
                .with_values(s.hose.delta_p, HOSE_DROP_MAX_RATIO * p_komp),
            );
        }
    }
}

fn rotor_hub_check(
    class: SizeClass,
    reversible: bool,
    geom: &Geometry,
    sh: &ShaftSelection,
    diags: &mut Diagnostics,
) -> RotorHubCheck {
    let shaft_radius = sh.d / 2.0 + sh.connection.hub_cut_depth();
    let hub_wall = geom.r_dno - shaft_radius;
    let t_hub_min = class.t_hub_min();
    let collision = hub_wall < t_hub_min;
    if collision {
        let hint = if reversible {
            " — silnik dwukierunkowy ma rowki promieniowe: zwiększ κ_r (płytszy rowek) albo D_ext"
        } else if geom.alpha_v.abs() < 1e-9 {
            " — pochyl rowki w kierunku obrotu (α_v = 15–32°) lub zwiększ κ_r"
        } else {
            " — zwiększ α_v lub κ_r"
        };
        diags.push(
            Diagnostic::new(
                DiagCode::GrooveShaftCollision,
                Severity::CriticalError,
                format!(
                    "Kolizja rowków łopatek z wałem: r_dno = {:.2} mm < {:.2} mm (ścianka piasty {:.2} mm < {:.1} mm){hint}",
                    to_mm(geom.r_dno),
                    to_mm(shaft_radius + t_hub_min),
                    to_mm(hub_wall),
                    to_mm(t_hub_min)
                ),
                "zwiad.pdf wzór 10",
            )
            .with_values(hub_wall, t_hub_min),
        );
    } else if let Some(warn) = class.t_hub_warn() {
        if hub_wall < warn {
            diags.push(
                Diagnostic::new(
                    DiagCode::RotorHubThin,
                    Severity::Warning,
                    format!(
                        "Ścianka piasty rotora {:.2} mm < {:.1} mm (dolna część zakresu 1.6–2.0 mm)",
                        to_mm(hub_wall),
                        to_mm(warn)
                    ),
                    "spec. D6",
                )
                .with_values(hub_wall, warn),
            );
        }
    }
    // Odstęp między rowkami: te same minima ścianki wydruku co piasta (spec. D6).
    let web = geom.groove_web;
    let web_too_thin = web < t_hub_min;
    if web_too_thin {
        let what = if web < 0.0 {
            format!("Rowki łopatek nachodzą na siebie (zachodzą o {:.2} mm)", to_mm(-web))
        } else {
            format!("Między rowkami łopatek zostaje tylko {:.2} mm materiału", to_mm(web))
        };
        diags.push(
            Diagnostic::new(
                DiagCode::GrooveWebThin,
                Severity::CriticalError,
                format!(
                    "{what} (minimum {:.1} mm) — zmniejsz α_v, liczbę łopatek z lub głębokość rowka, albo zwiększ κ_r",
                    to_mm(t_hub_min)
                ),
                "geometria rowków; minimum ścianki jak piasta (spec. D6)",
            )
            .with_values(web, t_hub_min),
        );
    } else if let Some(warn) = class.t_hub_warn() {
        if web < warn {
            diags.push(
                Diagnostic::new(
                    DiagCode::GrooveWebThin,
                    Severity::Warning,
                    format!("Między rowkami łopatek tylko {:.2} mm materiału (< {:.1} mm)", to_mm(web), to_mm(warn)),
                    "geometria rowków; spec. D6",
                )
                .with_values(web, warn),
            );
        }
    }
    RotorHubCheck {
        shaft_radius,
        hub_wall,
        t_hub_min,
        collision,
        groove_web: web,
        web_too_thin,
    }
}

/// Ścieżka (B): pełny projekt od D_ext.
pub fn design(input: &DesignInput) -> Result<DesignReport, PvmError> {
    validate(input)?;
    let mut diags = Diagnostics::default();
    let class = SizeClass::from_d_ext(input.motor.d_ext);
    let c = &input.motor.coeffs;

    // 1. Geometria (wzory 7–11), Barlow przy p_max = p_komp (spec. D4)
    let geom = geometry::compute(&input.motor, input.supply.p_komp, &mut diags)?;

    // 2. Przepływ + pętla węża (wzory 6, 14–15, 18–21)
    let supply = hose::solve(&geom, c, &input.supply);
    supply_diagnostics(input, &geom, &supply, &mut diags);

    // 3. Osiągi (wzory 12–13, 16)
    let performance = Performance::compute(
        supply.p_rob,
        c.p_th,
        geom.v_g,
        c.eta_m0,
        c.k_start,
        supply.flow.n0_rpm,
    );
    if performance.is_none() {
        diags.push(
            Diagnostic::new(
                DiagCode::PressureBelowThreshold,
                Severity::CriticalError,
                format!(
                    "Ciśnienie robocze poniżej progu tarcia: p_rob = {:.2} bar ≤ p_th = {:.2} bar",
                    to_bar(supply.p_rob),
                    to_bar(c.p_th)
                ),
                "zwiad.pdf wzór 12",
            )
            .with_values(supply.p_rob, c.p_th),
        );
    }
    let m_stall = performance.map(|p| p.m_stall);
    let n0 = supply.flow.n0_rpm;
    let n_opt = supply.flow.n_opt_rpm;

    // 4. Wał silnika (wzory 25–27) i kolizja rowków (wzór 10).
    // Łożysko wybrane ręcznie narzuca średnicę wału (= otwór łożyska).
    let motor_manual = input.shaft.motor_bearing.as_deref().and_then(bearing_by_designation);
    let mut shaft_input = input.shaft.clone();
    if let Some(b) = motor_manual {
        match shaft_input.d_override {
            Some(d) if (d - b.d).abs() > 1e-9 => diags.push(Diagnostic::new(
                DiagCode::ShaftBearingMismatch,
                Severity::CriticalError,
                format!(
                    "Narzucona średnica wału Ø{:.0} mm ≠ otwór łożyska {} (Ø{:.0} mm) — ustaw średnicę wału na „auto”",
                    to_mm(d),
                    b.designation,
                    to_mm(b.d)
                ),
                "wybór ręczny łożyska",
            )),
            _ => shaft_input.d_override = Some(b.d),
        }
    }
    let shaft = shaft::select_motor_shaft(
        &shaft_input,
        geom.d_ext,
        m_stall.unwrap_or(0.0),
        supply.p_rob,
        geom.d_r,
        geom.length,
        &mut diags,
    );
    let rotor_hub = rotor_hub_check(class, input.motor.reversible, &geom, &shaft, &mut diags);
    if input.motor.reversible {
        if input.motor.alpha_v_deg > 1e-9 {
            diags.push(Diagnostic::new(
                DiagCode::ReversibleInclinedGroove,
                Severity::CriticalError,
                format!(
                    "Silnik dwukierunkowy z rowkami pochylonymi o α_v = {:.0}° — w przeciwną stronę łopatki się zaklinują; ustaw α_v = 0°",
                    input.motor.alpha_v_deg
                ),
                "rowki pochylone działają tylko w kierunku pochylenia",
            ));
        }
        diags.push(Diagnostic::new(
            DiagCode::ReversibleInfo,
            Severity::Info,
            "Dwukierunkowy: zasilanie portu A kręci w jedną stronę, portu B w drugą (strzałka na przekroju); potrzebny rozdzielacz 5/3 (albo 4/3). \
             Osiągi policzone tymi samymi wzorami dla obu kierunków."
                .to_string(),
            "porty A/B symetryczne względem linii uszczelnienia + wydech pomocniczy",
        ));
    }

    // 5. Przekładnia (wzór 17)
    let stages = input.gear_stages();
    let gearbox = match stages.is_empty() {
        false => {
            // Pod kołem słonecznym: D-shaft → podwójny D-shaft (t = 0), wpust → t₂.
            let sun_cut = match shaft.connection {
                ShaftConnection::Key(k) => k.t2,
                _ => 0.0,
            };
            Some(gearbox::verify_train(
                &stages,
                geom.d_ext,
                m_stall,
                performance.map(|p| p.p_max),
                n_opt,
                shaft.d,
                sun_cut,
                &mut diags,
            )?)
        }
        true => None,
    };
    let output_manual = input.shaft.output_bearing.as_deref().and_then(bearing_by_designation);
    let output_shaft = gearbox.as_ref().map(|g| {
        shaft::select_output_shaft(
            &input.shaft,
            shaft.d,
            output_manual.map(|b| b.d),
            g.m_out_stall.unwrap_or(0.0),
            &mut diags,
        )
    });
    // Wał narzucony łożyskiem musi wytrzymać (wzór 26).
    let thin_checks = [
        (input.shaft.motor_bearing.is_some(), Some(&shaft), "Wał silnika"),
        (input.shaft.output_bearing.is_some(), output_shaft.as_ref(), "Wał wyjściowy"),
    ];
    for (manual, sh, label) in thin_checks {
        if let Some(sh) = sh.filter(|s| manual && s.d < s.d_min - 1e-9) {
            diags.push(
                Diagnostic::new(
                    DiagCode::ShaftThinnerThanRequired,
                    Severity::CriticalError,
                    format!(
                        "{label} Ø{:.0} mm (otwór wybranego łożyska) < d_min = {:.2} mm z wytrzymałości — wybierz łożysko o większym otworze",
                        to_mm(sh.d),
                        to_mm(sh.d_min)
                    ),
                    "zwiad.pdf wzór 26",
                )
                .with_values(sh.d, sh.d_min),
            );
        }
    }

    // 6. Łożyska (wzór 28)
    let bearings_motor = match input.shaft.motor_bearing.as_deref() {
        Some(name) => bearing::manual_bearings(
            name,
            BearingRole::Motor,
            geom.d_ext,
            Some(n0),
            n_opt,
            Some(shaft.f_r / 2.0),
            &mut diags,
        ),
        None => bearing::select_motor_bearings(shaft.d, geom.d_ext, n0, n_opt, shaft.f_r, &mut diags),
    };
    let bearings_output = match (&gearbox, &output_shaft) {
        (Some(g), Some(_)) if input.shaft.output_bearing.is_some() => bearing::manual_bearings(
            input.shaft.output_bearing.as_deref().unwrap_or_default(),
            BearingRole::Output,
            geom.d_ext,
            None,
            g.n_out_rpm,
            (input.shaft.out_radial_force > 0.0).then_some(input.shaft.out_radial_force / 2.0),
            &mut diags,
        ),
        (Some(g), Some(os)) => bearing::select_output_bearings(
            os.d,
            geom.d_ext,
            g.n_out_rpm,
            input.shaft.out_radial_force,
            &mut diags,
        ),
        _ => None,
    };
    let bearings_planet = match &gearbox {
        Some(train) => train
            .stages
            .iter()
            .zip(&stages)
            .map(|(g, spec)| bearing::select_planet_bearing(g.d_fp, spec.n_p, &mut diags))
            .collect(),
        None => Vec::new(),
    };

    // 7. Uszczelnienia (wzór 29, spec. D25–D28)
    let cs = input
        .sealing
        .cover_cs
        .unwrap_or_else(|| class.default_cover_cs());
    let cover_orings = sealing::select_cover_oring(geom.d_s, cs, &mut diags)?;
    let shaft_seal = sealing::select_shaft_seal(shaft.d, n_opt, n0, &mut diags);

    // 8. Sprężarka (Kierunek A pkt 17)
    let compressor = input.supply.q_komp_fad.map(|q_fad| {
        let deficit = supply.q_air > q_fad;
        let run_time = input.supply.tank.and_then(|t| {
            hose::tank_run_time(t.volume, t.p_charge, supply.p_rob, supply.q_air, q_fad)
        });
        if deficit {
            diags.push(
                Diagnostic::new(
                    DiagCode::CompressorFlowDeficit,
                    Severity::Warning,
                    format!(
                        "Zapotrzebowanie {:.0} l/min > wydajność sprężarki {:.0} l/min — praca ciągła niemożliwa{}",
                        to_lpm(supply.q_air),
                        to_lpm(q_fad),
                        run_time.map_or_else(String::new, |t| format!(
                            "; ze zbiornika ok. {t:.0} s pracy"
                        ))
                    ),
                    "zwiad.pdf Kierunek A pkt 17",
                )
                .with_values(supply.q_air, q_fad),
            );
        }
        CompressorCheck {
            q_komp_fad: q_fad,
            deficit,
            run_time,
        }
    });

    // 8b. [ZAŁ.] Zawór rewersyjny i gniazdo szybkozłączki
    let valve = if !input.valve.enabled {
        None
    } else if !input.motor.reversible {
        diags.push(Diagnostic::new(
            DiagCode::ValveNeedsReversible,
            Severity::Warning,
            "Zawór LEWO–STOP–PRAWO wymaga silnika dwukierunkowego (porty A/B) — zawór pominięty",
            "[ZAŁ.] zawór",
        ));
        None
    } else {
        let c = &input.motor.coeffs;
        let v = valve::design_valve(
            &input.valve,
            geom.v_g,
            supply.flow.n_opt_rpm,
            c.eps_fill,
            c.k_leak,
            supply.pi_rob,
            geom.d_ext,
            &mut diags,
        );
        if v.is_none() {
            diags.push(Diagnostic::new(
                DiagCode::ValveNotFound,
                Severity::Warning,
                "Zawór: brak O-ringów w katalogu dla tego rozmiaru — zawór pominięty",
                "[ZAŁ.] zawór",
            ));
        }
        v
    };

    // 9. DFM
    let dfm = dfm::build(&DfmInputs {
        size_class: class,
        d_s: geom.d_s,
        b_v: geom.b_v,
        length: geom.length,
        bearing_outer_d: bearings_motor.as_ref().map(|b| b.outer_d),
        cover_groove_depth: cover_orings.groove.depth,
    });

    Ok(DesignReport {
        input: input.clone(),
        size_class: class,
        geometry: geom,
        supply,
        performance,
        shaft,
        rotor_hub,
        output_shaft,
        gearbox,
        bearings_motor,
        bearings_output,
        bearings_planet,
        cover_orings,
        shaft_seal,
        valve,
        compressor,
        dfm,
        diagnostics: diags.into_vec(),
    })
}

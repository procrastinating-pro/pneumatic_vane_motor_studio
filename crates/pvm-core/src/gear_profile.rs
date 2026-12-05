//! Zarysy ewolwentowe kół przekładni planetarnej i fazy zazębienia.
//!
//! Kąt przyporu 20° (zwiad.pdf, tablica Y Lewisa „dla kąta przyporu 20°”), wysokość stopy
//! 1.25·m (d_f = m·(z − 2.5), wzór 17), głowy 1.0·m. Zarys bez luzu międzyzębnego — luz
//! uzyskuje się offsetem boku z tabeli DFM (−0.04 / −0.025 mm) w warstwie CAD.
//!
//! Wszystkie kąty w radianach, długości w metrach, układ prawoskrętny (CCW dodatni).

use std::f64::consts::{PI, TAU};

use crate::input::PlanetarySpec;

/// Kąt przyporu α = 20°.
pub const PRESSURE_ANGLE: f64 = 20.0 * PI / 180.0;
/// Wysokość głowy zęba w modułach.
pub const ADDENDUM: f64 = 1.0;
/// Wysokość stopy zęba w modułach (d_f = m·(z − 2.5)).
pub const DEDENDUM: f64 = 1.25;

/// Punktów na boku zęba.
const FLANK_POINTS: usize = 10;
/// Punktów na łuku głowy / stopy.
const ARC_POINTS: usize = 4;

fn inv(a: f64) -> f64 {
    a.tan() - a
}

/// Połowa kątowej grubości zęba (zewn.) lub wrębu (wewn.) na promieniu `r`.
fn half_angle(m: f64, z: f64, r: f64) -> f64 {
    let r_p = m * z / 2.0;
    let r_b = r_p * PRESSURE_ANGLE.cos();
    let a_r = (r_b / r.max(r_b)).clamp(-1.0, 1.0).acos();
    (PI / (2.0 * z) + inv(PRESSURE_ANGLE) - inv(a_r)).max(PI / (40.0 * z))
}

fn polar(r: f64, a: f64) -> [f64; 2] {
    [r * a.cos(), r * a.sin()]
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Zarys „gwiaździsty” względem środka: dla każdego ząbka/wrębu o środku `c`
/// bok od `r_in` do `r_out`, łuk na `r_out`, bok z powrotem, łuk na `r_in` do następnego.
/// Zwraca wielokąt zamknięty (bez powtórzenia pierwszego punktu), CCW.
fn star_outline(m: f64, z: u16, phase: f64, r_in: f64, r_out: f64) -> Vec<[f64; 2]> {
    let zf = f64::from(z.max(1));
    let r_p = m * zf / 2.0;
    let r_b = r_p * PRESSURE_ANGLE.cos();
    let tau = TAU / zf;
    let mut pts = Vec::with_capacity(usize::from(z) * (2 * FLANK_POINTS + 2 * ARC_POINTS));
    // Część radialna poniżej koła zasadniczego biegnie po promieniu ψ(r_b).
    let radius_at = |i: usize| lerp(r_in, r_out, i as f64 / (FLANK_POINTS - 1) as f64);
    for k in 0..z {
        let c = phase + f64::from(k) * tau;
        // bok prawy (rosnący promień, kąt c − ψ)
        for i in 0..FLANK_POINTS {
            let r = radius_at(i);
            pts.push(polar(r, c - half_angle(m, zf, r.max(r_b))));
        }
        // łuk na r_out
        let h_out = half_angle(m, zf, r_out.max(r_b));
        for i in 1..ARC_POINTS {
            pts.push(polar(r_out, lerp(c - h_out, c + h_out, i as f64 / ARC_POINTS as f64)));
        }
        // bok lewy (malejący promień)
        for i in (0..FLANK_POINTS).rev() {
            let r = radius_at(i);
            pts.push(polar(r, c + half_angle(m, zf, r.max(r_b))));
        }
        // łuk na r_in do następnego
        let h_in = half_angle(m, zf, r_in.max(r_b));
        for i in 1..ARC_POINTS {
            pts.push(polar(r_in, lerp(c + h_in, c + tau - h_in, i as f64 / ARC_POINTS as f64)));
        }
    }
    pts
}

/// Zarys koła zewnętrznego (słoneczne, satelita). `phase` = kąt środka zęba nr 0.
pub fn external_profile(m: f64, z: u16, phase: f64) -> Vec<[f64; 2]> {
    let r_p = m * f64::from(z) / 2.0;
    star_outline(m, z, phase, r_p - DEDENDUM * m, r_p + ADDENDUM * m)
}

/// Obrys otworu wieńca (wewnętrzne uzębienie): obszar powietrza wewnątrz wieńca.
/// `gap_phase` = kąt środka wrębu nr 0. Wręby zwężają się na zewnątrz (zarys sprzężony).
pub fn internal_hole_profile(m: f64, z: u16, gap_phase: f64) -> Vec<[f64; 2]> {
    let r_p = m * f64::from(z) / 2.0;
    star_outline(m, z, gap_phase, r_p - ADDENDUM * m, r_p + DEDENDUM * m)
}

/// Fazy zazębienia przekładni dla danego ustawienia jarzma.
#[derive(Debug, Clone, PartialEq)]
pub struct MeshPhases {
    /// Kąt środka zęba nr 0 koła słonecznego.
    pub sun: f64,
    /// Kąty położenia osi satelitów (jarzmo).
    pub carrier: Vec<f64>,
    /// Kąt środka zęba nr 0 każdego satelity (w układzie globalnym).
    pub planets: Vec<f64>,
    /// Kąt środka wrębu nr 0 wieńca, wyznaczony z satelity nr 0.
    pub ring_gap: f64,
    /// Rozrzut fazy wieńca wymaganej przez kolejne satelity [rad, mod podziałka].
    /// 0 ⇔ spełniony warunek montażowy (wszystkie satelity trafiają w wieniec).
    pub ring_mismatch: f64,
}

fn wrap(x: f64, period: f64) -> f64 {
    x.rem_euclid(period)
}

/// Najmniejsza odległość kątowa dwóch faz modulo `period`.
fn phase_diff(a: f64, b: f64, period: f64) -> f64 {
    let d = wrap(a - b, period);
    d.min(period - d)
}

/// Wyznacza fazy satelitów i wieńca tak, by ząb trafiał we wrąb (toczenie bez poślizgu
/// po kołach podziałowych). Satelita nr 0 leży pod kątem `carrier0`.
pub fn mesh_phases(spec: &PlanetarySpec, sun_phase: f64, carrier0: f64) -> MeshPhases {
    let m = spec.module;
    let (zs, zp, zr) = (f64::from(spec.z_s), f64::from(spec.z_p), f64::from(spec.z_r));
    let (r_s, r_p, r_r) = (m * zs / 2.0, m * zp / 2.0, m * zr / 2.0);
    let n = usize::from(spec.n_p.max(1));
    let carrier: Vec<f64> = (0..n).map(|k| carrier0 + TAU * k as f64 / n as f64).collect();
    let planets: Vec<f64> = carrier
        .iter()
        .map(|&th| {
            // ząb słonecznego przesunięty o δ od punktu P → wrąb satelity przesunięty o −r_s·δ/r_p
            let delta = sun_phase - th;
            let gap = th + PI - r_s * delta / r_p;
            wrap(gap + PI / zp, TAU)
        })
        .collect();
    let tau_r = TAU / zr;
    let ring_for = |th: f64, phi_p: f64| wrap(th + r_p * (phi_p - th) / r_r, tau_r);
    let ring_gap = carrier
        .first()
        .zip(planets.first())
        .map_or(0.0, |(&th, &ph)| ring_for(th, ph));
    let ring_mismatch = carrier
        .iter()
        .zip(&planets)
        .map(|(&th, &ph)| phase_diff(ring_for(th, ph), ring_gap, tau_r))
        .fold(0.0, f64::max);
    MeshPhases { sun: sun_phase, carrier, planets, ring_gap, ring_mismatch }
}

/// Odległość osi satelity od osi koła słonecznego a = m·(z_s + z_p)/2.
pub fn center_distance(spec: &PlanetarySpec) -> f64 {
    spec.module * f64::from(spec.z_s + spec.z_p) / 2.0
}

// ------------------------------------------------------------------ geometria pomocnicza

/// Punkt w wielokącie (reguła parzystości).
pub fn point_in_polygon(p: [f64; 2], poly: &[[f64; 2]]) -> bool {
    let mut inside = false;
    let n = poly.len();
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        if (a[1] > p[1]) != (b[1] > p[1]) {
            let x = a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]);
            if p[0] < x {
                inside = !inside;
            }
        }
    }
    inside
}

/// Odległość punktu od łamanej zamkniętej.
pub fn distance_to_outline(p: [f64; 2], poly: &[[f64; 2]]) -> f64 {
    let n = poly.len();
    (0..n)
        .map(|i| {
            let a = poly[i];
            let b = poly[(i + 1) % n];
            let ab = [b[0] - a[0], b[1] - a[1]];
            let ap = [p[0] - a[0], p[1] - a[1]];
            let len2 = ab[0] * ab[0] + ab[1] * ab[1];
            let t = if len2 > 0.0 { ((ap[0] * ab[0] + ap[1] * ab[1]) / len2).clamp(0.0, 1.0) } else { 0.0 };
            let d = [ap[0] - t * ab[0], ap[1] - t * ab[1]];
            (d[0] * d[0] + d[1] * d[1]).sqrt()
        })
        .fold(f64::INFINITY, f64::min)
}

/// Największe wniknięcie wierzchołków `a` w obszar `b` (0 = brak kolizji).
pub fn max_penetration(a: &[[f64; 2]], b: &[[f64; 2]]) -> f64 {
    a.iter()
        .filter(|p| point_in_polygon(**p, b))
        .map(|p| distance_to_outline(*p, b))
        .fold(0.0, f64::max)
}

/// Przesuwa wielokąt.
pub fn translate(poly: &[[f64; 2]], d: [f64; 2]) -> Vec<[f64; 2]> {
    poly.iter().map(|p| [p[0] + d[0], p[1] + d[1]]).collect()
}

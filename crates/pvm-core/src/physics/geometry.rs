//! Ścieżka (B), krok 1: ścianka, stator, rotor, rowki, objętość skokowa — wzory 7–11.

use crate::recommended as rec;
use std::f64::consts::PI;

use serde::{Deserialize, Serialize};

use super::{ceil_to_step, round_to_step};
use crate::diagnostics::{DiagCode, Diagnostic, Diagnostics, Severity};
use crate::error::{PvmError, require_non_negative, require_positive};
use crate::input::{Dim, MotorInput};
use crate::units::{deg, to_mm};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Geometry {
    pub d_ext: f64,
    /// Przyjęta ścianka t_wall [m].
    pub t_wall: f64,
    /// Ścianka wg Barlowa [m].
    pub t_barlow: f64,
    /// t_min,tech dla procesu materiału korpusu [m].
    pub t_min_tech: f64,
    pub d_s: f64,
    pub d_r: f64,
    pub kappa_r: f64,
    pub delta_top: f64,
    /// Mimośród e [m].
    pub e: f64,
    pub h_max: f64,
    pub z: u8,
    pub b_v: f64,
    /// α_v [rad].
    pub alpha_v: f64,
    pub g_row: f64,
    /// Promień dna rowka łopatki r_dno [m] (wzór 10).
    pub r_dno: f64,
    /// Najcieńsze miejsce materiału rotora między sąsiednimi rowkami [m]
    /// (ujemne = rowki nachodzą na siebie).
    pub groove_web: f64,
    pub length: f64,
    pub lambda_l: f64,
    /// Objętość skokowa V_g [m³/obr].
    pub v_g: f64,
    pub d_in: f64,
    pub a_in: f64,
}

impl Geometry {
    pub fn r_s(&self) -> f64 {
        self.d_s / 2.0
    }
    pub fn r_r(&self) -> f64 {
        self.d_r / 2.0
    }
}

/// Grubość ścianki wg Barlowa (pierwszy człon wzoru 7) [m].
pub fn barlow_thickness(p_max: f64, d_ext: f64, r_m: f64, s_f: f64) -> f64 {
    p_max * d_ext / (2.0 * r_m / s_f + p_max)
}

/// Promień dna rowka pochylonego o α_v — wzór 10 [m].
pub fn groove_bottom_radius(r_r: f64, g_row: f64, alpha_v: f64, b_v: f64) -> f64 {
    (r_r * r_r + g_row * g_row - 2.0 * r_r * g_row * alpha_v.cos())
        .max(0.0)
        .sqrt()
        - b_v / 2.0
}

/// Najmniejsza odległość odcinków [a0,a1] i [b0,b1] na płaszczyźnie [m].
fn segment_distance(a0: (f64, f64), a1: (f64, f64), b0: (f64, f64), b1: (f64, f64)) -> f64 {
    let sub = |p: (f64, f64), q: (f64, f64)| (p.0 - q.0, p.1 - q.1);
    let cross = |p: (f64, f64), q: (f64, f64)| p.0 * q.1 - p.1 * q.0;
    let point_seg = |p: (f64, f64), s0: (f64, f64), s1: (f64, f64)| {
        let d = sub(s1, s0);
        let len2 = d.0 * d.0 + d.1 * d.1;
        let t = if len2 > 0.0 { (((p.0 - s0.0) * d.0 + (p.1 - s0.1) * d.1) / len2).clamp(0.0, 1.0) } else { 0.0 };
        let q = (s0.0 + t * d.0, s0.1 + t * d.1);
        ((p.0 - q.0).powi(2) + (p.1 - q.1).powi(2)).sqrt()
    };
    // przecięcie właściwe → 0
    let (da, db) = (sub(a1, a0), sub(b1, b0));
    let o1 = cross(da, sub(b0, a0));
    let o2 = cross(da, sub(b1, a0));
    let o3 = cross(db, sub(a0, b0));
    let o4 = cross(db, sub(a1, b0));
    if o1 * o2 < 0.0 && o3 * o4 < 0.0 {
        return 0.0;
    }
    point_seg(a0, b0, b1).min(point_seg(a1, b0, b1)).min(point_seg(b0, a0, a1)).min(point_seg(b1, a0, a1))
}

/// Materiał rotora między rowkami łopatek [m]: najmniejsza odległość osi dwóch rowków
/// (odcinki od obwodu rotora w głąb, pochylone o α_v) minus szerokość rowka b_v.
/// Czysta geometria rysunku przekroju; ujemna wartość = rowki (i łopatki) nachodzą na siebie.
pub fn groove_web(r_r: f64, g_row: f64, alpha_v: f64, b_v: f64, z: u8) -> f64 {
    let groove = |k: u8| {
        let th = 2.0 * PI * f64::from(k) / f64::from(z);
        let p = (r_r * th.cos(), r_r * th.sin());
        // w głąb rowka: kierunek do środka obrócony o α_v (jak w przekroju GUI i w CAD)
        let a = th + PI + alpha_v;
        (p, (p.0 + g_row * a.cos(), p.1 + g_row * a.sin()))
    };
    let mut min_d = f64::INFINITY;
    for i in 0..z {
        for j in (i + 1)..z {
            let (a0, a1) = groove(i);
            let (b0, b1) = groove(j);
            min_d = min_d.min(segment_distance(a0, a1, b0, b1));
        }
    }
    min_d - b_v
}

/// Objętość skokowa dla skończonej liczby łopatek — wzór 11 [m³/obr].
pub fn displacement(e: f64, length: f64, z: u8, d_s: f64, b_v: f64) -> f64 {
    let zf = f64::from(z);
    let a = PI / zf;
    2.0 * e * length * zf * (d_s * a.sin() - b_v * a.cos())
}

/// Krok zaokrąglenia g_row w górę (spec. D8).
pub const G_ROW_STEP: f64 = 0.1e-3;
/// Krok zaokrąglenia d_in (spec. D10).
pub const D_IN_STEP: f64 = 0.5e-3;

fn fmt_mm(x: f64) -> String {
    format!("{:.2} mm", to_mm(x))
}

/// Wylicza geometrię; `p_max` — ciśnienie do wzoru Barlowa (spec. D4: p_komp).
pub fn compute(
    m: &MotorInput,
    p_max: f64,
    diags: &mut Diagnostics,
) -> Result<Geometry, PvmError> {
    require_positive("d_ext", m.d_ext)?;
    require_positive("wall_safety", m.wall_safety)?;
    require_non_negative("cut_depth", m.cut_depth)?;
    require_positive("delta_top", m.delta_top)?;
    require_positive("b_v", m.b_v)?;
    require_non_negative("p_max", p_max)?;
    if !matches!(m.z, 4 | 6 | 8) {
        return Err(PvmError::invalid("z", format!("dozwolone 4, 6, 8; podano {}", m.z)));
    }
    if !(m.alpha_v_deg.is_finite() && (0.0..90.0).contains(&m.alpha_v_deg)) {
        return Err(PvmError::invalid("alpha_v_deg", "wymagane 0° ≤ α_v < 90°"));
    }

    // Wzór 7 — ścianka
    let process = m.housing_material.process();
    let t_barlow = barlow_thickness(p_max, m.d_ext, m.housing_material.r_m(), m.wall_safety);
    let t_min_tech = process.t_min_tech();
    let t_wall = match m.wall {
        Dim::Ratio(k_w) => {
            require_positive("wall (k_w)", k_w)?;
            diags.range_check("k_w", k_w, rec::K_W.0, rec::K_W.1, |v| format!("{v:.3}"), "zwiad.pdf wzór 7");
            t_barlow.max(t_min_tech).max(k_w * m.d_ext)
        }
        Dim::Explicit(t) => {
            require_positive("wall", t)?;
            t
        }
    };
    if t_wall < t_barlow {
        diags.push(
            Diagnostic::new(
                DiagCode::WallBelowBarlow,
                Severity::CriticalError,
                format!(
                    "Ścianka {} cieńsza niż wymaga wzór Barlowa ({})",
                    fmt_mm(t_wall),
                    fmt_mm(t_barlow)
                ),
                "zwiad.pdf wzór 7",
            )
            .with_values(t_wall, t_barlow),
        );
    }
    if t_wall < t_min_tech {
        diags.push(
            Diagnostic::new(
                DiagCode::WallBelowTechMin,
                Severity::CriticalError,
                format!(
                    "Ścianka {} poniżej minimum technologicznego {}",
                    fmt_mm(t_wall),
                    fmt_mm(t_min_tech)
                ),
                "zwiad.pdf wzór 7",
            )
            .with_values(t_wall, t_min_tech),
        );
    }
    if m.cut_depth > 0.0 {
        let remaining = t_wall - m.cut_depth;
        let limit = t_barlow.max(process.t_min_at_cut());
        if remaining < limit {
            diags.push(
                Diagnostic::new(
                    DiagCode::WallTooThinAtCut,
                    Severity::CriticalError,
                    format!(
                        "W miejscu wycięcia zostaje {} ścianki (minimum {})",
                        fmt_mm(remaining),
                        fmt_mm(limit)
                    ),
                    "zwiad.pdf rozdz. 2B pkt 10",
                )
                .with_values(remaining, limit),
            );
        }
    }

    // Wzór 8 — stator i rotor
    let d_s = m.d_ext - 2.0 * t_wall;
    if d_s <= 0.0 {
        return Err(PvmError::InfeasibleGeometry(format!(
            "ścianka {} nie mieści się w D_ext {}",
            fmt_mm(t_wall),
            fmt_mm(m.d_ext)
        )));
    }
    let d_r = match m.rotor {
        Dim::Ratio(k) => {
            require_positive("rotor (κ_r)", k)?;
            k * d_s
        }
        Dim::Explicit(d) => {
            require_positive("rotor", d)?;
            d
        }
    };
    let kappa_r = d_r / d_s;
    diags.range_check("κ_r", kappa_r, rec::KAPPA_R.0, rec::KAPPA_R.1, |v| format!("{v:.3}"), "zwiad.pdf wzór 8");
    diags.range_check("δ_top", m.delta_top, rec::DELTA_TOP.0, rec::DELTA_TOP.1, fmt_mm, "zwiad.pdf rozdz. 2");
    diags.range_check("b_v", m.b_v, rec::B_V.0, rec::B_V.1, fmt_mm, "zwiad.pdf rozdz. 2");
    diags.range_check("α_v", m.alpha_v_deg, rec::ALPHA_V_DEG.0, rec::ALPHA_V_DEG.1, |v| format!("{v:.0}°"), "zwiad.pdf rozdz. 2");
    diags.range_check("D_ext", m.d_ext, rec::D_EXT.0, rec::D_EXT.1, fmt_mm, "zwiad.pdf rozdz. 2");

    // Wzór 9 — mimośród i wysunięcie
    let e = (d_s - d_r) / 2.0 - m.delta_top;
    if e <= 0.0 {
        return Err(PvmError::InfeasibleGeometry(format!(
            "mimośród e = {} ≤ 0 (D_s = {}, D_r = {}, δ_top = {})",
            fmt_mm(e),
            fmt_mm(d_s),
            fmt_mm(d_r),
            fmt_mm(m.delta_top)
        )));
    }
    let h_max = (d_s - d_r) - m.delta_top;

    // Wzór 10 — rowek
    let g_row = match m.groove_depth {
        Dim::Ratio(f) => {
            if !(f.is_finite() && f >= rec::G_ROW_FACTOR_MIN) {
                return Err(PvmError::invalid(
                    "groove_depth",
                    "współczynnik g_row/h_max musi być ≥ 1.75 (zwiad.pdf wzór 10)",
                ));
            }
            ceil_to_step(f * h_max, G_ROW_STEP)
        }
        Dim::Explicit(g) => {
            require_positive("groove_depth", g)?;
            if g < rec::G_ROW_FACTOR_MIN * h_max - 1e-9 {
                return Err(PvmError::invalid(
                    "groove_depth",
                    format!(
                        "g_row = {} < 1.75·h_max = {} (łopatka się zakleszczy)",
                        fmt_mm(g),
                        fmt_mm(1.75 * h_max)
                    ),
                ));
            }
            g
        }
    };
    let alpha_v = deg(m.alpha_v_deg);
    let r_dno = groove_bottom_radius(d_r / 2.0, g_row, alpha_v, m.b_v);
    let groove_web = groove_web(d_r / 2.0, g_row, alpha_v, m.b_v, m.z);

    // Wzór 11 — komora
    let length = match m.length {
        Dim::Ratio(l) => {
            require_positive("length (λ_L)", l)?;
            l * d_s
        }
        Dim::Explicit(l) => {
            require_positive("length", l)?;
            l
        }
    };
    let lambda_l = length / d_s;
    diags.range_check("λ_L", lambda_l, rec::LAMBDA_L.0, rec::LAMBDA_L.1, |v| format!("{v:.3}"), "zwiad.pdf rozdz. 2");
    let v_g = displacement(e, length, m.z, d_s, m.b_v);
    if v_g <= 0.0 {
        return Err(PvmError::InfeasibleGeometry(
            "objętość skokowa ≤ 0 (łopatki za grube względem D_s)".into(),
        ));
    }

    // Dolot (spec. D10)
    let d_in = match m.inlet_diameter {
        Dim::Ratio(r) => {
            require_positive("inlet_diameter (ułamek D_s)", r)?;
            round_to_step(r * d_s, D_IN_STEP).max(D_IN_STEP)
        }
        Dim::Explicit(d) => {
            require_positive("inlet_diameter", d)?;
            d
        }
    };
    let a_in = PI * d_in * d_in / 4.0;

    Ok(Geometry {
        d_ext: m.d_ext,
        t_wall,
        t_barlow,
        t_min_tech,
        d_s,
        d_r,
        kappa_r,
        delta_top: m.delta_top,
        e,
        h_max,
        z: m.z,
        b_v: m.b_v,
        alpha_v,
        g_row,
        r_dno,
        groove_web,
        length,
        lambda_l,
        v_g,
        d_in,
        a_in,
    })
}

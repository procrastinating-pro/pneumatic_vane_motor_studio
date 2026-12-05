//! Weryfikator przekładni planetarnej — warunki geometryczne i wzór Lewisa (wzór 17).

use std::f64::consts::PI;

use serde::{Deserialize, Serialize};

use crate::diagnostics::{DiagCode, Diagnostic, Diagnostics, Severity};
use crate::error::{PvmError, require_positive};
use crate::input::PlanetarySpec;
use crate::units::{to_mm, to_mpa};

/// Współczynnik karbu K_f.
pub const K_F: f64 = 1.45;
/// t_rim ≥ 2.2·m.
pub const RIM_FACTOR: f64 = 2.2;
/// Progi ścianki piasty koła słonecznego [m] (spec. D15).
pub const SUN_HUB_CRITICAL: f64 = 1.2e-3;
pub const SUN_HUB_WARN: f64 = 1.8e-3;

/// Tabela Y Lewisa (kąt przyporu 20°).
const LEWIS_TABLE: [(f64, f64); 5] = [
    (12.0, 0.245),
    (15.0, 0.289),
    (16.0, 0.295),
    (18.0, 0.308),
    (20.0, 0.320),
];

/// Y Lewisa z interpolacją liniową w [12, 20]; poza zakresem `None` (spec. D16).
pub fn lewis_y(z: u16) -> Option<f64> {
    let zf = f64::from(z);
    LEWIS_TABLE.windows(2).find_map(|w| {
        let (z0, y0) = w[0];
        let (z1, y1) = w[1];
        (zf >= z0 && zf <= z1).then(|| y0 + (zf - z0) / (z1 - z0) * (y1 - y0))
    })
}

/// K_γ — współczynnik nierównomierności obciążenia satelitów.
pub fn k_gamma(n_p: u8) -> Option<f64> {
    match n_p {
        3 => Some(1.15),
        4 => Some(1.25),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GearResult {
    /// i = 1 + z_r/z_s.
    pub ratio: f64,
    pub eta_g: f64,
    pub coaxial_ok: bool,
    pub assembly_ok: bool,
    pub neighbour_ok: bool,
    /// Średnica podziałowa koła słonecznego d_s = m·z_s [m].
    pub d_sun: f64,
    /// Średnica stóp wieńca d_fr = m·(z_r + 2.5) [m].
    pub d_fr: f64,
    pub t_rim: f64,
    pub t_rim_min: f64,
    /// Średnica stóp koła słonecznego d_fs = m·(z_s − 2.5) [m].
    pub d_fs: f64,
    /// Średnica stóp satelity [m].
    pub d_fp: f64,
    pub sun_hub_wall: f64,
    pub lewis_y: Option<f64>,
    pub k_gamma: f64,
    pub f_t_stall: Option<f64>,
    pub sigma_stall: Option<f64>,
    pub sigma_rob: Option<f64>,
    pub sigma_dop: f64,
    pub n_out_rpm: f64,
    pub m_out_rob: Option<f64>,
    pub m_out_stall: Option<f64>,
    pub p_out: Option<f64>,
}

/// Weryfikacja przekładni. `m_stall`/`p_max` = `None`, gdy silnik nie rusza.
#[allow(clippy::too_many_arguments)]
pub fn verify(
    spec: &PlanetarySpec,
    d_ext: f64,
    m_stall: Option<f64>,
    p_max: Option<f64>,
    n_opt_rpm: f64,
    d_shaft: f64,
    sun_hub_cut: f64,
    diags: &mut Diagnostics,
) -> Result<GearResult, PvmError> {
    require_positive("module", spec.module)?;
    require_positive("b_w", spec.b_w)?;
    if !(spec.eta_g > 0.0 && spec.eta_g <= 1.0) {
        return Err(PvmError::invalid("eta_g", "wymagane 0 < η_g ≤ 1"));
    }
    if spec.z_s == 0 || spec.z_p == 0 || spec.z_r == 0 {
        return Err(PvmError::invalid("z", "liczby zębów muszą być > 0"));
    }
    let k_g = k_gamma(spec.n_p).ok_or_else(|| {
        PvmError::invalid("n_p", format!("dozwolone N_p = 3 lub 4, podano {}", spec.n_p))
    })?;
    let m = spec.module;
    let (zs, zp, zr) = (f64::from(spec.z_s), f64::from(spec.z_p), f64::from(spec.z_r));
    let np = f64::from(spec.n_p);

    let coaxial_ok = spec.z_r == spec.z_s + 2 * spec.z_p;
    if !coaxial_ok {
        diags.push(Diagnostic::new(
            DiagCode::CoaxialityCondition,
            Severity::CriticalError,
            format!(
                "Warunek współosiowości: z_r = {} ≠ z_s + 2·z_p = {}",
                spec.z_r,
                spec.z_s + 2 * spec.z_p
            ),
            "kinematyka przekładni obiegowej",
        ));
    }
    let assembly_ok = (u32::from(spec.z_s) + u32::from(spec.z_r)) % u32::from(spec.n_p) == 0;
    if !assembly_ok {
        diags.push(Diagnostic::new(
            DiagCode::AssemblyCondition,
            Severity::CriticalError,
            format!(
                "Warunek montażowy: (z_s + z_r)/N_p = {:.2} nie jest całkowite",
                (zs + zr) / np
            ),
            "zwiad.pdf wariant 3 (warunek montażowy)",
        ));
    }
    let neighbour_lhs = zp + 2.0;
    let neighbour_rhs = (zs + zp) * (PI / np).sin();
    let neighbour_ok = neighbour_lhs < neighbour_rhs;
    if !neighbour_ok {
        diags.push(
            Diagnostic::new(
                DiagCode::NeighbourCondition,
                Severity::CriticalError,
                format!(
                    "Warunek sąsiedztwa: z_p + 2 = {neighbour_lhs:.0} ≥ (z_s + z_p)·sin(π/N_p) = {neighbour_rhs:.2} — satelity kolidują"
                ),
                "zwiad.pdf wariant 3 (sąsiedztwo)",
            )
            .with_values(neighbour_lhs, neighbour_rhs),
        );
    }

    let d_fr = m * (zr + 2.5);
    let t_rim = (d_ext - d_fr) / 2.0;
    let t_rim_min = RIM_FACTOR * m;
    if t_rim < t_rim_min {
        diags.push(
            Diagnostic::new(
                DiagCode::RimTooThin,
                Severity::CriticalError,
                format!(
                    "Ścianka za wieńcem t_rim = {:.2} mm < 2.2·m = {:.2} mm",
                    to_mm(t_rim),
                    to_mm(t_rim_min)
                ),
                "zwiad.pdf wzór 17 (t_rim)",
            )
            .with_values(t_rim, t_rim_min),
        );
    }

    let d_fs = m * (zs - 2.5);
    let d_fp = m * (zp - 2.5);
    let sun_hub_wall = d_fs / 2.0 - (d_shaft / 2.0 + sun_hub_cut);
    if sun_hub_wall < SUN_HUB_CRITICAL {
        diags.push(
            Diagnostic::new(
                DiagCode::SunHubThin,
                Severity::CriticalError,
                format!(
                    "Piasta koła słonecznego: ścianka {:.2} mm < {:.1} mm",
                    to_mm(sun_hub_wall),
                    to_mm(SUN_HUB_CRITICAL)
                ),
                "spec. D15",
            )
            .with_values(sun_hub_wall, SUN_HUB_CRITICAL),
        );
    } else if sun_hub_wall < SUN_HUB_WARN {
        diags.push(
            Diagnostic::new(
                DiagCode::SunHubThin,
                Severity::Warning,
                format!(
                    "Piasta koła słonecznego: ścianka {:.2} mm < {:.1} mm (minimum FDM)",
                    to_mm(sun_hub_wall),
                    to_mm(SUN_HUB_WARN)
                ),
                "spec. D15",
            )
            .with_values(sun_hub_wall, SUN_HUB_WARN),
        );
    }

    let d_sun = m * zs;
    let sigma_dop = spec.material.sigma_f_dop();
    let y = lewis_y(spec.z_s);
    if y.is_none() {
        diags.push(Diagnostic::new(
            DiagCode::LewisYOutOfRange,
            Severity::CriticalError,
            format!(
                "Brak danych Y Lewisa dla z_s = {} (tabela obejmuje 12–20)",
                spec.z_s
            ),
            "zwiad.pdf wzór 17, spec. D16",
        ));
    }
    let f_t_stall = m_stall.map(|ms| 2.0 * ms / (d_sun * np) * k_g);
    let sigma_stall = match (f_t_stall, y) {
        (Some(ft), Some(y)) => Some(ft * K_F / (spec.b_w * m * y)),
        _ => None,
    };
    if let Some(s) = sigma_stall {
        if s > sigma_dop {
            diags.push(
                Diagnostic::new(
                    DiagCode::ToothShear,
                    Severity::CriticalError,
                    format!(
                        "Naprężenie u podstawy zęba przy utyku {:.1} MPa > {:.0} MPa — ryzyko ścięcia zębów; zwiększ m, b_w lub N_p",
                        to_mpa(s),
                        to_mpa(sigma_dop)
                    ),
                    "zwiad.pdf wzór 17",
                )
                .with_values(s, sigma_dop),
            );
        }
    }

    let ratio = 1.0 + zr / zs;
    Ok(GearResult {
        ratio,
        eta_g: spec.eta_g,
        coaxial_ok,
        assembly_ok,
        neighbour_ok,
        d_sun,
        d_fr,
        t_rim,
        t_rim_min,
        d_fs,
        d_fp,
        sun_hub_wall,
        lewis_y: y,
        k_gamma: k_g,
        f_t_stall,
        sigma_stall,
        sigma_rob: sigma_stall.map(|s| 0.5 * s),
        sigma_dop,
        n_out_rpm: n_opt_rpm / ratio,
        m_out_rob: m_stall.map(|ms| 0.5 * ms * ratio * spec.eta_g),
        m_out_stall: m_stall.map(|ms| ms * ratio * spec.eta_g),
        p_out: p_max.map(|p| p * spec.eta_g),
    })
}

/// Przekładnia wielostopniowa: stopnie szeregowo, wyjście (jarzmo) stopnia k napędza słoneczne k+1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GearTrain {
    /// Wyniki stopni od silnika do wyjścia.
    pub stages: Vec<GearResult>,
    /// Przełożenie całkowite i = Π i_k.
    pub ratio: f64,
    /// Sprawność całkowita η = Π η_k.
    pub eta_g: f64,
    pub n_out_rpm: f64,
    pub m_out_rob: Option<f64>,
    pub m_out_stall: Option<f64>,
    pub p_out: Option<f64>,
}

impl GearTrain {
    /// Wszystkie stopnie spełniają warunki geometryczne i wytrzymałościowe.
    pub fn all_ok(&self) -> bool {
        self.stages.iter().all(|g| {
            g.coaxial_ok
                && g.assembly_ok
                && g.neighbour_ok
                && g.t_rim >= g.t_rim_min
                && g.sigma_stall.is_none_or(|s| s <= g.sigma_dop)
        })
    }
}

/// Weryfikacja przekładni wielostopniowej. Stopień k dostaje moment utyku, moc i obroty
/// z wyjścia stopnia k−1 (te same wzory co dla jednego stopnia — wzór 17).
///
/// [ZAŁ.] Koło słoneczne stopnia ≥ 2 jest jednolite z jarzmem poprzedniego stopnia,
/// więc nie ma otworu na wał (kontrola piasty dotyczy tylko 1. stopnia).
#[allow(clippy::too_many_arguments)]
pub fn verify_train(
    stages: &[&PlanetarySpec],
    d_ext: f64,
    m_stall: Option<f64>,
    p_max: Option<f64>,
    n_opt_rpm: f64,
    d_shaft: f64,
    sun_hub_cut: f64,
    diags: &mut Diagnostics,
) -> Result<GearTrain, PvmError> {
    if stages.is_empty() {
        return Err(PvmError::invalid("gearbox", "przekładnia bez stopni"));
    }
    let multi = stages.len() > 1;
    let (mut m_in, mut p_in, mut n_in) = (m_stall, p_max, n_opt_rpm);
    let mut results = Vec::with_capacity(stages.len());
    for (k, spec) in stages.iter().enumerate() {
        let (d, cut) = if k == 0 { (d_shaft, sun_hub_cut) } else { (0.0, 0.0) };
        let mut local = Diagnostics::default();
        let g = verify(spec, d_ext, m_in, p_in, n_in, d, cut, &mut local)?;
        for mut dg in local.into_vec() {
            if multi {
                dg.message = format!("Stopień {}: {}", k + 1, dg.message);
            }
            diags.push(dg);
        }
        m_in = g.m_out_stall;
        p_in = g.p_out;
        n_in = g.n_out_rpm;
        results.push(g);
    }
    let ratio = results.iter().map(|g| g.ratio).product::<f64>();
    let eta_g = results.iter().map(|g| g.eta_g).product::<f64>();
    let last = results.last().map(|g| (g.n_out_rpm, g.p_out)).unwrap_or((n_opt_rpm, p_max));
    Ok(GearTrain {
        ratio,
        eta_g,
        n_out_rpm: last.0,
        m_out_rob: m_stall.map(|ms| 0.5 * ms * ratio * eta_g),
        m_out_stall: m_stall.map(|ms| ms * ratio * eta_g),
        p_out: last.1,
        stages: results,
    })
}

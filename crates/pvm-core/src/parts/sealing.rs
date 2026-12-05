//! Uszczelnienia: O-ringi pokryw (wzór 29) i uszczelnienie wału (spec. D25–D28).

use std::f64::consts::PI;

use serde::{Deserialize, Serialize};

use super::catalog::{LIP_SEALS, XRING_CS, XRING_IDS, oring_id_range_mm};
use crate::diagnostics::{DiagCode, Diagnostic, Diagnostics, Severity};
use crate::error::PvmError;
use crate::units::to_mm;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SealMaterial {
    /// NBR 70 ShA — pokrywy statyczne.
    Nbr70,
    /// FKM (Viton) 75 ShA — simmeringi i uszczelnienia wału.
    Fkm75,
    /// FKM ze smarem / powłoką PTFE — O-ring wału MICRO.
    Fkm75Ptfe,
}

impl SealMaterial {
    pub fn label(self) -> &'static str {
        match self {
            Self::Nbr70 => "NBR 70",
            Self::Fkm75 => "FKM",
            Self::Fkm75Ptfe => "FKM + smar PTFE",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GrooveDims {
    pub depth: f64,
    pub width: f64,
}

/// Rowek statyczny: h = 0.78·CS, b = 1.35·CS.
pub fn static_groove(cs: f64) -> GrooveDims {
    GrooveDims {
        depth: 0.78 * cs,
        width: 1.35 * cs,
    }
}

/// Rowek dynamiczny: h = 0.90·CS, b = 1.20·CS.
pub fn dynamic_groove(cs: f64) -> GrooveDims {
    GrooveDims {
        depth: 0.90 * cs,
        width: 1.20 * cs,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CoverOring {
    pub cs: f64,
    pub id: f64,
    pub qty: u32,
    pub groove: GrooveDims,
    /// Średnica dna rowka na czopie d_row [m].
    pub d_row: f64,
    /// Naciąg montażowy (d_row − ID)/ID.
    pub stretch: f64,
    pub material: SealMaterial,
}

/// Naciąg docelowy (środek przedziału 2–6 %, spec. D26).
pub const TARGET_STRETCH: f64 = 0.04;

/// O-ringi pokryw — wzór 29 + wybór z katalogu (spec. D26).
pub fn select_cover_oring(
    d_s: f64,
    cs: f64,
    diags: &mut Diagnostics,
) -> Result<CoverOring, PvmError> {
    let (lo, hi) = oring_id_range_mm(cs).ok_or_else(|| {
        PvmError::invalid("cover_cs", format!("CS {:.2} mm spoza szeregu 1.0/1.5/2.0/2.5", to_mm(cs)))
    })?;
    let groove = static_groove(cs);
    let d_row = d_s - 2.0 * groove.depth;
    let target_mm = to_mm(d_row) / (1.0 + TARGET_STRETCH);
    let window = (0.94 * to_mm(d_row), 0.98 * to_mm(d_row));
    let pick = |in_window: bool| {
        (lo..=hi)
            .map(f64::from)
            .filter(|id| !in_window || (*id >= window.0 - 1e-9 && *id <= window.1 + 1e-9))
            .min_by(|a, b| (a - target_mm).abs().total_cmp(&(b - target_mm).abs()))
    };
    let id_mm = pick(true).or_else(|| pick(false)).ok_or_else(|| {
        PvmError::InfeasibleGeometry("brak O-ringu w katalogu dla tej średnicy statora".into())
    })?;
    let id = id_mm * 1e-3;
    let stretch = (d_row - id) / id;
    if !(0.02 - 1e-9..=0.06 + 1e-9).contains(&stretch) {
        diags.push(
            Diagnostic::new(
                DiagCode::ORingStretchOutOfRange,
                Severity::Warning,
                format!(
                    "O-ring pokrywy {:.1}×{:.1}: naciąg {:.1} % poza zakresem 2–6 %",
                    id_mm,
                    to_mm(cs),
                    stretch * 100.0
                ),
                "zwiad.pdf wzór 29",
            )
            .with_values(stretch, if stretch < 0.02 { 0.02 } else { 0.06 }),
        );
    }
    Ok(CoverOring {
        cs,
        id,
        qty: 2,
        groove,
        d_row,
        stretch,
        material: SealMaterial::Nbr70,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ShaftSealKind {
    ORing { id: f64, cs: f64 },
    XRing { id: f64, cs: f64 },
    LipSeal { d: f64, outer_d: f64, width: f64 },
}

impl ShaftSealKind {
    pub fn label(&self) -> String {
        match self {
            Self::ORing { id, cs } => format!("O-ring {:.1}×{:.1} mm", to_mm(*id), to_mm(*cs)),
            Self::XRing { id, cs } => format!("X-ring {:.2}×{:.2} mm", to_mm(*id), to_mm(*cs)),
            Self::LipSeal { d, outer_d, width } => format!(
                "simmering {:.0}×{:.0}×{:.0} mm",
                to_mm(*d),
                to_mm(*outer_d),
                to_mm(*width)
            ),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ShaftSeal {
    pub kind: ShaftSealKind,
    pub material: SealMaterial,
    /// Rowek (O-ring / X-ring); dla simmeringu gniazdo = D × B.
    pub groove: Option<GrooveDims>,
    pub v_shaft_opt: f64,
    pub v_shaft_n0: f64,
}

/// Prędkość obwodowa wału [m/s].
pub fn shaft_surface_speed(d: f64, n_rpm: f64) -> f64 {
    PI * d * n_rpm / 60.0
}

/// Granica prędkości dla O-ringu / X-ringu [m/s].
pub const V_ORING_MAX: f64 = 1.5;
/// Granice prędkości simmeringu [m/s].
pub const V_LIP_WARN: f64 = 8.0;
pub const V_LIP_MAX: f64 = 12.0;

/// Uszczelnienie wału (spec. D27): decyzja na podstawie v przy n_0.
pub fn select_shaft_seal(
    d: f64,
    n_opt_rpm: f64,
    n0_rpm: f64,
    diags: &mut Diagnostics,
) -> Option<ShaftSeal> {
    let v_opt = shaft_surface_speed(d, n_opt_rpm);
    let v0 = shaft_surface_speed(d, n0_rpm);
    let d_mm = to_mm(d);

    if d_mm < 4.5 {
        if v0 > V_ORING_MAX {
            diags.push(
                Diagnostic::new(
                    DiagCode::ShaftSealSpeed,
                    Severity::Warning,
                    format!(
                        "O-ring wału Ø{d_mm:.0}: na biegu jałowym v = {v0:.2} m/s > 1.5 m/s — stosuj smar PTFE, ogranicz pracę na jałowym"
                    ),
                    "spec. D27",
                )
                .with_values(v0, V_ORING_MAX),
            );
        }
        let cs = 1.0e-3;
        return Some(ShaftSeal {
            kind: ShaftSealKind::ORing { id: d, cs },
            material: SealMaterial::Fkm75Ptfe,
            groove: Some(dynamic_groove(cs)),
            v_shaft_opt: v_opt,
            v_shaft_n0: v0,
        });
    }

    if v0 <= V_ORING_MAX {
        if let Some(id) = XRING_IDS.iter().copied().find(|id| *id >= d - 1e-9) {
            return Some(ShaftSeal {
                kind: ShaftSealKind::XRing { id, cs: XRING_CS },
                material: SealMaterial::Fkm75,
                groove: Some(dynamic_groove(XRING_CS)),
                v_shaft_opt: v_opt,
                v_shaft_n0: v0,
            });
        }
    } else if let Some(&(sd, outer_d, width)) =
        LIP_SEALS.iter().find(|(sd, ..)| (sd - d).abs() < 1e-6)
    {
        if v0 > V_LIP_MAX {
            diags.push(
                Diagnostic::new(
                    DiagCode::ShaftSealSpeed,
                    Severity::CriticalError,
                    format!("Simmering: v = {v0:.1} m/s > 12 m/s"),
                    "zwiad.pdf rozdz. 3",
                )
                .with_values(v0, V_LIP_MAX),
            );
        } else if v0 > V_LIP_WARN {
            diags.push(
                Diagnostic::new(
                    DiagCode::ShaftSealSpeed,
                    Severity::Warning,
                    format!("Simmering: v = {v0:.1} m/s > 8 m/s — blisko granicy"),
                    "zwiad.pdf rozdz. 3",
                )
                .with_values(v0, V_LIP_WARN),
            );
        }
        return Some(ShaftSeal {
            kind: ShaftSealKind::LipSeal {
                d: sd,
                outer_d,
                width,
            },
            material: SealMaterial::Fkm75,
            groove: None,
            v_shaft_opt: v_opt,
            v_shaft_n0: v0,
        });
    }

    diags.push(Diagnostic::new(
        DiagCode::ShaftSealNotFound,
        Severity::CriticalError,
        format!("Brak uszczelnienia wału Ø{d_mm:.0} mm w katalogu (v₀ = {v0:.2} m/s)"),
        "zwiad.pdf rozdz. 3",
    ));
    None
}

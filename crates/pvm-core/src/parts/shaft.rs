//! Wał stalowy — wzory 25–27, szereg ISO, połączenie wał–piasta (spec. D18–D21).

use std::f64::consts::PI;

use serde::{Deserialize, Serialize};

use super::catalog::{KeySize, key_for_shaft};
use crate::diagnostics::{DiagCode, Diagnostic, Diagnostics, Severity};
use crate::input::ShaftInput;
use crate::materials::P_DOP_3D;
use crate::units::{to_mm, to_mpa};

/// Szereg średnic wałków ISO h6/h8 [m].
pub const SHAFT_SERIES: [f64; 8] = [3e-3, 4e-3, 5e-3, 6e-3, 8e-3, 10e-3, 12e-3, 15e-3];
/// Reguła wstępna d ≈ 0.14·D_ext (dolna granica, spec. D18).
pub const SHAFT_PRELIM_RATIO: f64 = 0.14;
/// Głębokość ścięcia D-shaft t_D = 0.15·d.
pub const D_FLAT_RATIO: f64 = 0.15;
/// Od tej średnicy stosujemy wpust zamiast D-shaft (spec. D20).
pub const KEY_FROM_D: f64 = 10e-3;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ShaftConnection {
    DFlat,
    DoubleDFlat,
    Key(KeySize),
    /// Kołek sprężysty — gdy podwójny D-shaft nie wystarcza.
    Pin,
}

impl ShaftConnection {
    /// Głębokość wcięcia w piastę t_wpust [m] (do kontroli piast).
    pub fn hub_cut_depth(&self) -> f64 {
        match self {
            Self::Key(k) => k.t2,
            Self::DFlat | Self::DoubleDFlat | Self::Pin => 0.0,
        }
    }

    pub fn label(&self) -> String {
        match self {
            Self::DFlat => "D-shaft".into(),
            Self::DoubleDFlat => "podwójny D-shaft".into(),
            Self::Key(k) => format!("wpust {:.0}×{:.0} DIN 6885", to_mm(k.b), to_mm(k.h)),
            Self::Pin => "kołek sprężysty".into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ShaftSelection {
    /// Siła promieniowa F_r [N].
    pub f_r: f64,
    pub m_gn: f64,
    pub m_skr: f64,
    pub m_red: f64,
    pub sigma_dop: f64,
    pub d_min: f64,
    /// Dobrana średnica [m].
    pub d: f64,
    pub connection: ShaftConnection,
    /// Ścięcie D-shaft t_D [m].
    pub t_d: Option<f64>,
    /// Długość ścięcia l_D [m].
    pub l_d: Option<f64>,
    /// Docisk p_doc,max dla wybranego połączenia D [Pa].
    pub p_doc: Option<f64>,
}

/// M_red = √(M_gn² + 0.75·M_skr²) — wzór 25.
pub fn reduced_moment(m_gn: f64, m_skr: f64) -> f64 {
    (m_gn * m_gn + 0.75 * m_skr * m_skr).sqrt()
}

/// d_min = ∛(32·M_red/(π·σ_dop)) — wzór 26.
pub fn min_diameter(m_red: f64, sigma_dop: f64) -> f64 {
    (32.0 * m_red / (PI * sigma_dop)).cbrt()
}

/// Najmniejszy element szeregu ≥ d.
pub fn round_up_series(d: f64) -> Option<f64> {
    SHAFT_SERIES.iter().copied().find(|s| *s >= d - 1e-9)
}

/// p_doc,max = 3·M/(l_D·t_D·(d − t_D)) — wzór 27 (pojedyncze ścięcie).
pub fn d_flat_pressure(m_skr: f64, l_d: f64, t_d: f64, d: f64) -> f64 {
    3.0 * m_skr / (l_d * t_d * (d - t_d))
}

fn pick_series(d_req: f64, label: &str, diags: &mut Diagnostics) -> f64 {
    match round_up_series(d_req) {
        Some(d) => d,
        None => {
            diags.push(
                Diagnostic::new(
                    DiagCode::ShaftOutOfSeries,
                    Severity::CriticalError,
                    format!(
                        "{label}: wymagana średnica {:.2} mm przekracza szereg (maks. 15 mm)",
                        to_mm(d_req)
                    ),
                    "zwiad.pdf rozdz. 3 (szereg wałków)",
                )
                .with_values(d_req, 15e-3),
            );
            d_req
        }
    }
}

/// Wał silnika: F_r = p_rob·D_r·L, M_gn = F_r/2·a_ram, M_skr = M_stall.
pub fn select_motor_shaft(
    input: &ShaftInput,
    d_ext: f64,
    m_stall: f64,
    p_rob: f64,
    d_r: f64,
    rotor_length: f64,
    diags: &mut Diagnostics,
) -> ShaftSelection {
    let sigma_dop = input.steel.sigma_dop();
    let f_r = p_rob * d_r * rotor_length;
    let m_gn = f_r / 2.0 * input.a_ram;
    let m_skr = m_stall.max(0.0);
    let m_red = reduced_moment(m_gn, m_skr);
    let d_min = min_diameter(m_red, sigma_dop);
    let d = match input.d_override {
        Some(d) => d,
        None => pick_series(d_min.max(SHAFT_PRELIM_RATIO * d_ext), "Wał silnika", diags),
    };

    // Połączenie wał–rotor (spec. D20, D21)
    let l_d = input.l_d.unwrap_or(rotor_length - 2e-3).max(1e-3);
    let (connection, t_d, l_d, p_doc) = if d >= KEY_FROM_D - 1e-9 {
        match key_for_shaft(d) {
            Some(k) => (ShaftConnection::Key(k), None, None, None),
            None => (ShaftConnection::Pin, None, None, None),
        }
    } else {
        let t_d = D_FLAT_RATIO * d;
        let single = d_flat_pressure(m_skr, l_d, t_d, d);
        if single <= P_DOP_3D {
            (ShaftConnection::DFlat, Some(t_d), Some(l_d), Some(single))
        } else {
            let double = 0.5 * single;
            diags.push(
                Diagnostic::new(
                    DiagCode::DShaftPressure,
                    Severity::Warning,
                    format!(
                        "Docisk D-shaft {:.1} MPa > 18 MPa — zastosowano {}",
                        to_mpa(single),
                        if double <= P_DOP_3D { "podwójny D-shaft" } else { "kołek sprężysty" }
                    ),
                    "zwiad.pdf wzór 27",
                )
                .with_values(single, P_DOP_3D),
            );
            if double <= P_DOP_3D {
                (ShaftConnection::DoubleDFlat, Some(t_d), Some(l_d), Some(double))
            } else {
                (ShaftConnection::Pin, Some(t_d), Some(l_d), Some(double))
            }
        }
    };

    ShaftSelection {
        f_r,
        m_gn,
        m_skr,
        m_red,
        sigma_dop,
        d_min,
        d,
        connection,
        t_d,
        l_d,
        p_doc,
    }
}

/// Wał wyjściowy przekładni (spec. D19): szereg ≥ max(d_min,out, d_silnik + 2 mm).
/// `d_fixed` — średnica narzucona otworem łożyska wybranego ręcznie (pomija dobór z szeregu).
pub fn select_output_shaft(
    input: &ShaftInput,
    d_motor: f64,
    d_fixed: Option<f64>,
    m_out_stall: f64,
    diags: &mut Diagnostics,
) -> ShaftSelection {
    let sigma_dop = input.steel.sigma_dop();
    let f_r = input.out_radial_force.max(0.0);
    let m_gn = f_r * input.out_arm.max(0.0);
    let m_skr = m_out_stall.max(0.0);
    let m_red = reduced_moment(m_gn, m_skr);
    let d_min = min_diameter(m_red, sigma_dop);
    let d = match d_fixed {
        Some(d) => d,
        None => pick_series(d_min.max(d_motor + 2e-3), "Wał wyjściowy", diags),
    };
    let connection = if d >= KEY_FROM_D - 1e-9 {
        key_for_shaft(d).map_or(ShaftConnection::Pin, ShaftConnection::Key)
    } else {
        ShaftConnection::DFlat
    };
    ShaftSelection {
        f_r,
        m_gn,
        m_skr,
        m_red,
        sigma_dop,
        d_min,
        d,
        connection,
        t_d: matches!(connection, ShaftConnection::DFlat).then_some(D_FLAT_RATIO * d),
        l_d: None,
        p_doc: None,
    }
}

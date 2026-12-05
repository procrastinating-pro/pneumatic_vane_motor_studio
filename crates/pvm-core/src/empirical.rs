//! Klasy wielkości i parametry empiryczne (D1–D3).

use serde::{Deserialize, Serialize};

use crate::constants::C_D_DEFAULT;

/// Klasa wielkości silnika (spec. D2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SizeClass {
    /// D_ext ≤ 25 mm
    Micro,
    /// 25 < D_ext ≤ 55 mm
    Standard,
    /// D_ext > 55 mm
    Heavy,
}

impl SizeClass {
    pub fn from_d_ext(d_ext: f64) -> Self {
        if d_ext <= 25e-3 {
            Self::Micro
        } else if d_ext <= 55e-3 {
            Self::Standard
        } else {
            Self::Heavy
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Micro => "MICRO",
            Self::Standard => "STANDARD",
            Self::Heavy => "HEAVY",
        }
    }

    /// t_hub,min piasty rotora [m] — wzór 10 / spec. D6 (krytyczny próg).
    pub fn t_hub_min(self) -> f64 {
        match self {
            Self::Micro => 1.2e-3,
            Self::Standard | Self::Heavy => 1.6e-3,
        }
    }

    /// Próg ostrzegawczy ścianki piasty rotora [m] (spec. D6).
    pub fn t_hub_warn(self) -> Option<f64> {
        match self {
            Self::Micro => None,
            Self::Standard | Self::Heavy => Some(2.0e-3),
        }
    }

    /// Domyślna grubość sznura O-ringu pokryw CS [m] (spec. D25).
    pub fn default_cover_cs(self) -> f64 {
        match self {
            Self::Micro => 1.0e-3,
            Self::Standard => 1.5e-3,
            Self::Heavy => 2.5e-3,
        }
    }

    /// Zakresy parametrów empirycznych z tabeli rozdz. 1 PDF.
    pub fn ranges(self) -> ClassRanges {
        match self {
            Self::Micro => ClassRanges {
                p_th: (1.50e5, 2.30e5),
                eta_m0: (0.46, 0.55),
                k_leak: (1.35, 1.60),
                k_start: (0.70, 0.75),
            },
            Self::Standard => ClassRanges {
                p_th: (0.45e5, 0.70e5),
                eta_m0: (0.68, 0.75),
                k_leak: (1.15, 1.22),
                k_start: (0.76, 0.80),
            },
            Self::Heavy => ClassRanges {
                p_th: (0.30e5, 0.45e5),
                eta_m0: (0.75, 0.80),
                k_leak: (1.10, 1.15),
                k_start: (0.78, 0.82),
            },
        }
    }
}

/// Zalecane zakresy współczynników empirycznych dla klasy (tabela rozdz. 1 zwiad.pdf).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClassRanges {
    /// Ciśnienie progowe tarcia [Pa].
    pub p_th: (f64, f64),
    pub eta_m0: (f64, f64),
    pub k_leak: (f64, f64),
    pub k_start: (f64, f64),
}

/// Rodzaj smarowania — decyduje o v_tip,max.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lubrication {
    Dry,
    OilMist,
}

/// Współczynniki empiryczne silnika.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct EmpiricalCoeffs {
    /// Sprawność mechaniczno-indykatorowa η_m0.
    pub eta_m0: f64,
    /// Ciśnienie progowe tarcia p_th [Pa, nadciśnienie].
    pub p_th: f64,
    /// Współczynnik rozruchu k_start.
    pub k_start: f64,
    /// Współczynnik napełnienia ε_fill.
    pub eps_fill: f64,
    /// Współczynnik przecieków k_leak.
    pub k_leak: f64,
    /// Dopuszczalna prędkość wierzchołka łopatki v_tip,max [m/s].
    pub v_tip_max: f64,
    /// Współczynnik wypływu otworu dolotowego C_d.
    pub c_d: f64,
}

/// Węzły interpolacji = wartości z przykładów rozdz. 4 (D_ext 22 / 40 / 70 mm).
const NODES_D: [f64; 3] = [22e-3, 40e-3, 70e-3];
const NODES_ETA: [f64; 3] = [0.52, 0.72, 0.78];
const NODES_PTH: [f64; 3] = [1.85e5, 0.55e5, 0.40e5];
const NODES_KSTART: [f64; 3] = [0.72, 0.78, 0.80];
const NODES_KLEAK: [f64; 3] = [1.45, 1.18, 1.12];
const NODES_VTIP_DRY: [f64; 3] = [16.0, 17.5, 18.0];
/// a_ram [m] z przykładów (spec. D17).
const NODES_A_RAM: [f64; 3] = [3.0e-3, 4.5e-3, 5.5e-3];
/// k_w z przykładów (t_wall = 2.5 / 5.0 / 7.0 mm).
const NODES_K_W: [f64; 3] = [2.5 / 22.0, 0.125, 0.10];

/// v_tip,max z mgłą olejową (spec. D3).
pub const V_TIP_OIL_MIST: f64 = 22.0;
/// Domyślny ε_fill (z rozprężaniem).
pub const EPS_FILL_DEFAULT: f64 = 0.85;

/// Interpolacja liniowa po D_ext między węzłami 22/40/70 mm, bez ekstrapolacji (spec. D1).
pub fn interpolate(d_ext: f64, values: &[f64; 3]) -> f64 {
    if d_ext <= NODES_D[0] {
        return values[0];
    }
    if d_ext >= NODES_D[2] {
        return values[2];
    }
    let i = if d_ext <= NODES_D[1] { 0 } else { 1 };
    let t = (d_ext - NODES_D[i]) / (NODES_D[i + 1] - NODES_D[i]);
    values[i] + t * (values[i + 1] - values[i])
}

fn clamp(v: f64, (lo, hi): (f64, f64)) -> f64 {
    v.clamp(lo, hi)
}

impl EmpiricalCoeffs {
    /// Wartości domyślne dla dowolnej średnicy (spec. D1): interpolacja + przycięcie do zakresu klasy.
    pub fn defaults_for(d_ext: f64, lubrication: Lubrication) -> Self {
        let r = SizeClass::from_d_ext(d_ext).ranges();
        Self {
            eta_m0: clamp(interpolate(d_ext, &NODES_ETA), r.eta_m0),
            p_th: clamp(interpolate(d_ext, &NODES_PTH), r.p_th),
            k_start: clamp(interpolate(d_ext, &NODES_KSTART), r.k_start),
            eps_fill: EPS_FILL_DEFAULT,
            k_leak: clamp(interpolate(d_ext, &NODES_KLEAK), r.k_leak),
            v_tip_max: match lubrication {
                Lubrication::Dry => interpolate(d_ext, &NODES_VTIP_DRY),
                Lubrication::OilMist => V_TIP_OIL_MIST,
            },
            c_d: C_D_DEFAULT,
        }
    }
}

/// Domyślne ramię siły zginającej a_ram [m] (spec. D17).
pub fn default_a_ram(d_ext: f64) -> f64 {
    interpolate(d_ext, &NODES_A_RAM)
}

/// Domyślny współczynnik ścianki k_w (z przykładów, przycięty do [0.10, 0.125]).
pub fn default_k_w(d_ext: f64) -> f64 {
    interpolate(d_ext, &NODES_K_W).clamp(0.10, 0.125)
}

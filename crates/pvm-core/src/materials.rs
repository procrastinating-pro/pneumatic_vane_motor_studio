//! Materiały konstrukcyjne.

use serde::{Deserialize, Serialize};

/// Proces druku — decyduje o minimalnych grubościach ścianek.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrintProcess {
    /// FDM (Bambu Lab H2D)
    Fdm,
    /// mSLA (Elegoo Saturn 4 Ultra 16K)
    Msla,
}

impl PrintProcess {
    /// t_min,tech [m] — wzór 7: 2.2 mm FDM / 1.6 mm mSLA.
    pub fn t_min_tech(self) -> f64 {
        match self {
            Self::Fdm => 2.2e-3,
            Self::Msla => 1.6e-3,
        }
    }

    /// Minimalna pozostała ścianka w miejscu wycięć [m]: 1.8 mm FDM / 1.2 mm mSLA.
    pub fn t_min_at_cut(self) -> f64 {
        match self {
            Self::Fdm => 1.8e-3,
            Self::Msla => 1.2e-3,
        }
    }
}

/// Materiał korpusu / tulei statora (do wzoru Barlowa).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HousingMaterial {
    /// Żywica High-Temp / Engineering Rigid (mSLA), R_m = 55 MPa — zwiad.pdf, wariant MICRO.
    HighTempResin,
    /// Żywica Tough 2.0 (mSLA), R_m = 40 MPa — wartość tymczasowa (spec. D30).
    ToughResin,
    /// PA12-CF (FDM), R_m = 64 MPa (oś Z, Bambu PAHT-CF TDS) — wartość tymczasowa (spec. D30).
    Pa12Cf,
}

impl HousingMaterial {
    /// Wytrzymałość na rozciąganie R_m [Pa].
    pub fn r_m(self) -> f64 {
        match self {
            Self::HighTempResin => 55e6,
            Self::ToughResin => 40e6,
            Self::Pa12Cf => 64e6,
        }
    }

    pub fn process(self) -> PrintProcess {
        match self {
            Self::HighTempResin | Self::ToughResin => PrintProcess::Msla,
            Self::Pa12Cf => PrintProcess::Fdm,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::HighTempResin => "żywica High-Temp / Engineering Rigid",
            Self::ToughResin => "żywica Tough 2.0",
            Self::Pa12Cf => "PA12-CF",
        }
    }
}

/// Stal wału — wzór 26.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShaftSteel {
    /// Stal nierdzewna A2 (304), R_e ≈ 240 MPa.
    A2,
    /// Wałek liniowy C45 / hartowany chromowany, R_e ≥ 380 MPa.
    C45,
}

/// Współczynnik bezpieczeństwa wału S_F (wzór 26).
pub const SHAFT_SAFETY: f64 = 3.0;
/// Współczynnik spiętrzenia naprężeń od D-shaft / rowka wpustowego β_k.
pub const SHAFT_NOTCH: f64 = 1.45;

impl ShaftSteel {
    pub fn r_e(self) -> f64 {
        match self {
            Self::A2 => 240e6,
            Self::C45 => 380e6,
        }
    }

    /// σ_dop = R_e / (S_F·β_k) [Pa] (A2: 55.2 MPa, C45: 87.4 MPa).
    pub fn sigma_dop(self) -> f64 {
        self.r_e() / (SHAFT_SAFETY * SHAFT_NOTCH)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::A2 => "stal nierdzewna A2 (304)",
            Self::C45 => "wałek liniowy C45",
        }
    }
}

/// Materiał kół zębatych — wzór 17.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GearMaterial {
    /// PA12-CF, σ_F,dop = 28 MPa.
    Pa12Cf,
    /// Żywica Tough 2.0, σ_F,dop = 18 MPa.
    ToughResin,
}

impl GearMaterial {
    /// Dopuszczalne naprężenie u podstawy zęba przy utyku [Pa].
    pub fn sigma_f_dop(self) -> f64 {
        match self {
            Self::Pa12Cf => 28e6,
            Self::ToughResin => 18e6,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Pa12Cf => "PA12-CF",
            Self::ToughResin => "żywica Tough 2.0",
        }
    }
}

/// Dopuszczalny docisk tworzywa w połączeniu wał–piasta [Pa] (wzór 27).
pub const P_DOP_3D: f64 = 18e6;

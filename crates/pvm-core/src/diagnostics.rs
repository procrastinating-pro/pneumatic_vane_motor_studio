//! Ustrukturyzowana diagnostyka warunków granicznych.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Severity {
    Info,
    Warning,
    CriticalError,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DiagCode {
    // Geometria i ścianki
    ParameterOutOfRange,
    WallBelowBarlow,
    WallBelowTechMin,
    WallTooThinAtCut,
    GrooveShaftCollision,
    RotorHubThin,
    GrooveWebThin,
    ReversibleInclinedGroove,
    ReversibleInfo,
    // Przepływ i zasilanie
    SubcriticalInlet,
    SpeedLimitActive,
    HoseVelocityHigh,
    HoseDropHigh,
    HoseNotConverged,
    ReynoldsOutOfRange,
    CompressorFlowDeficit,
    // Osiągi
    PressureBelowThreshold,
    // Ścieżka A
    PressureReqAboveSupply,
    PressureReqAbove8Bar,
    OverspeedNsil,
    DirectDrive,
    GearRatioLow,
    GearRatioTwoStage,
    // Przekładnia
    CoaxialityCondition,
    AssemblyCondition,
    NeighbourCondition,
    ToothShear,
    LewisYOutOfRange,
    RimTooThin,
    SunHubThin,
    // Części
    ShaftOutOfSeries,
    DShaftPressure,
    BearingNotFound,
    BearingSealFallback,
    PlanetBearingWallThin,
    BearingManual,
    BearingManualOutOfSpec,
    ShaftThinnerThanRequired,
    ShaftBearingMismatch,
    ORingStretchOutOfRange,
    ShaftSealSpeed,
    ShaftSealNotFound,
    // Zawór i szybkozłączka [ZAŁ.]
    PortVelocityHigh,
    ValveNeedsReversible,
    ValveNotFound,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Diagnostic {
    pub code: DiagCode,
    pub severity: Severity,
    /// Komunikat dla użytkownika (PL, jednostki warsztatowe).
    pub message: String,
    /// Wartość sprawdzana (SI), jeśli dotyczy.
    pub value: Option<f64>,
    /// Wartość graniczna (SI), jeśli dotyczy.
    pub limit: Option<f64>,
    /// Odnośnik do źródła, np. „zwiad.pdf wzór 12” albo „spec. D27”.
    pub source: String,
}

impl Diagnostic {
    pub fn new(
        code: DiagCode,
        severity: Severity,
        message: impl Into<String>,
        source: impl Into<String>,
    ) -> Self {
        Self {
            code,
            severity,
            message: message.into(),
            value: None,
            limit: None,
            source: source.into(),
        }
    }

    pub fn with_values(mut self, value: f64, limit: f64) -> Self {
        self.value = Some(value);
        self.limit = Some(limit);
        self
    }
}

/// Kolektor diagnostyki używany w trakcie obliczeń.
#[derive(Debug, Clone, Default)]
pub struct Diagnostics {
    items: Vec<Diagnostic>,
}

impl Diagnostics {
    pub fn push(&mut self, d: Diagnostic) {
        self.items.push(d);
    }

    pub fn has(&self, code: DiagCode) -> bool {
        self.items.iter().any(|d| d.code == code)
    }

    pub fn into_vec(self) -> Vec<Diagnostic> {
        self.items
    }

    /// Ostrzeżenie o parametrze poza zalecanym zakresem z PDF.
    pub(crate) fn range_check(
        &mut self,
        label: &str,
        value: f64,
        lo: f64,
        hi: f64,
        display: impl Fn(f64) -> String,
        source: &str,
    ) {
        if value < lo || value > hi {
            self.push(
                Diagnostic::new(
                    DiagCode::ParameterOutOfRange,
                    Severity::Warning,
                    format!(
                        "{label} = {} poza zalecanym zakresem {} ÷ {}",
                        display(value),
                        display(lo),
                        display(hi)
                    ),
                    source,
                )
                .with_values(value, if value < lo { lo } else { hi }),
            );
        }
    }
}

//! Ścieżka (A): od obciążenia (M_out, n_out) do p_req, i, Q_air — wzory 1–6 (spec. D14).
//!
//! Wymaga gotowej geometrii (wynik ścieżki B lub preset), bo n_0 zależy od V_g i A_in.

use std::f64::consts::PI;

use serde::{Deserialize, Serialize};

use crate::design::DesignReport;
use crate::diagnostics::{DiagCode, Diagnostic, Diagnostics, Severity};
use crate::error::{PvmError, require_positive};
use crate::physics::hose;
use crate::units::{to_bar, to_lpm};

/// η_g dla 2-stopniowej przekładni planetarnej PA12-CF.
pub const ETA_TWO_STAGE: f64 = 0.78;
/// Sensowny zakres przełożenia jednego stopnia planetarnego.
pub const SINGLE_STAGE_RANGE: (f64, f64) = (3.0, 6.0);
/// Próg przeciążenia obrotami n_sil ≥ 0.85·n_0.
pub const OVERSPEED_RATIO: f64 = 0.85;
/// Granica ciśnienia dla nieuzbrojonych korpusów 3D [Pa].
pub const P_REQ_MAX: f64 = 8e5;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LoadInput {
    /// Moment roboczy na wyjściu M_out [N·m].
    pub m_out: f64,
    /// Obroty na wyjściu n_out [obr/min].
    pub n_out_rpm: f64,
    /// Moment rozruchowy na wyjściu; `None` → M_out.
    pub m_out_start: Option<f64>,
    /// η_g jednego stopnia (domyślnie 0.88).
    pub eta_single_stage: f64,
}

impl LoadInput {
    pub fn new(m_out: f64, n_out_rpm: f64) -> Self {
        Self {
            m_out,
            n_out_rpm,
            m_out_start: None,
            eta_single_stage: 0.88,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DriveKind {
    Direct,
    SingleStage,
    TwoStage,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LoadReport {
    /// P_out [W] (wzór 1).
    pub p_out: f64,
    /// Przełożenie idealne n_opt/n_out (wzór 2).
    pub i_ideal: f64,
    /// Przełożenie przyjęte (≥ 1).
    pub i: f64,
    pub drive: DriveKind,
    pub eta_g: f64,
    pub n_sil_rpm: f64,
    pub m_sil_rob: f64,
    pub m_sil_start: f64,
    /// M_stall,req [N·m] (wzór 4); `None` gdy n_sil ≥ n_0.
    pub m_stall_req: Option<f64>,
    /// p_req [Pa] (wzór 5).
    pub p_req: Option<f64>,
    /// Q_air [m³/s FAD] (wzór 6).
    pub q_air: Option<f64>,
    /// Dostępne ciśnienie p_komp − Δp_wąż [Pa].
    pub p_available: f64,
    pub run_time: Option<f64>,
    pub diagnostics: Vec<Diagnostic>,
}

impl LoadReport {
    pub fn has(&self, code: DiagCode) -> bool {
        self.diagnostics.iter().any(|d| d.code == code)
    }
}

pub fn requirements_from_load(
    design: &DesignReport,
    load: &LoadInput,
) -> Result<LoadReport, PvmError> {
    require_positive("m_out", load.m_out)?;
    require_positive("n_out_rpm", load.n_out_rpm)?;
    require_positive("eta_single_stage", load.eta_single_stage)?;
    let m_out_start = load.m_out_start.unwrap_or(load.m_out);
    require_positive("m_out_start", m_out_start)?;

    let mut diags = Diagnostics::default();
    let c = &design.input.motor.coeffs;
    let g = &design.geometry;
    let n0 = design.supply.flow.n0_rpm;
    let n_opt = design.supply.flow.n_opt_rpm;

    let p_out = 2.0 * PI * load.m_out * load.n_out_rpm / 60.0;
    let i_ideal = n_opt / load.n_out_rpm;
    let (i, drive, eta_g) = if i_ideal <= 1.0 {
        diags.push(Diagnostic::new(
            DiagCode::DirectDrive,
            Severity::Info,
            format!("i = {i_ideal:.2} < 1 — napęd bezpośredni (i = 1, η_g = 1.0)"),
            "zwiad.pdf wzór 2",
        ));
        (1.0, DriveKind::Direct, 1.0)
    } else if i_ideal > SINGLE_STAGE_RANGE.1 {
        diags.push(Diagnostic::new(
            DiagCode::GearRatioTwoStage,
            Severity::Info,
            format!("i = {i_ideal:.2} > 6 — wymagany drugi stopień (η_g = 0.78)"),
            "zwiad.pdf Kierunek A pkt 6",
        ));
        (i_ideal, DriveKind::TwoStage, ETA_TWO_STAGE)
    } else {
        if i_ideal < SINGLE_STAGE_RANGE.0 {
            diags.push(Diagnostic::new(
                DiagCode::GearRatioLow,
                Severity::Warning,
                format!("i = {i_ideal:.2} < 3 — pojedynczy stopień planetarny poza sensownym zakresem 3–6"),
                "zwiad.pdf Kierunek A pkt 6, spec. D14",
            ));
        }
        (i_ideal, DriveKind::SingleStage, load.eta_single_stage)
    };

    let n_sil = i * load.n_out_rpm;
    let m_sil_rob = load.m_out / (i * eta_g);
    let m_sil_start = m_out_start / (i * 0.90 * eta_g);

    if n_sil >= OVERSPEED_RATIO * n0 {
        diags.push(
            Diagnostic::new(
                DiagCode::OverspeedNsil,
                if n_sil >= n0 { Severity::CriticalError } else { Severity::Warning },
                format!(
                    "n_sil = {n_sil:.0} obr/min ≥ 0.85·n₀ = {:.0} — kraniec charakterystyki, zmniejsz i",
                    OVERSPEED_RATIO * n0
                ),
                "zwiad.pdf Kierunek A pkt 11",
            )
            .with_values(n_sil, OVERSPEED_RATIO * n0),
        );
    }

    let m_stall_req = (n_sil < n0).then(|| {
        (m_sil_rob / (1.0 - n_sil / n0)).max(m_sil_start / c.k_start)
    });
    let p_req = m_stall_req.map(|m| c.p_th + 2.0 * PI * m / (g.v_g * c.eta_m0));
    let q_air =
        p_req.map(|p| hose::air_consumption(g.v_g, n_sil, c.eps_fill, c.k_leak, p));
    let p_available = design.input.supply.p_komp - design.supply.hose.delta_p;

    if let Some(p) = p_req {
        // Tolerancja 1 Pa (jak kryterium zbieżności pętli węża) — bez fałszywych alarmów z szumu numerycznego.
        if p > p_available + hose::CONVERGENCE_TOL {
            diags.push(
                Diagnostic::new(
                    DiagCode::PressureReqAboveSupply,
                    Severity::CriticalError,
                    format!(
                        "p_req = {:.2} bar > dostępne {:.2} bar — układ nie ruszy; zwiększ V_g (L, D_ext) lub i",
                        to_bar(p),
                        to_bar(p_available)
                    ),
                    "zwiad.pdf Kierunek A pkt 14",
                )
                .with_values(p, p_available),
            );
        }
        if p > P_REQ_MAX {
            diags.push(
                Diagnostic::new(
                    DiagCode::PressureReqAbove8Bar,
                    Severity::CriticalError,
                    format!(
                        "p_req = {:.2} bar > 8 bar — obszar niebezpieczny dla korpusów z druku 3D",
                        to_bar(p)
                    ),
                    "zwiad.pdf Kierunek A pkt 14",
                )
                .with_values(p, P_REQ_MAX),
            );
        }
    }

    let mut run_time = None;
    if let (Some(q), Some(p), Some(q_fad)) = (q_air, p_req, design.input.supply.q_komp_fad) {
        if q > q_fad {
            run_time = design
                .input
                .supply
                .tank
                .and_then(|t| hose::tank_run_time(t.volume, t.p_charge, p, q, q_fad));
            diags.push(
                Diagnostic::new(
                    DiagCode::CompressorFlowDeficit,
                    Severity::Warning,
                    format!(
                        "Q_air = {:.0} l/min > wydajność sprężarki {:.0} l/min{}",
                        to_lpm(q),
                        to_lpm(q_fad),
                        run_time.map_or_else(String::new, |t| format!(
                            "; ze zbiornika ok. {t:.0} s"
                        ))
                    ),
                    "zwiad.pdf Kierunek A pkt 17",
                )
                .with_values(q, q_fad),
            );
        }
    }

    Ok(LoadReport {
        p_out,
        i_ideal,
        i,
        drive,
        eta_g,
        n_sil_rpm: n_sil,
        m_sil_rob,
        m_sil_start,
        m_stall_req,
        p_req,
        q_air,
        p_available,
        run_time,
        diagnostics: diags.into_vec(),
    })
}

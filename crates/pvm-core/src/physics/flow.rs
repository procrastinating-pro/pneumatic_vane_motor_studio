//! Prędkość biegu jałowego: ograniczenie obwodowe i przepływ (nad)krytyczny — wzory 14–15.

use std::f64::consts::PI;

use serde::{Deserialize, Serialize};

use super::geometry::Geometry;
use crate::constants::{CHOKED_FLOW_FACTOR, CRITICAL_PRESSURE_RATIO, GAMMA, P_ATM, sqrt_rt};
use crate::empirical::EmpiricalCoeffs;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum FlowRegime {
    /// p_rob ≥ 0.91 bar — przepływ krytyczny, Φ = 0.6847.
    Choked,
    /// Przepływ podkrytyczny, Φ = Ψ(β).
    Subcritical { beta: f64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpeedLimit {
    /// Ogranicza prędkość obwodowa wierzchołków łopatek.
    TipSpeed,
    /// Ogranicza przepływ przez otwór dolotowy.
    InletFlow,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FlowResult {
    pub regime: FlowRegime,
    /// Φ = 0.6847 albo Ψ(β).
    pub flow_factor: f64,
    /// Q_rob,max [m³/s] (objętość w warunkach dolotu).
    pub q_rob_max: f64,
    pub n0_tip_rpm: f64,
    pub n0_flow_rpm: f64,
    pub n0_rpm: f64,
    pub n_opt_rpm: f64,
    pub limit: SpeedLimit,
}

/// Funkcja wypływu Ψ(β) (zwiad.pdf, Kierunek B pkt 27).
pub fn psi(beta: f64) -> f64 {
    let b = beta.clamp(0.0, 1.0);
    let g = GAMMA;
    let inner = 2.0 * g / (g - 1.0) * (b.powf(2.0 / g) - b.powf((g + 1.0) / g));
    inner.max(0.0).sqrt()
}

/// β = p_atm / (p_rob + p_atm).
pub fn pressure_ratio(p_rob: f64) -> f64 {
    P_ATM / (p_rob.max(0.0) + P_ATM)
}

/// Φ i reżim przepływu dla nadciśnienia p_rob.
pub fn flow_factor(p_rob: f64) -> (f64, FlowRegime) {
    let beta = pressure_ratio(p_rob);
    if beta <= CRITICAL_PRESSURE_RATIO {
        (CHOKED_FLOW_FACTOR, FlowRegime::Choked)
    } else {
        (psi(beta), FlowRegime::Subcritical { beta })
    }
}

/// n_0,tip = 60·v_tip,max/(π·D_s) [obr/min].
pub fn n0_tip(v_tip_max: f64, d_s: f64) -> f64 {
    60.0 * v_tip_max / (PI * d_s)
}

/// Wzory 14–15.
pub fn compute(geom: &Geometry, c: &EmpiricalCoeffs, p_rob: f64) -> FlowResult {
    let (phi, regime) = flow_factor(p_rob);
    let q_rob_max = phi * c.c_d * geom.a_in * sqrt_rt();
    let n0_tip_rpm = n0_tip(c.v_tip_max, geom.d_s);
    let n0_flow_rpm = 60.0 * q_rob_max / (geom.v_g * c.eps_fill * c.k_leak);
    let (n0_rpm, limit) = if n0_tip_rpm <= n0_flow_rpm {
        (n0_tip_rpm, SpeedLimit::TipSpeed)
    } else {
        (n0_flow_rpm, SpeedLimit::InletFlow)
    };
    FlowResult {
        regime,
        flow_factor: phi,
        q_rob_max,
        n0_tip_rpm,
        n0_flow_rpm,
        n0_rpm,
        n_opt_rpm: 0.5 * n0_rpm,
        limit,
    }
}

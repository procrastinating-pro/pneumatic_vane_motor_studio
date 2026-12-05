//! Ścieżka (C): zużycie powietrza (wzór 6), spadek ciśnienia w wężu (wzory 18–21)
//! i pętla zbieżności p_rob → Q_air → Δp_wąż → p_rob (spec. D11, D12).

use std::f64::consts::PI;

use serde::{Deserialize, Serialize};

use super::flow::{self, FlowResult};
use super::geometry::Geometry;
use crate::constants::{NU_0, P_ATM, RHO_0};
use crate::empirical::EmpiricalCoeffs;
use crate::input::{Hose, SupplyInput};

/// Zużycie powietrza swobodnego — wzór 6, w SI [m³/s FAD].
///
/// `p_gauge` — nadciśnienie na wlocie (p_rob w ścieżce B, p_req w ścieżce A).
pub fn air_consumption(v_g: f64, n_rpm: f64, eps_fill: f64, k_leak: f64, p_gauge: f64) -> f64 {
    v_g * (n_rpm / 60.0) * eps_fill * ((p_gauge + P_ATM) / P_ATM) * k_leak
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FrictionModel {
    /// Brak przepływu.
    NoFlow,
    /// λ = 64/Re dla Re < 3000 (spoza PDF, spec. D12).
    Laminar,
    /// Blasius w zakresie ważności 3000 ≤ Re ≤ 10⁵.
    Blasius,
    /// Blasius użyty dla Re > 10⁵ (jak przykład HEAVY, spec. D12).
    BlasiusExtrapolated,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HoseFlow {
    pub pi_komp: f64,
    /// Strumień rzeczywisty przy p_komp [m³/s].
    pub q_rzecz: f64,
    pub velocity: f64,
    pub rho: f64,
    pub nu: f64,
    pub re: f64,
    pub lambda_f: f64,
    pub friction_model: FrictionModel,
    pub delta_p: f64,
}

/// Wzory 18–21 dla zadanego strumienia FAD.
pub fn pressure_drop(q_air_fad: f64, p_komp: f64, hose: &Hose) -> HoseFlow {
    let pi_komp = (p_komp + P_ATM) / P_ATM;
    let q_rzecz = q_air_fad / pi_komp;
    let area = PI * hose.d * hose.d / 4.0;
    let velocity = q_rzecz / area;
    let rho = RHO_0 * pi_komp;
    let nu = NU_0 / pi_komp;
    let re = velocity * hose.d / nu;
    let (lambda_f, friction_model) = if re.is_nan() || re <= 0.0 {
        (0.0, FrictionModel::NoFlow)
    } else if re < 3000.0 {
        (64.0 / re, FrictionModel::Laminar)
    } else if re <= 1e5 {
        (0.3164 / re.powf(0.25), FrictionModel::Blasius)
    } else {
        (0.3164 / re.powf(0.25), FrictionModel::BlasiusExtrapolated)
    };
    let delta_p = if matches!(friction_model, FrictionModel::NoFlow) {
        0.0
    } else {
        (lambda_f * hose.length / hose.d + hose.zeta_sum) * rho * velocity * velocity / 2.0
    };
    HoseFlow {
        pi_komp,
        q_rzecz,
        velocity,
        rho,
        nu,
        re,
        lambda_f,
        friction_model,
        delta_p,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SupplyResult {
    /// Efektywne nadciśnienie na wlocie silnika [Pa].
    pub p_rob: f64,
    /// Π = (p_rob + p_atm)/p_atm.
    pub pi_rob: f64,
    /// Zapotrzebowanie na powietrze swobodne Q_air [m³/s FAD].
    pub q_air: f64,
    pub flow: FlowResult,
    pub hose: HoseFlow,
    pub iterations: u32,
    pub converged: bool,
}

/// Kryterium zbieżności |Δp_rob| [Pa] (spec. D11).
pub const CONVERGENCE_TOL: f64 = 1.0;
/// Maksymalna liczba iteracji (spec. D11).
pub const MAX_ITERATIONS: u32 = 25;

/// Pętla p_rob → n_opt → Q_air → Δp_wąż → p_rob.
pub fn solve(geom: &Geometry, c: &EmpiricalCoeffs, supply: &SupplyInput) -> SupplyResult {
    let evaluate = |p_rob: f64| {
        let fl = flow::compute(geom, c, p_rob);
        let q_air = air_consumption(geom.v_g, fl.n_opt_rpm, c.eps_fill, c.k_leak, p_rob);
        let hose = pressure_drop(q_air, supply.p_komp, &supply.hose);
        (fl, q_air, hose)
    };

    let mut p_rob = supply.p_komp;
    let mut iterations = 0;
    let mut converged = false;
    while iterations < MAX_ITERATIONS {
        iterations += 1;
        let (_, _, hose) = evaluate(p_rob);
        let next = (supply.p_komp - hose.delta_p).max(0.0);
        let change = (next - p_rob).abs();
        p_rob = next;
        if change < CONVERGENCE_TOL {
            converged = true;
            break;
        }
    }
    let (flow, q_air, hose) = evaluate(p_rob);
    SupplyResult {
        p_rob,
        pi_rob: (p_rob + P_ATM) / P_ATM,
        q_air,
        flow,
        hose,
        iterations,
        converged,
    }
}

/// Czas pracy przerywanej ze zbiornika [s] (zwiad.pdf, Kierunek A pkt 17).
///
/// Zwraca `None`, gdy sprężarka pokrywa zapotrzebowanie lub zbiornik jest poniżej p_req.
pub fn tank_run_time(
    tank_volume: f64,
    p_charge: f64,
    p_required: f64,
    q_air: f64,
    q_komp_fad: f64,
) -> Option<f64> {
    let deficit = q_air - q_komp_fad;
    if deficit <= 0.0 || p_charge <= p_required {
        return None;
    }
    Some(tank_volume * (p_charge - p_required) / (P_ATM * deficit))
}

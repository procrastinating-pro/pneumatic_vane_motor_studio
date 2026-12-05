//! Osiągi silnika — wzory 12, 13, 16 i charakterystyka M(n), P(n).

use std::f64::consts::PI;

use serde::{Deserialize, Serialize};

use crate::units::rpm_to_rad_s;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Performance {
    /// Moment utyku M_stall [N·m] (wzór 12).
    pub m_stall: f64,
    /// Moment rozruchowy M_start [N·m] (wzór 13).
    pub m_start: f64,
    /// Moment roboczy M_rob = 0.5·M_stall [N·m].
    pub m_rob: f64,
    /// Moc maksymalna P_max [W] (wzór 16).
    pub p_max: f64,
    pub n0_rpm: f64,
    pub n_opt_rpm: f64,
    /// Moment tarcia statycznego M_tarcia = p_th·η_m0·V_g/(2π) [N·m] (rozdz. 1).
    pub m_friction_static: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CurvePoint {
    pub n_rpm: f64,
    pub torque: f64,
    pub power: f64,
}

/// M_stall = (p_rob − p_th)·V_g·η_m0/(2π) — wzór 12 (może być ≤ 0).
pub fn stall_torque(p_rob: f64, p_th: f64, v_g: f64, eta_m0: f64) -> f64 {
    (p_rob - p_th) * v_g * eta_m0 / (2.0 * PI)
}

impl Performance {
    /// Zwraca `None`, gdy p_rob ≤ p_th (tarcie blokuje wirnik).
    pub fn compute(
        p_rob: f64,
        p_th: f64,
        v_g: f64,
        eta_m0: f64,
        k_start: f64,
        n0_rpm: f64,
    ) -> Option<Self> {
        if p_rob <= p_th {
            return None;
        }
        let m_stall = stall_torque(p_rob, p_th, v_g, eta_m0);
        Some(Self {
            m_stall,
            m_start: k_start * m_stall,
            m_rob: 0.5 * m_stall,
            p_max: PI * m_stall * n0_rpm / 120.0,
            n0_rpm,
            n_opt_rpm: 0.5 * n0_rpm,
            m_friction_static: p_th * eta_m0 * v_g / (2.0 * PI),
        })
    }

    /// M(n) = M_stall·(1 − n/n_0), przycięte do [0, M_stall].
    pub fn torque_at(&self, n_rpm: f64) -> f64 {
        if self.n0_rpm <= 0.0 {
            return 0.0;
        }
        (self.m_stall * (1.0 - n_rpm / self.n0_rpm)).clamp(0.0, self.m_stall)
    }

    /// P(n) = M(n)·2πn/60.
    pub fn power_at(&self, n_rpm: f64) -> f64 {
        self.torque_at(n_rpm) * rpm_to_rad_s(n_rpm)
    }

    /// Charakterystyka od 0 do n_0 (`points` ≥ 2).
    pub fn curve(&self, points: usize) -> Vec<CurvePoint> {
        let points = points.max(2);
        (0..points)
            .map(|i| {
                let n = self.n0_rpm * i as f64 / (points - 1) as f64;
                CurvePoint {
                    n_rpm: n,
                    torque: self.torque_at(n),
                    power: self.power_at(n),
                }
            })
            .collect()
    }
}

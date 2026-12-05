//! Ścieżka (C): skalowanie charakterystyki dla ciśnień ≠ p_nom — wzory 22–24 (spec. D13).

use serde::{Deserialize, Serialize};

use super::performance::Performance;
use crate::error::{PvmError, require_non_negative};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SweepPoint {
    /// Nadciśnienie robocze p [Pa].
    pub p: f64,
    pub k_m: f64,
    pub k_n: f64,
    pub k_p: f64,
    pub m_stall: f64,
    pub m_rob: f64,
    pub n0_rpm: f64,
    pub p_max: f64,
    /// `false` gdy p ≤ p_th (brak rozruchu).
    pub runs: bool,
}

/// (k_M, k_n) dla ciśnienia p — wzory 22–23, z przycięciem do 0 (spec. D13).
pub fn scale_factors(p: f64, p_nom: f64, p_th: f64) -> (f64, f64) {
    let k_m = ((p - p_th) / (p_nom - p_th)).max(0.0);
    let base = (p - 0.5 * p_th) / (p_nom - 0.5 * p_th);
    let k_n = if base > 0.0 { base.powf(0.55) } else { 0.0 };
    (k_m, k_n)
}

/// Punkt charakterystyki przy ciśnieniu `p`, względem punktu projektowego (p_nom = p_rob).
pub fn scale_point(nominal: &Performance, p_nom: f64, p_th: f64, p: f64) -> SweepPoint {
    let (k_m, k_n) = scale_factors(p, p_nom, p_th);
    let k_p = k_m * k_n;
    SweepPoint {
        p,
        k_m,
        k_n,
        k_p,
        m_stall: nominal.m_stall * k_m,
        m_rob: nominal.m_rob * k_m,
        n0_rpm: nominal.n0_rpm * k_n,
        p_max: nominal.p_max * k_p,
        runs: p > p_th,
    }
}

/// Krzywa wrażliwości momentu / obrotów / mocy w funkcji ciśnienia.
pub fn pressure_sweep(
    nominal: &Performance,
    p_nom: f64,
    p_th: f64,
    p_from: f64,
    p_to: f64,
    steps: usize,
) -> Result<Vec<SweepPoint>, PvmError> {
    require_non_negative("p_from", p_from)?;
    require_non_negative("p_to", p_to)?;
    if p_to < p_from {
        return Err(PvmError::invalid("p_to", "p_to musi być ≥ p_from"));
    }
    if p_nom <= p_th {
        return Err(PvmError::invalid("p_nom", "punkt nominalny poniżej progu tarcia"));
    }
    let steps = steps.max(2);
    Ok((0..steps)
        .map(|i| {
            let p = p_from + (p_to - p_from) * i as f64 / (steps - 1) as f64;
            scale_point(nominal, p_nom, p_th, p)
        })
        .collect())
}

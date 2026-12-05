//! Wykonalne warianty: przeszukiwanie geometrii silnika przy ustalonym korpusie i zasilaniu.
//!
//! Nie dodaje żadnych nowych wzorów — każdy kandydat to zwykłe wywołanie [`design`], a ocena
//! opiera się wyłącznie na jego diagnostyce i osiągach. Zmieniane są tylko parametry geometrii
//! rotora/łopatek i dolotu (z, κ_r, α_v, λ_L, b_v, d_in); korpus, materiał, zasilanie, wał i współczynniki
//! zostają takie, jak ustawił użytkownik.
//!
//! Wariant jest **wykonalny**, gdy nie ma błędów krytycznych (z przekładnią włącznie, jeśli jest).
//! Kolejność: lepszy cel, potem mniej ostrzeżeń; na liście zawsze jest też najlepszy wariant bez
//! ostrzeżeń (jeśli istnieje).

use serde::{Deserialize, Serialize};

use crate::design::{DesignReport, design};
use crate::diagnostics::Severity;
use crate::input::{DesignInput, Dim};

/// Co optymalizować.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Goal {
    /// Największa moc maksymalna P_max (na wyjściu przekładni, jeśli jest).
    Power,
    /// Największy moment utyku (na wyjściu przekładni, jeśli jest).
    Torque,
    /// Najwięcej mocy z litra powietrza: P_max / Q_air.
    AirEfficiency,
}

impl Goal {
    pub const ALL: [Goal; 3] = [Goal::Power, Goal::Torque, Goal::AirEfficiency];

    pub fn label(self) -> &'static str {
        match self {
            Goal::Power => "największa moc",
            Goal::Torque => "największy moment",
            Goal::AirEfficiency => "najmniej powietrza na wat",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Variant {
    pub input: DesignInput,
    /// Wartość celu (W, N·m albo W/(m³/s)).
    pub score: f64,
    pub warnings: usize,
    /// Moc maksymalna [W] i moment utyku [N·m] — na wyjściu przekładni, jeśli jest.
    pub p_max: f64,
    pub m_stall: f64,
    /// Obroty bez obciążenia [obr/min] — na wyjściu przekładni, jeśli jest.
    pub n0_rpm: f64,
    pub q_air: f64,
    /// Najcieńsze miejsce: piasta / materiał między rowkami [m].
    pub hub_wall: f64,
    pub groove_web: f64,
    /// To jest obecny projekt (dla porównania).
    pub current: bool,
    /// Wymiary wynikowe do pokazania: κ_r, λ_L, d_in [m].
    pub kappa_r: f64,
    pub lambda_l: f64,
    pub d_in: f64,
    /// Przełożenie przekładni (1 = bez przekładni).
    pub ratio: f64,
}

/// Przestrzeń przeszukiwania (siatka).
const Z: [u8; 3] = [4, 6, 8];
const KAPPA: [f64; 9] = [0.76, 0.78, 0.80, 0.82, 0.84, 0.86, 0.88, 0.90, 0.92];
const ALPHA: [f64; 8] = [0.0, 5.0, 10.0, 15.0, 20.0, 25.0, 30.0, 35.0];
const LAMBDA: [f64; 6] = [0.60, 0.70, 0.80, 0.90, 1.00, 1.10];
const B_V: [f64; 4] = [1.0e-3, 1.5e-3, 2.0e-3, 2.5e-3];
/// Otwór wlotowy jako ułamek D_s — często to on ogranicza obroty i moc.
const D_IN: [f64; 5] = [0.10, 0.117, 0.14, 0.17, 0.20];
/// Najwięcej kandydatów przeliczanych z dopasowaną przekładnią (dobór przekładni jest wolny).
const MAX_FINALISTS: usize = 150;

fn evaluate(input: DesignInput, r: &DesignReport, goal: Goal) -> Option<Variant> {
    if r.diagnostics.iter().any(|d| d.severity == Severity::CriticalError) {
        return None;
    }
    let perf = r.performance?;
    let (p_max, m_stall, n0) = match &r.gearbox {
        Some(g) => (g.p_out.unwrap_or(perf.p_max * g.eta_g), g.m_out_stall.unwrap_or(0.0), perf.n0_rpm / g.ratio),
        None => (perf.p_max, perf.m_stall, perf.n0_rpm),
    };
    let q_air = r.supply.q_air;
    let score = match goal {
        Goal::Power => p_max,
        Goal::Torque => m_stall,
        Goal::AirEfficiency => {
            if q_air > 0.0 {
                p_max / q_air
            } else {
                0.0
            }
        }
    };
    Some(Variant {
        warnings: r.diagnostics.iter().filter(|d| d.severity == Severity::Warning).count(),
        input,
        score,
        p_max,
        m_stall,
        n0_rpm: n0,
        q_air,
        hub_wall: r.rotor_hub.hub_wall,
        groove_web: r.rotor_hub.groove_web,
        current: false,
        kappa_r: r.geometry.kappa_r,
        lambda_l: r.geometry.lambda_l,
        d_in: r.geometry.d_in,
        ratio: r.gearbox.as_ref().map_or(1.0, |g| g.ratio),
    })
}

/// Wartość w „koszykach” co 0,5 % (logarytmicznie) — remisy w granicach 0,5 % bez łamania
/// porządku (porównanie z tolerancją nie jest przechodnie).
fn bucket(x: f64) -> i64 {
    if x > 0.0 && x.is_finite() { (x.ln() / 0.005_f64.ln_1p()).round() as i64 } else { i64::MIN }
}

/// Porównanie: cel, potem mniej ostrzeżeń, potem moment, moc, mniej powietrza.
fn better(a: &Variant, b: &Variant) -> std::cmp::Ordering {
    bucket(b.score)
        .cmp(&bucket(a.score))
        .then(a.warnings.cmp(&b.warnings))
        .then(bucket(b.m_stall).cmp(&bucket(a.m_stall)))
        .then(bucket(b.p_max).cmp(&bucket(a.p_max)))
        .then(a.q_air.total_cmp(&b.q_air))
}

/// Szuka wykonalnych wariantów. `adjust` jest wołane na finalistach przed oceną (np. dobór
/// przekładni do nowego silnika). Zwraca najwyżej `n` wariantów o wyraźnie różnych osiągach.
pub fn feasible_variants(base: &DesignInput, goal: Goal, n: usize, adjust: &dyn Fn(&mut DesignInput)) -> Vec<Variant> {
    let alphas: &[f64] = if base.motor.reversible { &[0.0] } else { &ALPHA };
    let mut first: Vec<Variant> = Vec::new();
    // obecny projekt zawsze oceniany (taki, jaki jest) — punkt odniesienia na liście
    let current = design(base).ok().and_then(|r| evaluate(base.clone(), &r, goal)).map(|v| Variant { current: true, ..v });
    for &z in &Z {
        for &kappa in &KAPPA {
            for &alpha in alphas {
                for &lambda in &LAMBDA {
                    for (&b_v, &d_in) in B_V.iter().flat_map(|b| D_IN.iter().map(move |d| (b, d))) {
                        let mut i = base.clone();
                        i.motor.inlet_diameter = Dim::Ratio(d_in);
                        i.motor.z = z;
                        i.motor.rotor = Dim::Ratio(kappa);
                        i.motor.alpha_v_deg = alpha;
                        i.motor.length = Dim::Ratio(lambda);
                        i.motor.b_v = b_v;
                        if let Ok(r) = design(&i) {
                            // pierwszy przesiew bez przekładni: problemy przekładni rozstrzygnie dobór
                            let motor_only = DesignReport {
                                diagnostics: r
                                    .diagnostics
                                    .iter()
                                    .filter(|d| !(is_gear_diag(d.code) || d.message.starts_with("Stopień")))
                                    .cloned()
                                    .collect(),
                                ..r
                            };
                            if let Some(v) = evaluate(i, &motor_only, goal) {
                                first.push(v);
                            }
                        }
                    }
                }
            }
        }
    }
    first.sort_by(better);

    // finaliści: z dopasowaną przekładnią i pełną diagnostyką; liczymy po kolei, aż lista
    // będzie pełna (najmocniejsze silniki często przeciążają przekładnię)
    let same = |a: &Variant, b: &Variant| {
        let close = |x: f64, y: f64| (x - y).abs() <= 0.02 * x.abs().max(y.abs());
        close(a.p_max, b.p_max) && close(a.m_stall, b.m_stall)
    };
    let mut fin: Vec<Variant> = Vec::new();
    let mut best_clean: Option<Variant> = None;
    let mut checked = 0;
    for v in first {
        if checked >= MAX_FINALISTS || (fin.len() >= n && best_clean.is_some()) {
            break;
        }
        // kandydat prawie taki sam jak już przyjęty — szkoda czasu na dobór przekładni
        if fin.iter().any(|f| same(f, &v)) {
            continue;
        }
        checked += 1;
        let mut i = v.input;
        adjust(&mut i);
        let Ok(r) = design(&i) else { continue };
        let Some(v) = evaluate(i, &r, goal) else { continue };
        if v.warnings == 0 && best_clean.as_ref().is_none_or(|b| better(&v, b).is_lt()) {
            best_clean = Some(v.clone());
        }
        if fin.len() < n && !fin.iter().any(|f| same(f, &v)) {
            fin.push(v);
        }
    }
    // obecny projekt na liście, jeśli wykonalny i nie dubluje innego wariantu
    if let Some(c) = current {
        fin.retain(|f| !same(f, &c));
        fin.push(c);
    }
    fin.sort_by(better);
    // zawsze pokaż najlepszy wariant bez ostrzeżeń
    if let Some(c) = best_clean {
        if !fin.iter().any(|f| f.warnings == 0) {
            if fin.len() >= n {
                fin.pop();
            }
            fin.push(c);
            fin.sort_by(better);
        }
    }
    fin
}

fn is_gear_diag(code: crate::diagnostics::DiagCode) -> bool {
    use crate::diagnostics::DiagCode::*;
    matches!(
        code,
        CoaxialityCondition | AssemblyCondition | NeighbourCondition | ToothShear | LewisYOutOfRange | RimTooThin | SunHubThin | PlanetBearingWallThin
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Preset;

    #[test]
    fn variants_are_feasible_and_sorted() {
        let base = DesignInput::preset(Preset::Standard);
        let v = feasible_variants(&base, Goal::Power, 6, &|_| {});
        assert!(!v.is_empty());
        for w in v.windows(2) {
            assert!(better(&w[0], &w[1]) != std::cmp::Ordering::Greater);
        }
        for x in &v {
            let r = design(&x.input);
            assert!(r.is_ok_and(|r| r.diagnostics.iter().all(|d| d.severity != Severity::CriticalError)));
        }
    }

    #[test]
    fn reversible_search_keeps_radial_grooves() {
        let mut base = DesignInput::preset(Preset::Standard);
        base.motor.reversible = true;
        base.motor.alpha_v_deg = 0.0;
        let v = feasible_variants(&base, Goal::Torque, 4, &|_| {});
        assert!(!v.is_empty(), "STANDARD dwukierunkowy ma wykonalny wariant (κ_r ≥ 0.86)");
        assert!(v.iter().all(|x| x.input.motor.reversible && x.input.motor.alpha_v_deg == 0.0));
    }
}

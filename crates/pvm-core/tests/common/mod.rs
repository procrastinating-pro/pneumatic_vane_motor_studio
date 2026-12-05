//! Wspólne narzędzia testów regresyjnych (tolerancje: spec. D31).
#![allow(dead_code)]

/// Wartości bezpośrednio ze wzorów: 0.5 % względnie.
pub const DIRECT: f64 = 0.005;
/// Wartości z łańcucha p_rob → Q_air → Δp (PDF zaokrągla wyniki pośrednie): 1.5 %.
pub const CHAIN: f64 = 0.015;

/// Porównanie względne.
#[track_caller]
pub fn rel(label: &str, actual: f64, expected: f64, tol: f64) {
    let err = ((actual - expected) / expected).abs();
    assert!(
        err <= tol,
        "{label}: obliczono {actual:.6e}, PDF {expected:.6e} (błąd {:.3} % > {:.2} %)",
        err * 100.0,
        tol * 100.0
    );
}

/// Porównanie bezwzględne (dla wartości drukowanych z małą liczbą cyfr).
#[track_caller]
pub fn abs(label: &str, actual: f64, expected: f64, tol: f64) {
    assert!(
        (actual - expected).abs() <= tol,
        "{label}: obliczono {actual:.6}, PDF {expected:.6} (|Δ| > {tol})"
    );
}

pub fn mm(x: f64) -> f64 {
    x * 1e-3
}
pub fn bar(x: f64) -> f64 {
    x * 1e5
}
pub fn lpm(x: f64) -> f64 {
    x / 60_000.0
}
pub fn mnm(x: f64) -> f64 {
    x * 1e-3
}
pub fn mpa(x: f64) -> f64 {
    x * 1e6
}

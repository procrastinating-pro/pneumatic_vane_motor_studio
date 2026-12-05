//! Fizyka silnika: geometria (wzory 7–11), przepływ (14–15), wąż (18–21),
//! osiągi (12–13, 16), skalowanie ciśnienia (22–24).

pub mod flow;
pub mod geometry;
pub mod hose;
pub mod performance;
pub mod scaling;

/// Zaokrąglenie w górę do kroku (z tolerancją na szum zmiennoprzecinkowy).
pub(crate) fn ceil_to_step(x: f64, step: f64) -> f64 {
    ((x / step) - 1e-9).ceil() * step
}

/// Zaokrąglenie do najbliższej wielokrotności kroku.
pub(crate) fn round_to_step(x: f64, step: f64) -> f64 {
    (x / step).round() * step
}

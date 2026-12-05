//! Konwersje jednostek warsztatowych ↔ SI. Używać wyłącznie na granicy wejścia/wyjścia.

/// mm → m
pub fn mm(x: f64) -> f64 {
    x * 1e-3
}
/// m → mm
pub fn to_mm(x: f64) -> f64 {
    x * 1e3
}
/// bar → Pa
pub fn bar(x: f64) -> f64 {
    x * 1e5
}
/// Pa → bar
pub fn to_bar(x: f64) -> f64 {
    x * 1e-5
}
/// MPa → Pa
pub fn mpa(x: f64) -> f64 {
    x * 1e6
}
/// Pa → MPa
pub fn to_mpa(x: f64) -> f64 {
    x * 1e-6
}
/// l/min → m³/s
pub fn lpm(x: f64) -> f64 {
    x / 60_000.0
}
/// m³/s → l/min
pub fn to_lpm(x: f64) -> f64 {
    x * 60_000.0
}
/// litry → m³
pub fn litre(x: f64) -> f64 {
    x * 1e-3
}
/// m³ → litry
pub fn to_litre(x: f64) -> f64 {
    x * 1e3
}
/// m³ → mm³
pub fn to_mm3(x: f64) -> f64 {
    x * 1e9
}
/// N·m → mN·m
pub fn to_mnm(x: f64) -> f64 {
    x * 1e3
}
/// stopnie → radiany
pub fn deg(x: f64) -> f64 {
    x.to_radians()
}
/// obr/min → rad/s
pub fn rpm_to_rad_s(n: f64) -> f64 {
    n * std::f64::consts::PI / 30.0
}
/// kN → N
pub fn kn(x: f64) -> f64 {
    x * 1e3
}

//! Formatowanie wartości SI w jednostkach warsztatowych.

pub fn mm(x: f64) -> String {
    format!("{:.2} mm", x * 1e3)
}
pub fn mm3(x: f64) -> String {
    format!("{:.0} mm³", x * 1e9)
}
pub fn bar(x: f64) -> String {
    format!("{:.2} bar", x * 1e-5)
}
pub fn lpm(x: f64) -> String {
    format!("{:.1} l/min", x * 60_000.0)
}
pub fn rpm(x: f64) -> String {
    format!("{x:.0} obr/min")
}
/// Moment: mNm poniżej 1 N·m, inaczej N·m.
pub fn torque(x: f64) -> String {
    if x.abs() < 1.0 {
        format!("{:.1} mNm", x * 1e3)
    } else {
        format!("{x:.3} Nm")
    }
}
pub fn watt(x: f64) -> String {
    format!("{x:.1} W")
}
pub fn mpa(x: f64) -> String {
    format!("{:.1} MPa", x * 1e-6)
}
pub fn newton(x: f64) -> String {
    format!("{x:.1} N")
}
pub fn ms(x: f64) -> String {
    format!("{x:.2} m/s")
}
pub fn pct(x: f64) -> String {
    format!("{:.1} %", x * 100.0)
}
pub fn opt<T>(v: Option<T>, f: impl Fn(T) -> String) -> String {
    v.map_or_else(|| "—".to_string(), f)
}

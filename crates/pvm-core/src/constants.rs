//! Stałe fizyczne — `zwiad.pdf` rozdz. 2 i 4.

/// Ciśnienie atmosferyczne bezwzględne [Pa].
pub const P_ATM: f64 = 101_325.0;
/// Stała gazowa powietrza [J/(kg·K)].
pub const R_AIR: f64 = 287.05;
/// Temperatura zasilania [K] (20 °C).
pub const T_SUPPLY: f64 = 293.15;
/// Wykładnik adiabaty powietrza.
pub const GAMMA: f64 = 1.4;
/// Współczynnik przepływu krytycznego (Saint-Venant–Wantzel), wzór 14.
pub const CHOKED_FLOW_FACTOR: f64 = 0.6847;
/// Krytyczny stosunek ciśnień p_atm / p_bezwzgl.
pub const CRITICAL_PRESSURE_RATIO: f64 = 0.528;
/// Gęstość powietrza w warunkach normalnych [kg/m³], wzór 19.
pub const RHO_0: f64 = 1.204;
/// Lepkość kinematyczna powietrza w warunkach normalnych [m²/s], wzór 19.
pub const NU_0: f64 = 1.51e-5;
/// Domyślny współczynnik wypływu otworu z ostrymi krawędziami.
pub const C_D_DEFAULT: f64 = 0.65;

/// √(R_air·T) [m/s] — w PDF 290.08 m/s.
pub fn sqrt_rt() -> f64 {
    (R_AIR * T_SUPPLY).sqrt()
}

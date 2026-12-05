//! Zalecane zakresy parametrów z zwiad.pdf — jedno źródło dla diagnostyki (`range_check`)
//! i dla GUI (zielone pola na suwakach). Wartości w SI, kąty w stopniach.

/// Średnica zewnętrzna korpusu D_ext [m] (rozdz. 2).
pub const D_EXT: (f64, f64) = (15e-3, 80e-3);
/// Współczynnik ścianki k_w = t_wall / D_ext (wzór 7).
pub const K_W: (f64, f64) = (0.10, 0.125);
/// κ_r = D_r / D_s (wzór 8).
pub const KAPPA_R: (f64, f64) = (0.80, 0.85);
/// Luz wierzchołkowy δ_top [m] (rozdz. 2).
pub const DELTA_TOP: (f64, f64) = (0.10e-3, 0.20e-3);
/// Grubość łopatki b_v [m] (rozdz. 2).
pub const B_V: (f64, f64) = (1.0e-3, 2.5e-3);
/// Pochylenie rowka α_v [°] (rozdz. 2).
pub const ALPHA_V_DEG: (f64, f64) = (0.0, 35.0);
/// λ_L = L / D_s (rozdz. 2).
pub const LAMBDA_L: (f64, f64) = (0.60, 1.15);
/// Nadciśnienie zasilania p_komp [Pa] (rozdz. 2).
pub const P_KOMP: (f64, f64) = (2e5, 8e5);
/// Najmniejszy stosunek g_row / h_max (wzór 10) — poniżej łopatka się zakleszcza.
pub const G_ROW_FACTOR_MIN: f64 = 1.75;
/// Najmniejszy zalecany współczynnik bezpieczeństwa ścianki S_F (wzór 7, przykłady rozdz. 4).
pub const WALL_SAFETY_MIN: f64 = 3.5;

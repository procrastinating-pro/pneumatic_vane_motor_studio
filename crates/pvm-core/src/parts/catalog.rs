//! Katalogi części znormalizowanych.

use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------- łożyska

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BearingKind {
    Ball,
    Needle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BearingShield {
    /// Blaszki bezstykowe -ZZ (wał silnika).
    Zz,
    /// Uszczelnienia stykowe -2RS (wał wyjściowy).
    Rs2,
    /// Igiełkowe HK — bez osłon.
    None,
}

/// Pozycja katalogu łożysk; wymiary w [m], nośności w [N].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BearingSpec {
    pub designation: &'static str,
    pub kind: BearingKind,
    pub shield: BearingShield,
    pub d: f64,
    pub outer_d: f64,
    /// Szerokość B — † z przykładów PDF, pozostałe z katalogów producentów (spec. 9.1).
    pub width: f64,
    pub c_dyn: f64,
    pub c_stat: f64,
    pub n_max_rpm: f64,
}

#[allow(clippy::too_many_arguments)] // konstruktor wiersza tabeli katalogowej
const fn ball(
    designation: &'static str,
    shield: BearingShield,
    d_mm: f64,
    outer_mm: f64,
    width_mm: f64,
    c_kn: f64,
    c0_kn: f64,
    n_max: f64,
) -> BearingSpec {
    BearingSpec {
        designation,
        kind: BearingKind::Ball,
        shield,
        d: d_mm * 1e-3,
        outer_d: outer_mm * 1e-3,
        width: width_mm * 1e-3,
        c_dyn: c_kn * 1e3,
        c_stat: c0_kn * 1e3,
        n_max_rpm: n_max,
    }
}

const fn needle(
    designation: &'static str,
    d_mm: f64,
    outer_mm: f64,
    width_mm: f64,
    c_kn: f64,
    c0_kn: f64,
    n_max: f64,
) -> BearingSpec {
    BearingSpec {
        designation,
        kind: BearingKind::Needle,
        shield: BearingShield::None,
        d: d_mm * 1e-3,
        outer_d: outer_mm * 1e-3,
        width: width_mm * 1e-3,
        c_dyn: c_kn * 1e3,
        c_stat: c0_kn * 1e3,
        n_max_rpm: n_max,
    }
}

use BearingShield::{Rs2, Zz};

/// Katalog łożysk — zwiad.pdf rozdz. 3 (tabela łożysk).
pub const BEARINGS: [BearingSpec; 19] = [
    ball("MR63-ZZ", Zz, 3.0, 6.0, 2.5, 0.21, 0.07, 45_000.0),
    ball("683-ZZ", Zz, 3.0, 7.0, 3.0, 0.31, 0.11, 40_000.0),
    ball("623-ZZ", Zz, 3.0, 10.0, 4.0, 0.63, 0.22, 36_000.0),
    ball("684-ZZ", Zz, 4.0, 9.0, 4.0, 0.64, 0.23, 34_000.0),
    ball("624-ZZ", Zz, 4.0, 13.0, 5.0, 1.30, 0.49, 32_000.0),
    ball("685-ZZ", Zz, 5.0, 11.0, 5.0, 0.72, 0.28, 30_000.0),
    ball("625-ZZ", Zz, 5.0, 16.0, 5.0, 1.73, 0.67, 28_000.0),
    ball("626-ZZ", Zz, 6.0, 19.0, 6.0, 2.34, 0.95, 24_000.0),
    // [ZAŁ.] spoza zwiad.pdf — tylko do wyboru ręcznego (popularne 7 × 19 × 6); C, C₀ i n_max
    // jak 626 (ta sama średnica zewnętrzna i kulki), n_max obniżone jak dla uszczelnień stykowych.
    ball("607-2RS", Rs2, 7.0, 19.0, 6.0, 2.34, 0.95, 22_000.0),
    ball("608-2RS", Rs2, 8.0, 22.0, 7.0, 3.32, 1.37, 22_000.0),
    ball("6800-ZZ", Zz, 10.0, 19.0, 5.0, 1.72, 0.84, 22_000.0),
    ball("6900-ZZ", Zz, 10.0, 22.0, 6.0, 2.70, 1.27, 20_000.0),
    ball("6000-ZZ", Zz, 10.0, 26.0, 8.0, 4.58, 1.97, 19_000.0),
    ball("6001-ZZ", Zz, 12.0, 28.0, 8.0, 5.10, 2.39, 17_000.0),
    ball("6201-2RS", Rs2, 12.0, 32.0, 10.0, 6.89, 3.10, 16_000.0),
    needle("HK0408", 4.0, 8.0, 8.0, 1.76, 1.37, 26_000.0),
    needle("HK0609", 6.0, 10.0, 9.0, 2.81, 2.60, 22_000.0),
    needle("HK0810", 8.0, 12.0, 10.0, 3.69, 4.00, 19_000.0),
    needle("HK1010", 10.0, 14.0, 10.0, 4.29, 5.30, 17_000.0),
];

/// Pozycja katalogu po oznaczeniu (wybór ręczny łożyska).
pub fn bearing_by_designation(designation: &str) -> Option<&'static BearingSpec> {
    BEARINGS.iter().find(|b| b.designation == designation)
}

// ---------------------------------------------------------------- wpusty

/// Wpust pryzmatyczny DIN 6885-1 (wycinek, spec. 8.4); wymiary [m].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct KeySize {
    pub b: f64,
    pub h: f64,
    /// Głębokość rowka w piaście t₂.
    pub t2: f64,
}

/// (d_min wyłącznie, d_max włącznie, b, h, t₂) w mm. Pierwszy zakres obejmuje 6 mm.
const KEYS_MM: [(f64, f64, f64, f64, f64); 5] = [
    (5.99, 8.0, 2.0, 2.0, 1.0),
    (8.0, 10.0, 3.0, 3.0, 1.4),
    (10.0, 12.0, 4.0, 4.0, 1.8),
    (12.0, 17.0, 5.0, 5.0, 2.3),
    (17.0, 22.0, 6.0, 6.0, 2.8),
];

/// Wpust dla średnicy wału [m].
pub fn key_for_shaft(d: f64) -> Option<KeySize> {
    let d_mm = d * 1e3;
    KEYS_MM
        .iter()
        .find(|(lo, hi, ..)| d_mm > *lo + 1e-9 && d_mm <= *hi + 1e-9)
        .map(|&(_, _, b, h, t2)| KeySize {
            b: b * 1e-3,
            h: h * 1e-3,
            t2: t2 * 1e-3,
        })
}

// ---------------------------------------------------------------- uszczelnienia

/// Zakres ID metrycznych O-ringów dla danego CS (spec. D26, katalog tymczasowy):
/// ID całkowite [mm] od `min` do `max`.
pub fn oring_id_range_mm(cs: f64) -> Option<(u32, u32)> {
    let cs_mm = cs * 1e3;
    let table = [(1.0, 2, 30), (1.5, 3, 50), (2.0, 4, 80), (2.5, 8, 100)];
    table
        .iter()
        .find(|(c, ..)| (c - cs_mm).abs() < 1e-6)
        .map(|&(_, lo, hi)| (lo, hi))
}

/// Dopuszczalne CS O-ringów pokryw [m].
pub const COVER_CS_SERIES: [f64; 4] = [1.0e-3, 1.5e-3, 2.0e-3, 2.5e-3];

/// X-ring (Quad-Ring) AS568, CS 1.78 mm — ID [m] (spec. 10.2, D28).
pub const XRING_CS: f64 = 1.78e-3;
pub const XRING_IDS: [f64; 6] = [5.28e-3, 6.07e-3, 7.65e-3, 9.25e-3, 10.82e-3, 12.42e-3];

/// Simmering SC/TC: (d, D, B) [m] — zwiad.pdf rozdz. 3.
pub const LIP_SEALS: [(f64, f64, f64); 4] = [
    (6e-3, 12e-3, 4e-3),
    (8e-3, 14e-3, 4e-3),
    (10e-3, 18e-3, 5e-3),
    (12e-3, 22e-3, 5e-3),
];

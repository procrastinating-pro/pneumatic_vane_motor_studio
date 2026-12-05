//! # pvm-core
//!
//! Rdzeń obliczeniowy *Pneumatic Vane Motor Studio*.
//!
//! Jedynym źródłem prawdy dla fizyki, wzorów, katalogów i reguł jest opracowanie `zwiad.pdf` (poza repozytorium);
//! rozstrzygnięcia niejasności (D1–D31) są opisane w komentarzach przy implementacji.
//!
//! ## Konwencje
//! - Wewnątrz wyłącznie SI: m, Pa, N·m, m³/s, kg/m³. Wyjątek: prędkości obrotowe
//!   w obr/min (pola z sufiksem `_rpm`), bo w tych jednostkach są wzory PDF.
//! - Wszystkie ciśnienia (`p_komp`, `p_rob`, `p_th`, `p_req`) to **nadciśnienia**.
//! - Zużycie powietrza `q_air` to strumień powietrza swobodnego (FAD) w m³/s.
//! - Konwersje na jednostki warsztatowe: moduł [`units`].
//! - Błędne wejście → [`PvmError`]; przekroczenie granicy inżynierskiej →
//!   [`Diagnostic`] w raporcie (obliczenie liczy dalej, ile się da).
//!
//! ## Ścieżki obliczeniowe
//! - (B) [`design()`] — od średnicy D_ext do geometrii, osiągów i doboru części
//!   (zawiera pętlę spadku ciśnienia na wężu ze ścieżki C).
//! - (A) [`requirements_from_load()`] — od obciążenia do p_req, i, Q_air.
//! - (C) [`pressure_sweep()`] — skalowanie charakterystyki dla innych ciśnień.

pub mod constants;
pub mod design;
pub mod dfm;
pub mod diagnostics;
pub mod empirical;
pub mod error;
pub mod gear_profile;
pub mod gear_synth;
pub mod recommended;
pub mod gearbox;
pub mod input;
pub mod materials;
pub mod optimize;
pub mod parts;
pub mod path_a;
pub mod physics;
pub mod report;
pub mod units;

pub use design::{DesignReport, design};
pub use diagnostics::{DiagCode, Diagnostic, Severity};
pub use error::PvmError;
pub use input::{DesignInput, Dim, Preset};
pub use path_a::{LoadInput, LoadReport, requirements_from_load};
pub use physics::scaling::{SweepPoint, pressure_sweep};

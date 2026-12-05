//! Błędy twarde: nieprawidłowe lub niefizyczne dane wejściowe.
//!
//! Przekroczenia granic inżynierskich NIE są błędami — trafiają do diagnostyki raportu.

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Error)]
pub enum PvmError {
    #[error("nieprawidłowy parametr `{field}`: {reason}")]
    InvalidInput { field: &'static str, reason: String },

    #[error("geometria niewykonalna: {0}")]
    InfeasibleGeometry(String),
}

impl PvmError {
    pub fn invalid(field: &'static str, reason: impl Into<String>) -> Self {
        Self::InvalidInput {
            field,
            reason: reason.into(),
        }
    }
}

/// Wymaga skończonej wartości > 0.
pub(crate) fn require_positive(field: &'static str, value: f64) -> Result<(), PvmError> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(PvmError::invalid(
            field,
            format!("wymagana skończona wartość > 0, podano {value}"),
        ))
    }
}

/// Wymaga skończonej wartości ≥ 0.
pub(crate) fn require_non_negative(field: &'static str, value: f64) -> Result<(), PvmError> {
    if value.is_finite() && value >= 0.0 {
        Ok(())
    } else {
        Err(PvmError::invalid(
            field,
            format!("wymagana skończona wartość ≥ 0, podano {value}"),
        ))
    }
}

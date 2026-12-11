//! Ręczny wybór łożysk: średnica wału = otwór łożyska, warunki doboru jako ostrzeżenia.

mod common;
use common::*;

use pvm_core::{DesignInput, DesignReport, DiagCode, Preset, PvmError, Severity, design};

fn standard(motor: Option<&str>, output: Option<&str>) -> Result<DesignReport, PvmError> {
    let mut i = DesignInput::preset(Preset::Standard);
    i.shaft.motor_bearing = motor.map(str::to_string);
    i.shaft.output_bearing = output.map(str::to_string);
    design(&i)
}

#[test]
fn own_bearings_626_and_607_set_shaft_diameters() -> Result<(), PvmError> {
    let r = standard(Some("626-ZZ"), Some("607-2RS"))?;
    assert!(!r.has_critical(), "{:#?}", r.diagnostics);
    let b = r.bearings_motor.as_ref().ok_or(PvmError::invalid("bearings", "brak"))?;
    assert_eq!(b.designation, "626-ZZ");
    abs("wał silnika", r.shaft.d, mm(6.0), 1e-12);
    let bo = r.bearings_output.as_ref().ok_or(PvmError::invalid("bearings_out", "brak"))?;
    assert_eq!(bo.designation, "607-2RS");
    let out = r.output_shaft.as_ref().ok_or(PvmError::invalid("output_shaft", "brak"))?;
    abs("wał wyjściowy = otwór 607", out.d, mm(7.0), 1e-12);
    assert!(r.has_with(DiagCode::BearingManual, Severity::Info));
    Ok(())
}

#[test]
fn auto_stays_unchanged_without_manual_choice() -> Result<(), PvmError> {
    let r = standard(None, None)?;
    assert!(!r.has(DiagCode::BearingManual));
    let bo = r.bearings_output.as_ref().ok_or(PvmError::invalid("bearings_out", "brak"))?;
    assert_eq!(bo.designation, "608-2RS");
    Ok(())
}

#[test]
fn oversized_bearing_is_warning_not_rejection() -> Result<(), PvmError> {
    // 6201-2RS: D = 32 mm > 0.58·40 = 23.2 mm
    let r = standard(None, Some("6201-2RS"))?;
    assert!(r.has_with(DiagCode::BearingManualOutOfSpec, Severity::Warning));
    let bo = r.bearings_output.as_ref().ok_or(PvmError::invalid("bearings_out", "brak"))?;
    assert_eq!(bo.designation, "6201-2RS");
    Ok(())
}

#[test]
fn bore_below_strength_minimum_is_critical() -> Result<(), PvmError> {
    // HEAVY: d_min wału silnika ≫ 3 mm
    let mut i = DesignInput::preset(Preset::Heavy);
    i.shaft.motor_bearing = Some("623-ZZ".into());
    let r = design(&i)?;
    assert!(r.has_with(DiagCode::ShaftThinnerThanRequired, Severity::CriticalError));
    Ok(())
}

#[test]
fn shaft_override_conflicting_with_bearing_is_critical() -> Result<(), PvmError> {
    let mut i = DesignInput::preset(Preset::Standard);
    i.shaft.d_override = Some(8e-3);
    i.shaft.motor_bearing = Some("626-ZZ".into());
    let r = design(&i)?;
    assert!(r.has_with(DiagCode::ShaftBearingMismatch, Severity::CriticalError));
    Ok(())
}

#[test]
fn unknown_designation_is_critical() -> Result<(), PvmError> {
    let r = standard(Some("999-XX"), None)?;
    assert!(r.has_with(DiagCode::BearingNotFound, Severity::CriticalError));
    Ok(())
}

#[test]
fn old_project_without_bearing_fields_loads_as_auto() -> Result<(), serde_json::Error> {
    let mut v = serde_json::to_value(DesignInput::preset(Preset::Standard))?;
    if let Some(sh) = v.get_mut("shaft").and_then(|s| s.as_object_mut()) {
        sh.remove("motor_bearing");
        sh.remove("output_bearing");
    }
    let back: DesignInput = serde_json::from_value(v)?;
    assert!(back.shaft.motor_bearing.is_none() && back.shaft.output_bearing.is_none());
    Ok(())
}

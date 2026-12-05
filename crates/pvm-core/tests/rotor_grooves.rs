//! Odstęp między rowkami łopatek i silnik dwukierunkowy.

use pvm_core::diagnostics::{DiagCode, Severity};
use pvm_core::physics::geometry::groove_web;
use pvm_core::{DesignInput, Dim, Preset, design};

fn has(r: &pvm_core::DesignReport, code: DiagCode, sev: Severity) -> bool {
    r.diagnostics.iter().any(|d| d.code == code && d.severity == sev)
}

#[test]
fn radial_grooves_web_matches_chord_formula() {
    // Rowki promieniowe: najbliżej są przy dnie, odległość osi = 2·(r − g)·sin(π/z).
    let (r, g, b, z) = (12.0e-3, 5.0e-3, 2.0e-3, 6u8);
    let expected = 2.0 * (r - g) * (std::f64::consts::PI / f64::from(z)).sin() - b;
    assert!((groove_web(r, g, 0.0, b, z) - expected).abs() < 1e-9);
}

#[test]
fn deep_inclined_grooves_overlap_is_critical() -> Result<(), pvm_core::PvmError> {
    let mut i = DesignInput::preset(Preset::Standard);
    i.motor.z = 8;
    i.motor.alpha_v_deg = 35.0;
    i.motor.groove_depth = Dim::Ratio(3.0);
    let r = design(&i)?;
    assert!(r.rotor_hub.groove_web < 0.0, "web = {}", r.rotor_hub.groove_web);
    assert!(r.rotor_hub.web_too_thin);
    assert!(has(&r, DiagCode::GrooveWebThin, Severity::CriticalError));
    Ok(())
}

#[test]
fn presets_have_enough_material_between_grooves() -> Result<(), pvm_core::PvmError> {
    for p in Preset::ALL {
        let r = design(&DesignInput::preset(p))?;
        assert!(!r.rotor_hub.web_too_thin, "{p:?}: {}", r.rotor_hub.groove_web);
    }
    Ok(())
}

#[test]
fn reversible_needs_radial_grooves() -> Result<(), pvm_core::PvmError> {
    let mut i = DesignInput::preset(Preset::Heavy);
    i.motor.reversible = true;
    i.motor.alpha_v_deg = 20.0;
    assert!(has(&design(&i)?, DiagCode::ReversibleInclinedGroove, Severity::CriticalError));
    i.motor.alpha_v_deg = 0.0;
    let r = design(&i)?;
    assert!(!has(&r, DiagCode::ReversibleInclinedGroove, Severity::CriticalError));
    assert!(has(&r, DiagCode::ReversibleInfo, Severity::Info));
    Ok(())
}

#[test]
fn reversible_flag_defaults_to_false_in_old_projects() -> Result<(), String> {
    let mut v = serde_json::to_value(DesignInput::preset(Preset::Standard)).map_err(|e| e.to_string())?;
    if let Some(m) = v.get_mut("motor").and_then(|m| m.as_object_mut()) {
        m.remove("reversible");
    }
    let i: DesignInput = serde_json::from_value(v).map_err(|e| e.to_string())?;
    assert!(!i.motor.reversible);
    Ok(())
}

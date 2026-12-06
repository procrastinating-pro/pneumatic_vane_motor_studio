//! Ustawienia części drukowanych: domyślny luz i zgodność ze starszymi plikami projektu.

use pvm_core::input::PRINT_BEARING_GAP_DEFAULT;
use pvm_core::{DesignInput, Preset};

#[test]
fn preset_has_default_bearing_gap() {
    let i = DesignInput::preset(Preset::Standard);
    assert!((i.print.bearing_gap - 0.2e-3).abs() < 1e-12);
}

#[test]
fn old_project_without_print_section_loads_with_default() -> Result<(), serde_json::Error> {
    let mut v = serde_json::to_value(DesignInput::preset(Preset::Standard))?;
    if let Some(obj) = v.as_object_mut() {
        obj.remove("print");
    }
    let back: DesignInput = serde_json::from_value(v)?;
    assert!((back.print.bearing_gap - PRINT_BEARING_GAP_DEFAULT).abs() < 1e-12);
    Ok(())
}

#[test]
fn bearing_gap_roundtrips_through_json() -> Result<(), serde_json::Error> {
    let mut i = DesignInput::preset(Preset::Standard);
    i.print.bearing_gap = 0.15e-3;
    let back: DesignInput = serde_json::from_str(&serde_json::to_string(&i)?)?;
    assert_eq!(back, i);
    Ok(())
}

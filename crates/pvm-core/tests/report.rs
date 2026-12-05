//! Raporty BOM / Markdown / CSV — spójność z doborem części.

use pvm_core::report::{bom, bom_csv, dfm_csv, markdown};
use pvm_core::{DesignInput, Preset, design};

fn standard() -> pvm_core::DesignReport {
    match design(&DesignInput::preset(Preset::Standard)) {
        Ok(r) => r,
        Err(e) => panic!("STANDARD musi się liczyć: {e}"),
    }
}

#[test]
fn bom_standard_matches_selection() {
    let b = bom(&standard());
    let find = |pos: &str| b.iter().find(|i| i.position == pos).cloned();
    let bearing = find("Łożysko wału silnika").unwrap_or_else(|| panic!("brak łożyska"));
    assert!(bearing.spec.starts_with("626-ZZ"), "{}", bearing.spec);
    assert_eq!(bearing.qty, 2);
    let oring = find("O-ring pokrywy").unwrap_or_else(|| panic!("brak O-ringu"));
    assert!(oring.spec.starts_with("27.0 × 1.5 mm"), "{}", oring.spec);
    assert_eq!(oring.qty, 2);
    assert!(find("Łożysko wyjścia").is_some_and(|i| i.spec.starts_with("608-2RS")));
    assert!(find("Sprężynki pod łopatki").is_some_and(|i| i.qty == 12));
}

#[test]
fn bom_csv_shape() {
    let r = standard();
    let csv = bom_csv(&r);
    assert!(csv.starts_with('\u{feff}'));
    let lines: Vec<&str> = csv.trim_end().split("\r\n").collect();
    assert_eq!(lines.len(), bom(&r).len() + 1);
    assert!(lines.iter().all(|l| l.matches(';').count() >= 4), "{csv}");
}

#[test]
fn dfm_csv_has_all_rows() {
    let r = standard();
    let csv = dfm_csv(&r);
    // Wiersze mogą zawierać cudzysłowy, ale nie nowe linie bez cudzysłowu.
    assert!(csv.matches("\r\n").count() > r.dfm.rows.len());
}

#[test]
fn markdown_contains_sections() {
    let md = markdown(&standard());
    for s in ["# Raport projektu", "## Geometria", "## Osiągi", "## Przekładnia", "### BOM", "## DFM", "## Diagnostyka", "626-ZZ"] {
        assert!(md.contains(s), "brak sekcji {s}");
    }
}

#[test]
fn design_input_json_roundtrip() {
    let input = DesignInput::preset(Preset::Heavy);
    let json = serde_json::to_string_pretty(&input).unwrap_or_else(|e| panic!("{e}"));
    let back: DesignInput = serde_json::from_str(&json).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(input, back);
}

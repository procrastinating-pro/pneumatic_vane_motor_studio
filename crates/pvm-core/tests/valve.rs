//! [ZAŁ.] Zawór rewersyjny i gniazdo szybkozłączki: dobór AUTO, wymuszenie, zgodność z BOM.

use pvm_core::diagnostics::DiagCode;
use pvm_core::input::PortSize;
use pvm_core::parts::valve::{PORT_THREADS, V_PORT_DESIGN};
use pvm_core::report::bom;
use pvm_core::{DesignInput, DesignReport, Preset, design};

fn with_valve(p: Preset, port: PortSize) -> DesignReport {
    let mut i = DesignInput::preset(p);
    i.motor.reversible = true;
    i.motor.alpha_v_deg = 0.0;
    i.valve.enabled = true;
    i.valve.port = port;
    match design(&i) {
        Ok(r) => r,
        Err(e) => panic!("{p:?}: {e}"),
    }
}

#[test]
fn auto_port_is_smallest_below_design_velocity() {
    for p in [Preset::Micro, Preset::Standard, Preset::Heavy] {
        let r = with_valve(p, PortSize::Auto);
        let Some(v) = &r.valve else { panic!("{p:?}: brak zaworu") };
        println!(
            "{p:?}: Q_max {:.1} l/min FAD, {:.3} l/s rzecz. → {} v = {:.1} m/s, kanały Ø{:.1}, suwak Ø{:.2}, O-ring {:.0}×{:.1} ({:.1} %), czołowy {:.0}×{:.1}, kołek Ø{:.0}×{:.0}",
            v.q_max_fad * 6e4,
            v.q_max_actual * 1e3,
            v.port.size.label(),
            v.v_port,
            v.channel_d * 1e3,
            v.spool_d * 1e3,
            v.spool_oring.id * 1e3,
            v.spool_oring.cs * 1e3,
            v.spool_oring.stretch * 100.0,
            v.face_oring.id * 1e3,
            v.face_oring.cs * 1e3,
            v.pin_d * 1e3,
            v.pin_len * 1e3,
        );
        assert!(v.auto);
        let largest = v.port.size == PORT_THREADS[PORT_THREADS.len() - 1].size;
        assert!(v.v_port <= V_PORT_DESIGN || largest);
        // mniejszy rozmiar z tablicy już by nie wystarczył
        let k = PORT_THREADS.iter().position(|t| t.size == v.port.size).unwrap_or(0);
        if k > 0 {
            let smaller = PORT_THREADS[k - 1];
            assert!(v.q_max_actual / (std::f64::consts::PI * smaller.bore.powi(2) / 4.0) > V_PORT_DESIGN);
        }
    }
}

#[test]
fn forced_small_port_warns_about_throttling() {
    let r = with_valve(Preset::Heavy, PortSize::M5);
    assert_eq!(r.valve.as_ref().map(|v| v.port.size), Some(PortSize::M5));
    assert!(r.has(DiagCode::PortVelocityHigh));
}

#[test]
fn valve_requires_reversible_motor() {
    let mut i = DesignInput::preset(Preset::Standard);
    i.valve.enabled = true;
    let r = design(&i).unwrap_or_else(|e| panic!("{e}"));
    assert!(r.valve.is_none());
    assert!(r.has(DiagCode::ValveNeedsReversible));
}

#[test]
fn bom_lists_valve_parts() {
    let r = with_valve(Preset::Standard, PortSize::Auto);
    let b = bom(&r);
    let Some(v) = &r.valve else { panic!("brak zaworu") };
    let fitting = b.iter().find(|i| i.position == "Szybkozłączka zasilania");
    assert!(fitting.is_some_and(|f| f.spec.contains(v.port.size.label())));
    assert!(b.iter().any(|i| i.position == "O-ring suwaka zaworu" && i.qty == 2));
    assert!(b.iter().any(|i| i.position == "O-ring czołowy kanałów A/B" && i.qty == 2));
    assert!(b.iter().any(|i| i.position == "Kołek ustalający suwak"));
}

#[test]
fn old_project_without_valve_loads_disabled() -> Result<(), serde_json::Error> {
    let mut v = serde_json::to_value(DesignInput::preset(Preset::Standard))?;
    if let Some(o) = v.as_object_mut() {
        o.remove("valve");
    }
    let back: DesignInput = serde_json::from_value(v)?;
    assert!(!back.valve.enabled);
    Ok(())
}

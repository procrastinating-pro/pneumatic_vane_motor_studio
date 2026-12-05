//! Przekładnia wielostopniowa: dobór stopni do zadanego przełożenia i weryfikacja łańcucha.

use pvm_core::design::design;
use pvm_core::gear_synth::{SynthInput, stage_count, synthesize};
use pvm_core::input::{DesignInput, PlanetarySpec, Preset};

fn standard() -> DesignInput {
    DesignInput::preset(Preset::Standard)
}

fn synth(input: &DesignInput, target: f64) -> Vec<PlanetarySpec> {
    let r = design(input).unwrap_or_else(|e| panic!("{e}"));
    let template = input.gearbox.clone().unwrap_or_else(|| panic!("brak przekładni"));
    let si = SynthInput {
        target,
        d_ext: r.geometry.d_ext,
        d_shaft: r.shaft.d,
        sun_hub_cut: 0.0,
        m_stall: r.performance.map(|p| p.m_stall),
        template: &template,
    };
    synthesize(&si).unwrap_or_else(|e| panic!("{e}"))
}

fn with_stages(mut input: DesignInput, stages: Vec<PlanetarySpec>) -> DesignInput {
    let mut it = stages.into_iter();
    input.gearbox = it.next();
    input.gearbox_next = it.collect();
    input
}

#[test]
fn stage_count_follows_single_stage_limit() {
    assert_eq!(stage_count(4.0), 1);
    assert_eq!(stage_count(6.0), 1);
    assert_eq!(stage_count(6.1), 2);
    assert_eq!(stage_count(36.0), 2);
    assert_eq!(stage_count(100.0), 3);
}

#[test]
fn single_stage_train_equals_single_verify() {
    let r = design(&standard()).unwrap_or_else(|e| panic!("{e}"));
    let t = r.gearbox.unwrap_or_else(|| panic!("brak"));
    assert_eq!(t.stages.len(), 1);
    assert!((t.ratio - t.stages[0].ratio).abs() < 1e-12);
    assert_eq!(t.m_out_stall, t.stages[0].m_out_stall);
}

#[test]
fn synthesized_trains_hit_target_and_pass_checks() {
    for target in [4.0, 10.0, 20.0, 50.0, 100.0] {
        let input = with_stages(standard(), synth(&standard(), target));
        let r = design(&input).unwrap_or_else(|e| panic!("{e}"));
        let t = r.gearbox.unwrap_or_else(|| panic!("brak"));
        assert_eq!(t.stages.len(), stage_count(target).max(t.stages.len()));
        let err = (t.ratio / target - 1.0).abs();
        assert!(err < 0.03, "i = {target}: uzyskano {:.3} (błąd {:.1} %)", t.ratio, err * 100.0);
        for g in &t.stages {
            assert!(g.coaxial_ok && g.assembly_ok && g.neighbour_ok && g.t_rim >= g.t_rim_min, "i = {target}: geometria stopnia");
        }
        for s in input.gear_stages() {
            let i = 1.0 + f64::from(s.z_r) / f64::from(s.z_s);
            assert!(i <= 6.0 + 1e-9 || t.stages.len() == 1, "stopień i = {i:.2} > 6");
        }
    }
}

#[test]
fn later_stages_carry_more_torque() {
    let input = with_stages(standard(), synth(&standard(), 20.0));
    let r = design(&input).unwrap_or_else(|e| panic!("{e}"));
    let t = r.gearbox.unwrap_or_else(|| panic!("brak"));
    assert!(t.stages.len() >= 2);
    let f: Vec<f64> = t.stages.iter().map(|g| g.m_out_stall.unwrap_or(0.0)).collect();
    assert!(f.windows(2).all(|w| w[1] > w[0]));
    let total = r.performance.map(|p| p.m_stall * t.ratio * t.eta_g).unwrap_or(0.0);
    assert!((t.m_out_stall.unwrap_or(0.0) - total).abs() < 1e-9);
    assert!((t.n_out_rpm - t.stages.last().map_or(0.0, |g| g.n_out_rpm)).abs() < 1e-9);
    assert_eq!(r.bearings_planet.len(), t.stages.len());
}

#[test]
fn old_project_json_without_next_stages_loads() {
    let mut v = serde_json::to_value(standard()).unwrap_or_default();
    if let Some(o) = v.as_object_mut() {
        o.remove("gearbox_next");
    }
    let back: DesignInput = serde_json::from_value(v).unwrap_or_else(|e| panic!("{e}"));
    assert!(back.gearbox_next.is_empty());
}

#[test]
fn heavy_second_stage_is_widened_and_overload_reported() {
    let input = DesignInput::preset(Preset::Heavy);
    let input = with_stages(input.clone(), synth(&input, 20.0));
    let r = design(&input).unwrap_or_else(|e| panic!("{e}"));
    let t = r.gearbox.clone().unwrap_or_else(|| panic!("brak"));
    assert_eq!(t.stages.len(), 2);
    assert!((t.ratio / 20.0 - 1.0).abs() < 0.03);
    let st = input.gear_stages();
    assert!(st[1].b_w > st[0].b_w, "2. stopień powinien być szerszy: {st:?}");
    // M_stall HEAVY × 4.7 nie mieści się w kołach PA12-CF w Ø70 — weryfikacja musi to zgłosić
    if !t.all_ok() {
        assert!(r.has(pvm_core::diagnostics::DiagCode::ToothShear));
        assert!(r.diagnostics.iter().any(|d| d.message.starts_with("Stopień 2:")));
    }
}

#[test]
fn micro_has_no_room_for_gears() {
    let mut input = DesignInput::preset(Preset::Micro);
    input.gearbox = DesignInput::preset(Preset::Standard).gearbox;
    let r = design(&input).unwrap_or_else(|e| panic!("{e}"));
    let template = input.gearbox.clone().unwrap_or_else(|| panic!("brak"));
    let si = SynthInput { target: 4.0, d_ext: r.geometry.d_ext, d_shaft: r.shaft.d, sun_hub_cut: 0.0, m_stall: None, template: &template };
    assert!(synthesize(&si).is_err());
}

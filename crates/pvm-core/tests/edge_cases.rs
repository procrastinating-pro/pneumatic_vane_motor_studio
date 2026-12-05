//! Przypadki brzegowe i ścieżki A / C.

mod common;
use common::*;

use pvm_core::diagnostics::Diagnostics;
use pvm_core::empirical::Lubrication;
use pvm_core::input::Dim;
use pvm_core::parts::bearing::select_motor_bearings;
use pvm_core::path_a::DriveKind;
use pvm_core::physics::flow::{FlowRegime, flow_factor, psi};
use pvm_core::{
    DesignInput, DiagCode, LoadInput, Preset, PvmError, Severity, design, requirements_from_load,
};

#[test]
fn cisnienie_ponizej_progu_tarcia() -> Result<(), PvmError> {
    let mut input = DesignInput::preset(Preset::Micro);
    input.supply.p_komp = bar(1.8); // p_th = 1.85 bar
    let r = design(&input)?;
    assert!(r.performance.is_none());
    assert!(r.has_with(DiagCode::PressureBelowThreshold, Severity::CriticalError));
    assert!(r.pressure_sweep(bar(2.0), bar(8.0), 10).is_err());
    Ok(())
}

#[test]
fn kolizja_rowka_z_walem_przy_alfa_0() -> Result<(), PvmError> {
    let mut input = DesignInput::preset(Preset::Micro);
    input.motor.alpha_v_deg = 0.0;
    let r = design(&input)?;
    abs("r_dno (α = 0)", r.geometry.r_dno, mm(1.4), 1e-9);
    assert!(r.rotor_hub.collision);
    assert!(r.has_with(DiagCode::GrooveShaftCollision, Severity::CriticalError));
    Ok(())
}

#[test]
fn funkcja_wyplywu_ciaglosc_i_podkrytycznosc() {
    abs("Ψ(0.528)", psi(0.528), 0.6847, 0.0005);
    let (phi, regime) = flow_factor(bar(0.5));
    assert!(matches!(regime, FlowRegime::Subcritical { .. }));
    assert!(phi < 0.6847);
    let (phi, regime) = flow_factor(bar(1.0));
    assert_eq!(regime, FlowRegime::Choked);
    abs("Φ krytyczne", phi, 0.6847, 1e-12);
}

#[test]
fn przeplyw_podkrytyczny_w_projekcie() -> Result<(), PvmError> {
    let mut input = DesignInput::preset(Preset::Standard);
    input.supply.p_komp = bar(0.8);
    let r = design(&input)?;
    assert!(matches!(r.supply.flow.regime, FlowRegime::Subcritical { .. }));
    assert!(r.has_with(DiagCode::SubcriticalInlet, Severity::Info));
    assert!(r.performance.is_some());
    Ok(())
}

#[test]
fn brak_lozyska_w_gabarycie() {
    let mut d = Diagnostics::default();
    let sel = select_motor_bearings(mm(4.0), mm(12.0), 10_000.0, 5000.0, 100.0, &mut d);
    assert!(sel.is_none());
    assert!(d.has(DiagCode::BearingNotFound));
}

#[test]
fn nieprawidlowe_wejscie_to_blad() {
    let mut input = DesignInput::preset(Preset::Standard);
    input.motor.z = 5;
    assert!(matches!(design(&input), Err(PvmError::InvalidInput { field: "z", .. })));

    let mut input = DesignInput::preset(Preset::Standard);
    input.motor.rotor = Dim::Ratio(1.0); // e ≤ 0
    assert!(matches!(design(&input), Err(PvmError::InfeasibleGeometry(_))));

    let mut input = DesignInput::preset(Preset::Standard);
    input.motor.d_ext = f64::NAN;
    assert!(design(&input).is_err());
}

#[test]
fn sciezka_c_krzywa_wrazliwosci() -> Result<(), PvmError> {
    let r = design(&DesignInput::preset(Preset::Micro))?;
    let sweep = r.pressure_sweep(bar(1.0), bar(8.0), 15)?;
    assert_eq!(sweep.len(), 15);
    assert!(!sweep[0].runs, "1 bar < p_th = 1.85 bar");
    abs("M przy 1 bar", sweep[0].m_stall, 0.0, 0.0);
    assert!(sweep.windows(2).all(|w| w[1].m_stall >= w[0].m_stall));
    // w punkcie nominalnym współczynniki = 1
    let nominal = pvm_core::physics::scaling::scale_point(
        &r.performance.ok_or(PvmError::invalid("performance", "brak"))?,
        r.supply.p_rob,
        r.input.motor.coeffs.p_th,
        r.supply.p_rob,
    );
    abs("k_M(p_nom)", nominal.k_m, 1.0, 1e-12);
    abs("k_n(p_nom)", nominal.k_n, 1.0, 1e-12);
    // 71 % spadku momentu z 5.8 na 3.0 bar (zwiad.pdf Kierunek C pkt 28)
    let (km, _) = pvm_core::physics::scaling::scale_factors(bar(3.0), bar(5.8), bar(1.85));
    abs("spadek momentu", 1.0 - km, 0.71, 0.005);
    Ok(())
}

#[test]
fn sciezka_a_spojnosc_z_b() -> Result<(), PvmError> {
    let r = design(&DesignInput::preset(Preset::Standard))?;
    let g = r.gearbox.as_ref().and_then(|t| t.stages.first()).ok_or(PvmError::invalid("gearbox", "brak"))?;
    let load = LoadInput::new(g.m_out_rob.unwrap_or(0.0), g.n_out_rpm);
    let a = requirements_from_load(&r, &load)?;
    assert_eq!(a.drive, DriveKind::SingleStage);
    abs("i", a.i, 4.0, 1e-9);
    rel("p_req ≈ p_rob", a.p_req.unwrap_or(0.0), r.supply.p_rob, CHAIN);
    rel("Q_air(A) ≈ Q_air(B)", a.q_air.unwrap_or(0.0), r.supply.q_air, CHAIN);
    assert!(!a.has(DiagCode::PressureReqAboveSupply));
    Ok(())
}

#[test]
fn sciezka_a_przeciazenie_obrotami_i_naped_bezposredni() -> Result<(), PvmError> {
    let r = design(&DesignInput::preset(Preset::Micro))?;
    let n0 = r.supply.flow.n0_rpm;
    let a = requirements_from_load(&r, &LoadInput::new(0.005, 0.9 * n0))?;
    assert_eq!(a.drive, DriveKind::Direct);
    assert!(a.has(DiagCode::DirectDrive));
    assert!(a.has(DiagCode::OverspeedNsil));
    Ok(())
}

#[test]
fn sciezka_a_niedobor_cisnienia() -> Result<(), PvmError> {
    let r = design(&DesignInput::preset(Preset::Standard))?;
    let n_out = r.supply.flow.n_opt_rpm / 4.0;
    let a = requirements_from_load(&r, &LoadInput::new(10.0, n_out))?;
    assert!(a.has(DiagCode::PressureReqAboveSupply));
    assert!(a.has(DiagCode::PressureReqAbove8Bar));
    Ok(())
}

#[test]
fn sciezka_a_dwa_stopnie() -> Result<(), PvmError> {
    let r = design(&DesignInput::preset(Preset::Standard))?;
    let n_out = r.supply.flow.n_opt_rpm / 10.0;
    let a = requirements_from_load(&r, &LoadInput::new(1.0, n_out))?;
    assert_eq!(a.drive, DriveKind::TwoStage);
    abs("η_g", a.eta_g, 0.78, 1e-12);
    Ok(())
}

#[test]
fn projekt_parametryczny_dla_calego_zakresu() -> Result<(), PvmError> {
    for d in (15..=80).step_by(5) {
        let input = DesignInput::parametric(mm(f64::from(d)), bar(6.0), Lubrication::Dry);
        let r = design(&input)?;
        assert!(r.geometry.v_g > 0.0, "D_ext = {d} mm");
    }
    Ok(())
}

#[test]
fn serializacja_json() -> Result<(), Box<dyn std::error::Error>> {
    let input = DesignInput::preset(Preset::Heavy);
    let json = serde_json::to_string_pretty(&input)?;
    let back: DesignInput = serde_json::from_str(&json)?;
    assert_eq!(input, back);
    let report = design(&input)?;
    let report_json = serde_json::to_string(&report)?;
    assert!(report_json.contains("6000-ZZ"));
    Ok(())
}

//! Regresja: zwiad.pdf rozdz. 4, Wariant 1 — MICRO Ø22, napęd bezpośredni.

mod common;
use common::*;

use pvm_core::parts::bearing::l10h;
use pvm_core::parts::catalog::BearingKind;
use pvm_core::parts::sealing::{SealMaterial, ShaftSealKind};
use pvm_core::parts::shaft::ShaftConnection;
use pvm_core::physics::flow::SpeedLimit;
use pvm_core::physics::scaling::scale_point;
use pvm_core::{DesignInput, DesignReport, DiagCode, Preset, PvmError, Severity, design};

fn report() -> Result<DesignReport, PvmError> {
    design(&DesignInput::preset(Preset::Micro))
}

#[test]
fn krok1_geometria_i_kolizja() -> Result<(), PvmError> {
    let r = report()?;
    let g = &r.geometry;
    abs("t_Barlow", g.t_barlow, mm(0.41), mm(0.005));
    abs("t_wall", g.t_wall, mm(2.5), 1e-12);
    abs("D_s", g.d_s, mm(17.0), 1e-12);
    abs("R_r", g.r_r(), mm(7.0), 1e-12);
    rel("κ_r", g.kappa_r, 0.824, DIRECT);
    abs("e", g.e, mm(1.40), 1e-9);
    abs("h_max", g.h_max, mm(2.90), 1e-9);
    abs("g_row", g.g_row, mm(5.1), 1e-9);
    abs("r_dno", g.r_dno, mm(3.30), mm(0.005));
    abs("ścianka piasty", r.rotor_hub.hub_wall, mm(1.30), mm(0.005));
    assert!(!r.rotor_hub.collision);
    rel("λ_L", g.lambda_l, 0.882, DIRECT);
    rel("V_g", g.v_g, 1900.7e-9, 1e-4);
    Ok(())
}

#[test]
fn krok2_przeplyw_i_waz() -> Result<(), PvmError> {
    let r = report()?;
    let f = &r.supply.flow;
    rel("n_0,tip", f.n0_tip_rpm, 17_975.0, DIRECT);
    rel("Q_rob,max", f.q_rob_max, 4.056e-4, DIRECT);
    rel("n_0,flow", f.n0_flow_rpm, 10_390.0, DIRECT);
    rel("n_0", f.n0_rpm, 10_390.0, DIRECT);
    rel("n_opt", f.n_opt_rpm, 5195.0, DIRECT);
    assert_eq!(f.limit, SpeedLimit::InletFlow);

    let s = &r.supply;
    assert!(s.converged);
    abs("p_rob", s.p_rob, bar(5.77), bar(0.005));
    rel("Π", s.pi_rob, 6.695, DIRECT);
    rel("Q_air", s.q_air, lpm(81.6), CHAIN);
    let h = &s.hose;
    rel("Π_komp", h.pi_komp, 6.922, DIRECT);
    rel("ρ_air", h.rho, 8.333, DIRECT);
    rel("ν", h.nu, 2.182e-6, DIRECT);
    rel("Q_rzecz", h.q_rzecz, 1.965e-4, CHAIN);
    rel("v_wąż", h.velocity, 15.64, CHAIN);
    rel("Re", h.re, 28_670.0, CHAIN);
    rel("λ_f", h.lambda_f, 0.0243, DIRECT);
    rel("Δp_wąż", h.delta_p, 22_650.0, CHAIN);
    assert!(!r.has(DiagCode::HoseVelocityHigh));
    Ok(())
}

#[test]
fn krok3_osiagi() -> Result<(), PvmError> {
    let r = report()?;
    let p = r.performance.ok_or(PvmError::invalid("performance", "brak"))?;
    rel("M_stall", p.m_stall, mnm(61.7), DIRECT);
    rel("M_start", p.m_start, mnm(44.4), DIRECT);
    rel("M_rob", p.m_rob, mnm(30.8), DIRECT);
    rel("P_max", p.p_max, 16.8, DIRECT);
    // P(n_opt) = P_max (maksimum paraboli w 0.5·n_0)
    rel("P(n_opt)", p.power_at(p.n_opt_rpm), p.p_max, 1e-9);

    // Korekta dla p = 3.0 bar względem p_nom = p_rob (spec. D13)
    let sp = scale_point(&p, r.supply.p_rob, r.input.motor.coeffs.p_th, bar(3.0));
    abs("k_M(3 bar)", sp.k_m, 0.293, 0.001);
    abs("M_rob(3 bar)", sp.m_rob, mnm(9.0), mnm(0.05));
    Ok(())
}

#[test]
fn krok4_wal_lozyska_uszczelnienia() -> Result<(), PvmError> {
    let r = report()?;
    let s = &r.shaft;
    rel("F_r", s.f_r, 121.0, CHAIN);
    rel("M_gn", s.m_gn, 0.182, CHAIN);
    rel("M_red", s.m_red, 0.190, CHAIN);
    abs("d_min", s.d_min, mm(3.27), mm(0.01));
    abs("d_shaft", s.d, mm(4.0), 1e-12);
    assert_eq!(s.connection, ShaftConnection::DFlat);
    abs("t_D", s.t_d.unwrap_or(0.0), mm(0.6), 1e-12);

    let b = r
        .bearings_motor
        .as_ref()
        .ok_or(PvmError::invalid("bearings_motor", "brak"))?;
    assert_eq!(b.designation, "684-ZZ");
    assert_eq!(b.qty, 2);
    rel("P_łoż", b.load.unwrap_or(0.0), 60.5, CHAIN);
    rel("L10h 684-ZZ", b.l10h.unwrap_or(0.0), 3800.0, CHAIN);
    // Kontrola negatywna z PDF: 683-ZZ na wale 3 mm → ok. 430 h.
    let life_683 = l10h(310.0, b.load.unwrap_or(0.0), r.supply.flow.n_opt_rpm, BearingKind::Ball);
    rel("L10h 683-ZZ", life_683, 430.0, CHAIN);
    assert!(r.bearings_output.is_none());

    let o = &r.cover_orings;
    abs("h_row", o.groove.depth, mm(0.78), 1e-12);
    abs("d_row", o.d_row, mm(15.44), 1e-9);
    abs("O-ring ID", o.id, mm(15.0), 1e-12);
    abs("O-ring CS", o.cs, mm(1.0), 1e-12);
    assert_eq!(o.qty, 2);
    assert_eq!(o.material, SealMaterial::Nbr70);

    let seal = r.shaft_seal.ok_or(PvmError::invalid("shaft_seal", "brak"))?;
    abs("v_shaft", seal.v_shaft_opt, 1.09, 0.005);
    match seal.kind {
        ShaftSealKind::ORing { id, cs } => {
            abs("O-ring wału ID", id, mm(4.0), 1e-12);
            abs("O-ring wału CS", cs, mm(1.0), 1e-12);
        }
        other => panic!("oczekiwano O-ringu wału, jest {other:?}"),
    }
    assert_eq!(seal.material, SealMaterial::Fkm75Ptfe);
    let groove = seal.groove.ok_or(PvmError::invalid("groove", "brak"))?;
    abs("rowek h", groove.depth, mm(0.90), 1e-12);
    abs("rowek b", groove.width, mm(1.20), 1e-12);
    // spec. D27: przy n_0 v > 1.5 m/s → ostrzeżenie, ale nadal O-ring
    assert!(r.has_with(DiagCode::ShaftSealSpeed, Severity::Warning));
    Ok(())
}

#[test]
fn brak_bledow_krytycznych() -> Result<(), PvmError> {
    let r = report()?;
    assert!(!r.has_critical(), "{:#?}", r.diagnostics);
    Ok(())
}

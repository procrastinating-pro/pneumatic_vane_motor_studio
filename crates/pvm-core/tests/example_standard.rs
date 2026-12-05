//! Regresja: zwiad.pdf rozdz. 4, Wariant 2 — STANDARD Ø40 + przekładnia planetarna i = 4.

mod common;
use common::*;

use pvm_core::parts::sealing::{SealMaterial, ShaftSealKind};
use pvm_core::parts::shaft::ShaftConnection;
use pvm_core::{DesignInput, DesignReport, DiagCode, Preset, PvmError, Severity, design};

fn report() -> Result<DesignReport, PvmError> {
    design(&DesignInput::preset(Preset::Standard))
}

#[test]
fn krok1_geometria_i_kolizja() -> Result<(), PvmError> {
    let r = report()?;
    let g = &r.geometry;
    abs("t_wall", g.t_wall, mm(5.0), 1e-12);
    abs("D_s", g.d_s, mm(30.0), 1e-12);
    abs("R_r", g.r_r(), mm(12.6), 1e-9);
    abs("e", g.e, mm(2.25), 1e-9);
    abs("h_max", g.h_max, mm(4.65), 1e-9);
    abs("g_row", g.g_row, mm(8.2), 1e-9);
    abs("r_dno", g.r_dno, mm(4.68), mm(0.005));
    abs("ścianka piasty", r.rotor_hub.hub_wall, mm(1.68), mm(0.005));
    assert!(!r.rotor_hub.collision);
    rel("V_g", g.v_g, 8138.4e-9, 1e-4);
    Ok(())
}

#[test]
fn krok2_przeplyw_i_waz() -> Result<(), PvmError> {
    let r = report()?;
    let f = &r.supply.flow;
    rel("n_0,tip", f.n0_tip_rpm, 11_141.0, DIRECT);
    rel("A_in", r.geometry.a_in, 9.621e-6, DIRECT);
    rel("Q_rob,max", f.q_rob_max, 1.242e-3, DIRECT);
    rel("n_0", f.n0_rpm, 9130.0, DIRECT);
    rel("n_opt", f.n_opt_rpm, 4565.0, DIRECT);

    let s = &r.supply;
    abs("p_rob", s.p_rob, bar(5.89), bar(0.005));
    rel("Π", s.pi_rob, 6.813, DIRECT);
    rel("Q_air", s.q_air, lpm(253.9), CHAIN);
    let h = &s.hose;
    rel("Q_rzecz", h.q_rzecz, 6.114e-4, CHAIN);
    rel("v_wąż", h.velocity, 12.16, CHAIN);
    rel("Re", h.re, 44_580.0, CHAIN);
    rel("λ_f", h.lambda_f, 0.0218, DIRECT);
    rel("Δp_wąż", h.delta_p, 10_860.0, CHAIN);
    Ok(())
}

#[test]
fn waz_8_6_przekracza_20_m_s() -> Result<(), PvmError> {
    let mut input = DesignInput::preset(Preset::Standard);
    input.supply.hose.d = mm(6.0);
    let r = design(&input)?;
    // PDF liczy prędkość dla Q_air z węża 10/8: 21.6 m/s; po zbieżności dla 8/6 nieco mniej.
    assert!(r.supply.hose.velocity > 20.0);
    assert!(r.has_with(DiagCode::HoseVelocityHigh, Severity::Warning));
    let msg = r
        .diagnostics
        .iter()
        .find(|d| d.code == DiagCode::HoseVelocityHigh)
        .map(|d| d.message.clone())
        .unwrap_or_default();
    assert!(msg.contains("d = 8 mm"), "{msg}");
    Ok(())
}

#[test]
fn krok3_osiagi_i_przekladnia() -> Result<(), PvmError> {
    let r = report()?;
    let p = r.performance.ok_or(PvmError::invalid("performance", "brak"))?;
    rel("M_stall", p.m_stall, 0.498, DIRECT);
    rel("M_start", p.m_start, 0.388, DIRECT);
    rel("M_rob", p.m_rob, 0.249, DIRECT);
    rel("P_max", p.p_max, 119.0, DIRECT);

    let g = r.gearbox.as_ref().and_then(|t| t.stages.first()).ok_or(PvmError::invalid("gearbox", "brak"))?;
    abs("i", g.ratio, 4.0, 1e-12);
    assert!(g.coaxial_ok && g.assembly_ok && g.neighbour_ok);
    abs("d_fr", g.d_fr, mm(33.25), 1e-9);
    abs("t_rim", g.t_rim, mm(3.38), mm(0.006));
    abs("2.2·m", g.t_rim_min, mm(1.54), 1e-9);
    abs("d_fs", g.d_fs, mm(8.75), 1e-9);
    abs("ścianka piasty słonecznego", g.sun_hub_wall, mm(1.38), mm(0.006));
    // spec. D15: 1.38 mm < 1.8 mm (FDM) → ostrzeżenie, nie błąd
    assert!(r.has_with(DiagCode::SunHubThin, Severity::Warning));
    abs("d_s (słoneczne)", g.d_sun, mm(10.5), 1e-9);
    abs("Y", g.lewis_y.unwrap_or(0.0), 0.289, 1e-12);
    rel("F_t,stall", g.f_t_stall.unwrap_or(0.0), 36.4, DIRECT);
    rel("σ_F,stall", g.sigma_stall.unwrap_or(0.0), mpa(26.1), DIRECT);
    rel("σ_F,rob", g.sigma_rob.unwrap_or(0.0), mpa(13.0), DIRECT);
    assert!(!r.has(DiagCode::ToothShear));

    rel("n_out", g.n_out_rpm, 1141.0, DIRECT);
    rel("M_out,rob", g.m_out_rob.unwrap_or(0.0), 0.876, DIRECT);
    rel("M_out,stall", g.m_out_stall.unwrap_or(0.0), 1.753, DIRECT);
    rel("P_out", g.p_out.unwrap_or(0.0), 104.7, DIRECT);
    Ok(())
}

#[test]
fn krok4_czesci_znormalizowane() -> Result<(), PvmError> {
    let r = report()?;
    let s = &r.shaft;
    rel("F_r", s.f_r, 326.5, DIRECT);
    rel("M_red", s.m_red, 0.852, DIRECT);
    abs("d_min", s.d_min, mm(4.63), mm(0.01));
    abs("d_shaft (spec. D18)", s.d, mm(6.0), 1e-12);
    assert_eq!(s.connection, ShaftConnection::DFlat);
    abs("l_D (spec. D21)", s.l_d.unwrap_or(0.0), mm(20.0), 1e-12);
    rel("p_doc", s.p_doc.unwrap_or(0.0), mpa(16.3), DIRECT);
    assert!(!r.has(DiagCode::DShaftPressure));

    let out = r.output_shaft.as_ref().ok_or(PvmError::invalid("output_shaft", "brak"))?;
    abs("wał wyjściowy (spec. D19)", out.d, mm(8.0), 1e-12);

    let b = r.bearings_motor.as_ref().ok_or(PvmError::invalid("bearings", "brak"))?;
    assert_eq!(b.designation, "626-ZZ");
    rel("L10h", b.l10h.unwrap_or(0.0), 10_740.0, CHAIN);
    let bo = r.bearings_output.as_ref().ok_or(PvmError::invalid("bearings_out", "brak"))?;
    assert_eq!(bo.designation, "608-2RS");
    let bp = r.bearings_planet.first().and_then(Option::as_ref).ok_or(PvmError::invalid("bearings_planet", "brak"))?;
    assert_eq!(bp.designation, "HK0408");
    assert_eq!(bp.qty, 3);

    let o = &r.cover_orings;
    abs("h_row", o.groove.depth, mm(1.17), 1e-9);
    abs("d_row", o.d_row, mm(27.66), 1e-9);
    abs("O-ring ID", o.id, mm(27.0), 1e-12);
    abs("O-ring CS", o.cs, mm(1.5), 1e-12);

    let seal = r.shaft_seal.ok_or(PvmError::invalid("shaft_seal", "brak"))?;
    abs("v_shaft (n_opt)", seal.v_shaft_opt, 1.43, 0.005);
    abs("v_shaft (n_0)", seal.v_shaft_n0, 2.87, 0.005);
    match seal.kind {
        ShaftSealKind::LipSeal { d, outer_d, width } => {
            abs("simmering d", d, mm(6.0), 1e-12);
            abs("simmering D", outer_d, mm(12.0), 1e-12);
            abs("simmering B", width, mm(4.0), 1e-12);
        }
        other => panic!("oczekiwano simmeringu, jest {other:?}"),
    }
    assert_eq!(seal.material, SealMaterial::Fkm75);
    Ok(())
}

#[test]
fn brak_bledow_krytycznych() -> Result<(), PvmError> {
    let r = report()?;
    assert!(!r.has_critical(), "{:#?}", r.diagnostics);
    Ok(())
}

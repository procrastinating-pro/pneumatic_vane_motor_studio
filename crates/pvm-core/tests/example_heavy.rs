//! Regresja: zwiad.pdf rozdz. 4, Wariant 3 — HEAVY Ø70 + przekładnia i = 4 + weryfikacja zębów.

mod common;
use common::*;

use pvm_core::input::PlanetarySpec;
use pvm_core::materials::GearMaterial;
use pvm_core::parts::bearing::l10h;
use pvm_core::parts::catalog::BearingKind;
use pvm_core::parts::sealing::ShaftSealKind;
use pvm_core::parts::shaft::ShaftConnection;
use pvm_core::physics::hose::FrictionModel;
use pvm_core::{DesignInput, DesignReport, DiagCode, Preset, PvmError, Severity, design};

fn report() -> Result<DesignReport, PvmError> {
    design(&DesignInput::preset(Preset::Heavy))
}

#[test]
fn krok1_geometria_i_kolizja() -> Result<(), PvmError> {
    let r = report()?;
    let g = &r.geometry;
    abs("t_wall", g.t_wall, mm(7.0), 1e-12);
    abs("D_s", g.d_s, mm(56.0), 1e-12);
    abs("R_r", g.r_r(), mm(23.8), 1e-9);
    abs("e", g.e, mm(4.00), 1e-9);
    abs("h_max", g.h_max, mm(8.20), 1e-9);
    abs("g_row", g.g_row, mm(14.4), 1e-9);
    // spec. D9: wzór 10 z −b_v/2 (PDF w tekście pomija ten człon i podaje 9.40 mm)
    abs("r_dno (wzór 10)", g.r_dno, mm(8.15), 1e-9);
    abs("promień wał + wpust", r.rotor_hub.shaft_radius, mm(6.40), 1e-9);
    abs("ścianka piasty", r.rotor_hub.hub_wall, mm(1.75), 1e-9);
    assert!(!r.rotor_hub.collision);
    assert!(r.has_with(DiagCode::RotorHubThin, Severity::Warning));
    rel("V_g", g.v_g, 44_643e-9, 1e-4);
    Ok(())
}

#[test]
fn krok2_przeplyw_waz_sprezarka() -> Result<(), PvmError> {
    let r = report()?;
    let f = &r.supply.flow;
    rel("n_0,tip", f.n0_tip_rpm, 6139.0, DIRECT);
    rel("A_in", r.geometry.a_in, 3.318e-5, DIRECT);
    rel("Q_rob,max", f.q_rob_max, 4.284e-3, DIRECT);
    rel("n_0", f.n0_rpm, 6048.0, DIRECT);
    rel("n_opt", f.n_opt_rpm, 3025.0, DIRECT);

    let s = &r.supply;
    abs("p_rob", s.p_rob, bar(6.33), bar(0.005));
    rel("Π", s.pi_rob, 7.247, DIRECT);
    rel("Q_air", s.q_air, lpm(931.6), CHAIN);
    let h = &s.hose;
    rel("Π_komp", h.pi_komp, 7.415, DIRECT);
    rel("ρ_air", h.rho, 8.928, DIRECT);
    rel("Q_rzecz", h.q_rzecz, 2.094e-3, CHAIN);
    rel("v_wąż", h.velocity, 18.51, CHAIN);
    rel("Re", h.re, 109_100.0, CHAIN);
    rel("λ_f", h.lambda_f, 0.0174, DIRECT);
    rel("Δp_wąż", h.delta_p, 17_210.0, CHAIN);
    // spec. D12: Re > 10⁵ → Blasius jak w PDF + Info
    assert_eq!(h.friction_model, FrictionModel::BlasiusExtrapolated);
    assert!(r.has_with(DiagCode::ReynoldsOutOfRange, Severity::Info));

    // Sprężarka 350 l/min + zbiornik 200 l / 8 bar → praca impulsowa 30–40 s
    let c = r.compressor.ok_or(PvmError::invalid("compressor", "brak"))?;
    assert!(c.deficit);
    let t = c.run_time.unwrap_or(0.0);
    assert!((30.0..=40.0).contains(&t), "t_pracy = {t:.1} s");
    assert!(r.has_with(DiagCode::CompressorFlowDeficit, Severity::Warning));
    Ok(())
}

#[test]
fn krok3_osiagi_i_przekladnia_przyjeta() -> Result<(), PvmError> {
    let r = report()?;
    let p = r.performance.ok_or(PvmError::invalid("performance", "brak"))?;
    rel("M_stall", p.m_stall, 3.286, DIRECT);
    rel("M_start", p.m_start, 2.629, DIRECT);
    rel("M_rob", p.m_rob, 1.643, DIRECT);
    rel("P_max", p.p_max, 520.5, DIRECT);

    let g = r.gearbox.as_ref().and_then(|t| t.stages.first()).ok_or(PvmError::invalid("gearbox", "brak"))?;
    abs("i", g.ratio, 4.0, 1e-12);
    assert!(g.coaxial_ok && g.assembly_ok && g.neighbour_ok);
    abs("d_fr", g.d_fr, mm(63.13), mm(0.006));
    abs("t_rim", g.t_rim, mm(3.44), mm(0.006));
    abs("2.2·m", g.t_rim_min, mm(2.75), 1e-9);
    abs("d_fs", g.d_fs, mm(16.88), mm(0.006));
    abs("ścianka piasty słonecznego", g.sun_hub_wall, mm(2.04), mm(0.006));
    assert!(!r.has(DiagCode::SunHubThin));
    abs("d_s (słoneczne)", g.d_sun, mm(20.0), 1e-9);
    abs("K_γ", g.k_gamma, 1.25, 1e-12);
    rel("F_t,stall", g.f_t_stall.unwrap_or(0.0), 102.7, DIRECT);
    rel("σ_F,stall", g.sigma_stall.unwrap_or(0.0), mpa(22.4), DIRECT);
    rel("σ_F,rob", g.sigma_rob.unwrap_or(0.0), mpa(11.2), DIRECT);
    assert!(!r.has(DiagCode::ToothShear));

    rel("n_out", g.n_out_rpm, 756.0, DIRECT);
    rel("M_out,rob", g.m_out_rob.unwrap_or(0.0), 5.85, DIRECT);
    rel("M_out,stall", g.m_out_stall.unwrap_or(0.0), 11.70, DIRECT);
    rel("P_out", g.p_out.unwrap_or(0.0), 463.2, DIRECT);
    Ok(())
}

#[test]
fn krok3_przekladnia_odrzucona_scinanie_zebow() -> Result<(), PvmError> {
    let mut input = DesignInput::preset(Preset::Heavy);
    input.gearbox = Some(PlanetarySpec {
        module: mm(1.25),
        z_s: 15,
        z_p: 15,
        z_r: 45,
        n_p: 3,
        b_w: mm(16.0),
        material: GearMaterial::Pa12Cf,
        eta_g: 0.89,
    });
    let r = design(&input)?;
    let g = r.gearbox.as_ref().and_then(|t| t.stages.first()).ok_or(PvmError::invalid("gearbox", "brak"))?;
    rel("F_t,stall", g.f_t_stall.unwrap_or(0.0), 134.4, DIRECT);
    rel("σ_F,stall", g.sigma_stall.unwrap_or(0.0), mpa(33.7), DIRECT);
    assert!(r.has_with(DiagCode::ToothShear, Severity::CriticalError));
    Ok(())
}

#[test]
fn krok4_czesci_znormalizowane() -> Result<(), PvmError> {
    let r = report()?;
    let s = &r.shaft;
    rel("F_r", s.f_r, 1085.0, DIRECT);
    rel("M_red", s.m_red, 4.12, DIRECT);
    abs("d_min", s.d_min, mm(7.83), mm(0.01));
    abs("d_shaft (spec. D18)", s.d, mm(10.0), 1e-12);
    match s.connection {
        ShaftConnection::Key(k) => {
            abs("wpust b", k.b, mm(3.0), 1e-12);
            abs("wpust t₂", k.t2, mm(1.4), 1e-12);
        }
        other => panic!("oczekiwano wpustu 3×3, jest {other:?}"),
    }

    let out = r.output_shaft.as_ref().ok_or(PvmError::invalid("output_shaft", "brak"))?;
    abs("wał wyjściowy (spec. D19)", out.d, mm(12.0), 1e-12);
    match out.connection {
        ShaftConnection::Key(k) => abs("wpust wyjścia b", k.b, mm(4.0), 1e-12),
        other => panic!("oczekiwano wpustu 4×4, jest {other:?}"),
    }

    let b = r.bearings_motor.as_ref().ok_or(PvmError::invalid("bearings", "brak"))?;
    assert_eq!(b.designation, "6000-ZZ");
    rel("P_łoż", b.load.unwrap_or(0.0), 543.0, DIRECT);
    rel("L10h 6000-ZZ", b.l10h.unwrap_or(0.0), 3315.0, CHAIN);
    let life_6900 = l10h(2700.0, b.load.unwrap_or(0.0), r.supply.flow.n_opt_rpm, BearingKind::Ball);
    rel("L10h 6900-ZZ (odrzucone)", life_6900, 680.0, CHAIN);
    let bo = r.bearings_output.as_ref().ok_or(PvmError::invalid("bearings_out", "brak"))?;
    assert_eq!(bo.designation, "6201-2RS");

    let o = &r.cover_orings;
    abs("h_row", o.groove.depth, mm(1.95), 1e-9);
    abs("d_row", o.d_row, mm(52.10), 1e-9);
    abs("O-ring ID", o.id, mm(50.0), 1e-12);
    abs("O-ring CS", o.cs, mm(2.5), 1e-12);

    let seal = r.shaft_seal.ok_or(PvmError::invalid("shaft_seal", "brak"))?;
    abs("v_shaft", seal.v_shaft_opt, 1.58, 0.005);
    match seal.kind {
        ShaftSealKind::LipSeal { d, outer_d, width } => {
            abs("simmering d", d, mm(10.0), 1e-12);
            abs("simmering D", outer_d, mm(18.0), 1e-12);
            abs("simmering B", width, mm(5.0), 1e-12);
        }
        other => panic!("oczekiwano simmeringu, jest {other:?}"),
    }
    Ok(())
}

#[test]
fn brak_bledow_krytycznych() -> Result<(), PvmError> {
    let r = report()?;
    assert!(!r.has_critical(), "{:#?}", r.diagnostics);
    Ok(())
}

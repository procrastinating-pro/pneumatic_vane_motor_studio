//! Zazębienie przekładni planetarnej: zęby trafiają we wręby, brak kolizji.

use std::f64::consts::PI;

use pvm_core::gear_profile::{
    center_distance, external_profile, internal_hole_profile, max_penetration, mesh_phases, point_in_polygon,
    translate,
};
use pvm_core::input::PlanetarySpec;
use pvm_core::{DesignInput, Preset};

fn spec(p: Preset) -> PlanetarySpec {
    DesignInput::preset(p).gearbox.unwrap_or_else(|| panic!("preset bez przekładni"))
}

/// Dopuszczalne wniknięcie wynikające z dyskretyzacji zarysu (zarys bez luzu).
fn tol(s: &PlanetarySpec) -> f64 {
    0.02 * s.module
}

/// Wniknięcia: (słoneczne↔satelity, satelity→wieniec).
fn penetrations(s: &PlanetarySpec, sun_phase: f64) -> (f64, f64) {
    let ph = mesh_phases(s, sun_phase, PI / 2.0);
    let a = center_distance(s);
    let sun = external_profile(s.module, s.z_s, ph.sun);
    let ring_hole = internal_hole_profile(s.module, s.z_r, ph.ring_gap);
    let mut sp: f64 = 0.0;
    let mut rp: f64 = 0.0;
    for (th, phi) in ph.carrier.iter().zip(&ph.planets) {
        let c = [a * th.cos(), a * th.sin()];
        let planet = translate(&external_profile(s.module, s.z_p, *phi - 0.0), [0.0, 0.0]);
        // obrót zarysu o fazę jest już w profilu — tu tylko przesunięcie do osi satelity
        let planet = translate(&planet, c);
        sp = sp.max(max_penetration(&planet, &sun)).max(max_penetration(&sun, &planet));
        // wierzchołki satelity muszą leżeć w otworze wieńca
        let outside = planet.iter().filter(|p| !point_in_polygon(**p, &ring_hole)).count();
        if outside > 0 {
            rp = rp.max(planet
                .iter()
                .filter(|p| !point_in_polygon(**p, &ring_hole))
                .map(|p| pvm_core::gear_profile::distance_to_outline(*p, &ring_hole))
                .fold(0.0, f64::max));
        }
    }
    (sp, rp)
}

#[test]
fn standard_meshes_without_collision() {
    let s = spec(Preset::Standard);
    for sun_phase in [0.0, 0.1, 0.37] {
        let (sp, rp) = penetrations(&s, sun_phase);
        assert!(sp < tol(&s), "słoneczne↔satelita: wniknięcie {:.4} mm", sp * 1e3);
        assert!(rp < tol(&s), "satelita→wieniec: wniknięcie {:.4} mm", rp * 1e3);
    }
}

#[test]
fn heavy_meshes_without_collision() {
    let s = spec(Preset::Heavy);
    let (sp, rp) = penetrations(&s, 0.0);
    assert!(sp < tol(&s), "słoneczne↔satelita: {:.4} mm", sp * 1e3);
    assert!(rp < tol(&s), "satelita→wieniec: {:.4} mm", rp * 1e3);
}

#[test]
fn assembly_condition_gives_consistent_ring_phase() {
    for p in [Preset::Standard, Preset::Heavy] {
        let ph = mesh_phases(&spec(p), 0.0, PI / 2.0);
        assert!(ph.ring_mismatch < 1e-9, "{p:?}: rozrzut fazy wieńca {}", ph.ring_mismatch);
    }
    // (z_s + z_r)/N_p niecałkowite → satelity nie trafiają w wieniec
    let mut bad = spec(Preset::Standard);
    bad.n_p = 4; // (15 + 45)/4 = 15 → OK; zmień zęby
    bad.z_s = 14;
    bad.z_r = 44; // (14 + 44)/4 = 14.5
    bad.z_p = 15;
    let ph = mesh_phases(&bad, 0.0, PI / 2.0);
    assert!(ph.ring_mismatch > 1e-3);
}

#[test]
fn wrong_phase_collides() {
    // Kontrola testu: satelita obrócony o pół podziałki musi kolidować ze słonecznym.
    let s = spec(Preset::Standard);
    let ph = mesh_phases(&s, 0.0, PI / 2.0);
    let a = center_distance(&s);
    let sun = external_profile(s.module, s.z_s, ph.sun);
    let th = ph.carrier[0];
    let bad = translate(
        &external_profile(s.module, s.z_p, ph.planets[0] + PI / f64::from(s.z_p)),
        [a * th.cos(), a * th.sin()],
    );
    assert!(max_penetration(&bad, &sun) > 0.2 * s.module);
}

#[test]
fn profile_radii() {
    let s = spec(Preset::Standard);
    let prof = external_profile(s.module, s.z_s, 0.0);
    let r: Vec<f64> = prof.iter().map(|p| p[0].hypot(p[1])).collect();
    let r_max = r.iter().copied().fold(0.0, f64::max);
    let r_min = r.iter().copied().fold(f64::INFINITY, f64::min);
    assert!((r_max - s.module * (f64::from(s.z_s) + 2.0) / 2.0).abs() < 1e-9);
    assert!((r_min - s.module * (f64::from(s.z_s) - 2.5) / 2.0).abs() < 1e-9, "d_f = m(z − 2.5)");
}

#[test]
fn teeth_are_in_contact() {
    // Bez luzu zarysy muszą się stykać (nie tylko „nie kolidować” — np. za duży rozstaw osi).
    let s = spec(Preset::Standard);
    let ph = mesh_phases(&s, 0.0, PI / 2.0);
    let a = center_distance(&s);
    let sun = external_profile(s.module, s.z_s, ph.sun);
    let th = ph.carrier[0];
    let planet = translate(&external_profile(s.module, s.z_p, ph.planets[0]), [a * th.cos(), a * th.sin()]);
    let gap = planet
        .iter()
        .map(|p| pvm_core::gear_profile::distance_to_outline(*p, &sun))
        .fold(f64::INFINITY, f64::min);
    assert!(gap < 0.03 * s.module, "najmniejsza szczelina {:.4} mm", gap * 1e3);
}

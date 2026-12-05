//! Dobór przekładni do zadanego przełożenia i zapis projektu JSON.
//! Użycie: cargo run --example przekladnia -- <micro|standard|heavy> <i> [projekt.json]

use pvm_core::design::design;
use pvm_core::gear_synth::{SynthInput, synthesize};
use pvm_core::input::{DesignInput, Preset};
use pvm_core::parts::shaft::ShaftConnection;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let preset = match args.first().map(String::as_str) {
        Some("micro") => Preset::Micro,
        Some("heavy") => Preset::Heavy,
        _ => Preset::Standard,
    };
    let target: f64 = args.get(1).and_then(|s| s.parse().ok()).ok_or("podaj przełożenie, np. 20")?;
    let mut input = DesignInput::preset(preset);
    let template = input.gearbox.clone().unwrap_or_else(|| {
        DesignInput::preset(Preset::Standard).gearbox.unwrap_or_else(|| unreachable!("STANDARD ma przekładnię"))
    });
    let r = design(&input).map_err(|e| e.to_string())?;
    let sun_hub_cut = match r.shaft.connection {
        ShaftConnection::Key(k) => k.t2,
        _ => 0.0,
    };
    let si = SynthInput {
        target,
        d_ext: r.geometry.d_ext,
        d_shaft: r.shaft.d,
        sun_hub_cut,
        m_stall: r.performance.map(|p| p.m_stall),
        template: &template,
    };
    let mut stages = synthesize(&si).map_err(|e| e.to_string())?.into_iter();
    input.gearbox = stages.next();
    input.gearbox_next = stages.collect();
    input.name = format!("{} i={target}", input.name);
    let r = design(&input).map_err(|e| e.to_string())?;
    if let Some(t) = &r.gearbox {
        println!("i = {:.3} (cel {target}), η = {:.3}, n_out = {:.0} obr/min", t.ratio, t.eta_g, t.n_out_rpm);
        for (k, (g, s)) in t.stages.iter().zip(input.gear_stages()).enumerate() {
            println!(
                "  stopień {}: m {:.2} mm, {}/{}/{}, N_p {}, b_w {:.1} mm, i {:.3}, σ {:.1}/{:.0} MPa",
                k + 1, s.module * 1e3, s.z_s, s.z_p, s.z_r, s.n_p, s.b_w * 1e3, g.ratio,
                g.sigma_stall.unwrap_or(0.0) * 1e-6, g.sigma_dop * 1e-6
            );
        }
    }
    if let Some(path) = args.get(2) {
        let json = serde_json::to_string_pretty(&input).map_err(|e| e.to_string())?;
        std::fs::write(path, json).map_err(|e| e.to_string())?;
        println!("Zapisano {path}");
    }
    Ok(())
}

//! Zakładka „Przekładnia”: weryfikator planetarny (wzór 17) i ścieżka A.

use egui::{ComboBox, Grid, RichText, ScrollArea, Ui};
use pvm_core::gear_synth::{SynthInput, synthesize};
use pvm_core::input::PlanetarySpec;
use pvm_core::materials::GearMaterial;
use pvm_core::path_a::DriveKind;
use pvm_core::{DesignInput, DesignReport, design};

use super::{State, kv, kv_state, section};
use crate::app::PvmApp;
use crate::fmt;
use crate::theme;
use crate::widgets::gear_schematic;
use crate::widgets::inputs::{Zones, num, zone_num};

const MODULES: [f64; 8] = [0.5, 0.6, 0.7, 0.8, 1.0, 1.25, 1.5, 2.0];

/// Edytor jednego stopnia. Zwraca `true`, gdy zmieniono dane.
fn stage_editor(ui: &mut Ui, k: usize, spec: &mut PlanetarySpec) -> bool {
    let mut changed = false;
    Grid::new(("gear_in", k)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
        ui.label("Moduł m");
        let before = spec.module;
        ComboBox::from_id_salt(("module", k))
            .selected_text(format!("{:.2} mm", spec.module * 1e3))
            .show_ui(ui, |ui| {
                for m in MODULES {
                    ui.selectable_value(&mut spec.module, m * 1e-3, format!("{m:.2} mm"));
                }
            });
        changed |= before != spec.module;
        ui.end_row();

        for (label, z) in [("z_s (słoneczne)", &mut spec.z_s), ("z_p (satelita)", &mut spec.z_p), ("z_r (wieniec)", &mut spec.z_r)] {
            ui.label(label);
            changed |= ui.add(egui::DragValue::new(z).range(6..=200)).changed();
            ui.end_row();
        }
        ui.label("");
        if ui.button("z_r = z_s + 2·z_p").on_hover_text("Warunek współosiowości").clicked() {
            spec.z_r = spec.z_s + 2 * spec.z_p;
            changed = true;
        }
        ui.end_row();

        ui.label("N_p (satelity)");
        ui.horizontal(|ui| {
            for n in [3u8, 4] {
                changed |= ui.radio_value(&mut spec.n_p, n, n.to_string()).changed();
            }
        });
        ui.end_row();
        ui.label("b_w (szerokość)");
        changed |= zone_num(ui, &mut spec.b_w, 1e3, 2.0..=60.0, Zones::NONE, " mm", 1);
        ui.end_row();
        ui.label("Materiał");
        let before = spec.material;
        ComboBox::from_id_salt(("gear_mat", k))
            .selected_text(spec.material.name())
            .show_ui(ui, |ui| {
                for gm in [GearMaterial::Pa12Cf, GearMaterial::ToughResin] {
                    ui.selectable_value(&mut spec.material, gm, gm.name());
                }
            });
        changed |= before != spec.material;
        ui.end_row();
        ui.label("η_g");
        changed |= zone_num(ui, &mut spec.eta_g, 1.0, 0.5..=1.0, Zones::NONE, "", 3);
        ui.end_row();
    });
    changed
}

/// Dobiera stopnie dla `app.gear_target` i wpisuje je do projektu.
/// Ustawienia automatycznego doboru przekładni (cel i minima).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AutoGear {
    pub target: f64,
    pub min_module: f64,
    pub min_bw: f64,
}

/// Dobiera stopnie przekładni do policzonego projektu `r` (wejście `input`).
pub fn synth_for(input: &DesignInput, r: &DesignReport, ag: &AutoGear) -> Result<Vec<PlanetarySpec>, String> {
    let first = input.gearbox.clone().ok_or_else(|| "brak przekładni".to_string())?;
    let template = PlanetarySpec { module: ag.min_module, b_w: ag.min_bw, ..first };
    let sun_cut = match r.shaft.connection {
        pvm_core::parts::shaft::ShaftConnection::Key(k) => k.t2,
        _ => 0.0,
    };
    let si = SynthInput {
        target: ag.target,
        d_ext: r.geometry.d_ext,
        d_shaft: r.shaft.d,
        sun_hub_cut: sun_cut,
        m_stall: r.performance.map(|p| p.m_stall),
        template: &template,
    };
    synthesize(&si).map_err(|e| e.to_string())
}

/// Przelicza silnik i dobiera do niego przekładnię (gdy jest włączona). `true` = dobrano.
pub fn apply_auto(input: &mut DesignInput, ag: &AutoGear) -> bool {
    if input.gearbox.is_none() {
        return false;
    }
    let Ok(r) = design(input) else { return false };
    match synth_for(input, &r, ag) {
        Ok(stages) => {
            let mut it = stages.into_iter();
            input.gearbox = it.next();
            input.gearbox_next = it.collect();
            true
        }
        Err(_) => false,
    }
}

pub fn run_synthesis(app: &mut PvmApp) -> bool {
    let Some(r) = app.shown_report().cloned() else { return false };
    match synth_for(&app.input, &r, &app.auto_gear()) {
        Ok(stages) => {
            let mut it = stages.into_iter();
            app.input.gearbox = it.next();
            app.input.gearbox_next = it.collect();
            app.gear_synth_error = None;
            app.gear_stage_view = 0;
            true
        }
        Err(e) => {
            app.gear_synth_error = Some(e);
            false
        }
    }
}

/// Zwraca `true`, gdy zmieniono dane projektu.
pub fn show(ui: &mut Ui, app: &mut PvmApp) -> bool {
    let mut changed = false;
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        ui.columns(2, |cols| {
            // ------------------------------------------------ wejście przekładni
            let ui = &mut cols[0];
            section(ui, "Przekładnia planetarna (1…4 stopnie)");
            let mut enabled = app.input.gearbox.is_some();
            if ui.checkbox(&mut enabled, "Silnik z przekładnią (wieńce nieruchome, wyjście z jarzma ostatniego stopnia)").changed() {
                if enabled {
                    app.input.gearbox = Some(app.gearbox_backup.clone());
                    app.input.gearbox_next = app.gearbox_next_backup.clone();
                } else if let Some(g) = app.input.gearbox.take() {
                    app.gearbox_backup = g;
                    app.gearbox_next_backup = std::mem::take(&mut app.input.gearbox_next);
                }
                changed = true;
            }
            if app.input.gearbox.is_none() {
                return;
            }

            // --- zadane przełożenie → dobór stopni
            let n_motor = app.shown_report().and_then(|r| r.performance.map(|p| p.n_opt_rpm));
            theme::plate().show(ui, |ui| {
                ui.label(RichText::new("CEL NA WYJŚCIU").small().strong().color(theme::AMBER));
                let mut synth = false;
                Grid::new("gear_target").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                    ui.label("Przełożenie i");
                    synth |= ui
                        .add(egui::DragValue::new(&mut app.gear_target).range(1.5..=2000.0).speed(0.05).max_decimals(2))
                        .changed();
                    ui.end_row();
                    if let Some(n) = n_motor {
                        ui.label("albo n_out");
                        let mut n_out = n / app.gear_target;
                        if ui
                            .add(egui::DragValue::new(&mut n_out).range(1.0..=n / 1.5).speed(5.0).max_decimals(0).suffix(" obr/min"))
                            .changed()
                        {
                            app.gear_target = (n / n_out.max(1.0)).clamp(1.5, 2000.0);
                            synth = true;
                        }
                        ui.end_row();
                    }
                    ui.label("Moduł min.");
                    ComboBox::from_id_salt("min_module")
                        .selected_text(format!("{:.2} mm", app.gear_min_module * 1e3))
                        .show_ui(ui, |ui| {
                            for m in MODULES {
                                synth |= ui.selectable_value(&mut app.gear_min_module, m * 1e-3, format!("{m:.2} mm")).changed();
                            }
                        });
                    ui.end_row();
                    ui.label("b_w min.");
                    synth |= zone_num(ui, &mut app.gear_min_bw, 1e3, 2.0..=60.0, Zones::NONE, " mm", 1);
                    ui.end_row();
                });
                ui.horizontal(|ui| {
                    ui.checkbox(&mut app.gear_auto, "Dobieraj automatycznie");
                    if ui.button(RichText::new("Dobierz stopnie").strong().color(theme::AMBER)).clicked() {
                        synth = true;
                        app.gear_auto_once = true;
                    }
                });
                if synth && (app.gear_auto || std::mem::take(&mut app.gear_auto_once)) {
                    changed |= run_synthesis(app);
                }
                ui.label(
                    RichText::new(
                        "Jeden stopień: i = 3–6 (zwiad.pdf); powyżej program dodaje kolejne. \
                         Koła: z_s 12–20, N_p 3/4, b_w poszerzane do wymogu Lewisa (≤ 0.6·D_ext).",
                    )
                    .small()
                    .color(theme::TEXT_DIM),
                );
                if let Some(e) = &app.gear_synth_error {
                    ui.colored_label(theme::ERR, e);
                }
            });

            // --- stopnie
            let n_stages = 1 + app.input.gearbox_next.len();
            let mut remove = None;
            for k in 0..n_stages {
                let ratio = app.input.gear_stages().get(k).map_or(0.0, |s| 1.0 + f64::from(s.z_r) / f64::from(s.z_s));
                egui::CollapsingHeader::new(RichText::new(format!("Stopień {} — i = {ratio:.3}", k + 1)).strong())
                    .id_salt(("stage", k))
                    .default_open(n_stages == 1)
                    .show(ui, |ui| {
                        let spec = if k == 0 { app.input.gearbox.as_mut() } else { app.input.gearbox_next.get_mut(k - 1) };
                        if let Some(spec) = spec {
                            changed |= stage_editor(ui, k, spec);
                        }
                        if k > 0 && ui.button("Usuń stopień").clicked() {
                            remove = Some(k - 1);
                        }
                    });
            }
            if let Some(i) = remove {
                app.input.gearbox_next.remove(i);
                app.gear_stage_view = 0;
                changed = true;
            }
            if n_stages < pvm_core::gear_synth::MAX_STAGES && ui.button("+ Dodaj stopień").clicked() {
                if let Some(last) = app.input.gear_stages().last().map(|s| (*s).clone()) {
                    app.input.gearbox_next.push(last);
                    changed = true;
                }
            }

            // ------------------------------------------------ wyniki przekładni
            let Some(r) = app.shown_report().cloned() else {
                return;
            };
            if let Some(train) = &r.gearbox {
                let specs = r.input.gear_stages();
                section(ui, "Weryfikacja stopni (wzór 17)");
                let ok = |b: bool| if b { State::Ok } else { State::Bad };
                let okc = |b: bool| Some(ok(b));
                Grid::new("gear_res").num_columns(1 + train.stages.len()).striped(true).show(ui, |ui| {
                    ui.label("");
                    for k in 0..train.stages.len() {
                        ui.strong(format!("Stopień {}", k + 1));
                    }
                    ui.end_row();
                    // stan = Some(ocena) koloruje komórkę; None = wartość informacyjna
                    let row = |ui: &mut Ui, label: &str, cells: Vec<(String, Option<State>)>| {
                        ui.label(label);
                        for (txt, st) in cells {
                            ui.colored_label(st.map_or(theme::TEXT, State::color), txt);
                        }
                        ui.end_row();
                    };
                    let zip = || train.stages.iter().zip(specs.iter());
                    row(ui, "z_s/z_p/z_r · N_p", zip().map(|(_, s)| (format!("{}/{}/{} · {}", s.z_s, s.z_p, s.z_r, s.n_p), None)).collect());
                    row(ui, "m · b_w", zip().map(|(_, s)| (format!("{:.2} · {:.1} mm", s.module * 1e3, s.b_w * 1e3), None)).collect());
                    row(ui, "i", zip().map(|(g, _)| (format!("{:.3}", g.ratio), None)).collect());
                    row(ui, "Współosiowość", zip().map(|(g, _)| (if g.coaxial_ok { "OK".into() } else { "z_r ≠ z_s+2z_p".into() }, okc(g.coaxial_ok))).collect());
                    row(ui, "Montaż", zip().map(|(g, s)| (format!("{:.2}", f64::from(s.z_s + s.z_r) / f64::from(s.n_p)), okc(g.assembly_ok))).collect());
                    row(ui, "Sąsiedztwo", zip().map(|(g, _)| (if g.neighbour_ok { "OK".into() } else { "kolizja".into() }, okc(g.neighbour_ok))).collect());
                    row(ui, "t_rim (≥ 2.2·m)", zip().map(|(g, _)| (format!("{} ({})", fmt::mm(g.t_rim), fmt::mm(g.t_rim_min)), okc(g.t_rim >= g.t_rim_min))).collect());
                    row(
                        ui,
                        "Piasta słonecznego",
                        zip()
                            .enumerate()
                            .map(|(k, (g, _))| {
                                if k > 0 {
                                    ("jednolite z jarzmem".into(), None)
                                } else {
                                    let st = if g.sun_hub_wall < pvm_core::gearbox::SUN_HUB_CRITICAL {
                                        State::Bad
                                    } else if g.sun_hub_wall < pvm_core::gearbox::SUN_HUB_WARN {
                                        State::Warn
                                    } else {
                                        State::Ok
                                    };
                                    (fmt::mm(g.sun_hub_wall), Some(st))
                                }
                            })
                            .collect(),
                    );
                    row(ui, "F_t,stall", zip().map(|(g, _)| (fmt::opt(g.f_t_stall, fmt::newton), None)).collect());
                    row(
                        ui,
                        "σ_F,stall / σ_dop",
                        zip()
                            .map(|(g, _)| {
                                let good = g.sigma_stall.is_some_and(|x| x <= g.sigma_dop);
                                (format!("{} / {}", fmt::opt(g.sigma_stall, fmt::mpa), fmt::mpa(g.sigma_dop)), okc(good))
                            })
                            .collect(),
                    );
                    row(ui, "n wyjścia stopnia", zip().map(|(g, _)| (fmt::rpm(g.n_out_rpm), None)).collect());
                    row(ui, "M_stall wyjścia", zip().map(|(g, _)| (fmt::opt(g.m_out_stall, fmt::torque), None)).collect());
                });
                section(ui, "Wyjście przekładni");
                Grid::new("gear_total").num_columns(2).striped(true).show(ui, |ui| {
                    let err = (train.ratio / app.gear_target - 1.0) * 100.0;
                    kv(ui, "Przełożenie całkowite", format!("{:.3}  (cel {:.2}, {err:+.1} %)", train.ratio, app.gear_target), "Π i_k");
                    kv(ui, "Sprawność η", format!("{:.3}", train.eta_g), "Π η_k");
                    kv(ui, "n_out", fmt::rpm(train.n_out_rpm), "");
                    kv(ui, "M_out,rob / M_out,stall", format!("{} / {}", fmt::opt(train.m_out_rob, fmt::torque), fmt::opt(train.m_out_stall, fmt::torque)), "");
                    kv(ui, "P_out", fmt::opt(train.p_out, fmt::watt), "");
                    kv_state(ui, "Wszystkie stopnie", if train.all_ok() { "OK" } else { "są problemy — patrz tabela i diagnostyka" }, ok(train.all_ok()), "");
                });
            }

            // ------------------------------------------------ schemat
            let ui = &mut cols[1];
            if let Some(train) = &r.gearbox {
                let specs = r.input.gear_stages();
                section(ui, "Schemat (widok czołowy)");
                if specs.len() > 1 {
                    ui.horizontal(|ui| {
                        for k in 0..specs.len() {
                            ui.radio_value(&mut app.gear_stage_view, k, format!("Stopień {}", k + 1));
                        }
                    });
                }
                let k = app.gear_stage_view.min(specs.len() - 1);
                gear_schematic::controls(ui, &mut app.gear_view);
                let size = ui.available_width().min(520.0);
                // obrót wejścia stopnia k = obrót wału / iloczyn przełożeń poprzednich stopni
                let div: f64 = train.stages.iter().take(k).map(|g| g.ratio).product();
                let d_shaft = if k == 0 { r.shaft.d } else { 0.0 };
                if let (Some(spec), Some(g)) = (specs.get(k), train.stages.get(k)) {
                    gear_schematic::draw(ui, spec, g, r.geometry.d_ext, d_shaft, div, &mut app.gear_view, size);
                }
            } else {
                section(ui, "Napęd bezpośredni");
                ui.label("Włącz przekładnię po lewej, aby zweryfikować koła zębate.");
            }
        });

        // ------------------------------------------------ ścieżka A
        ui.separator();
        section(ui, "Ścieżka A — od obciążenia do wymaganego ciśnienia (wzory 1–6)");
        ui.checkbox(&mut app.path_a_enabled, "Licz ścieżkę A dla bieżącej geometrii");
        if !app.path_a_enabled {
            return;
        }
        Grid::new("path_a_in").num_columns(6).spacing([8.0, 4.0]).show(ui, |ui| {
            ui.label("M_out");
            num(ui, &mut app.load.m_out, 1.0, 0.0001..=100.0, " Nm", 4);
            ui.label("n_out");
            num(ui, &mut app.load.n_out_rpm, 1.0, 1.0..=50_000.0, " obr/min", 0);
            ui.label("M_out,start");
            let mut on = app.load.m_out_start.is_some();
            ui.horizontal(|ui| {
                if ui.checkbox(&mut on, "").changed() {
                    app.load.m_out_start = on.then_some(app.load.m_out);
                }
                if let Some(ms) = &mut app.load.m_out_start {
                    num(ui, ms, 1.0, 0.0001..=200.0, " Nm", 4);
                } else {
                    ui.weak("= M_out");
                }
            });
            ui.end_row();
        });
        if let Some(a) = app.path_a_report() {
            Grid::new("path_a_res").num_columns(2).striped(true).show(ui, |ui| {
                kv(ui, "P_out", fmt::watt(a.p_out), "wzór 1");
                kv(
                    ui,
                    "Przełożenie",
                    format!(
                        "i = {:.2} (idealne {:.2}) — {}, η_g = {:.2}",
                        a.i,
                        a.i_ideal,
                        match a.drive {
                            DriveKind::Direct => "napęd bezpośredni",
                            DriveKind::SingleStage => "1 stopień",
                            DriveKind::TwoStage => "2 stopnie",
                        },
                        a.eta_g
                    ),
                    "wzór 2",
                );
                kv(ui, "n_sil", fmt::rpm(a.n_sil_rpm), "");
                kv(ui, "M_sil,rob / M_sil,start", format!("{} / {}", fmt::torque(a.m_sil_rob), fmt::torque(a.m_sil_start)), "wzór 3");
                kv(ui, "M_stall,req", fmt::opt(a.m_stall_req, fmt::torque), "wzór 4");
                let p_state = match a.p_req {
                    Some(p) if p <= a.p_available => State::Ok,
                    _ => State::Bad,
                };
                kv_state(ui, "p_req / dostępne", format!("{} / {}", fmt::opt(a.p_req, fmt::bar), fmt::bar(a.p_available)), p_state, "wzór 5");
                kv(ui, "Q_air", fmt::opt(a.q_air, fmt::lpm), "wzór 6");
                if let Some(t) = a.run_time {
                    kv(ui, "Praca ze zbiornika", format!("{t:.0} s"), "Kierunek A pkt 17");
                }
            });
            ui.label(RichText::new("Komunikaty ścieżki A są w panelu diagnostyki.").weak());
        }
    });
    changed
}

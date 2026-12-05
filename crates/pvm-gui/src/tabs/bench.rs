//! Zakładka „Stanowisko & eksport”: zapis projektu, raporty, STL i kalkulatory stanowiska.

use egui::{Grid, RichText, ScrollArea, Ui};

use super::{State, kv, kv_state, section};
use crate::app::Action;
use crate::export::ReportKind;
use crate::theme;
use crate::app::PvmApp;
use crate::fmt;
use crate::widgets::inputs::num;

const G: f64 = 9.81;

pub fn show(ui: &mut Ui, app: &mut PvmApp) {
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        export_section(ui, app);
        ui.add_space(8.0);
        bench_section(ui, app);
    });
}

fn bench_section(ui: &mut Ui, app: &mut PvmApp) {
    let report = app.shown_report().cloned();
    let b = &mut app.bench;
    {
        section(ui, "Najprostsze stanowisko testowe Ø40 mm (zwiad.pdf rozdz. 5)");
        for l in [
            "1. Tor zasilania: sprężarka → filtr-reduktor z manometrem (p_komp) → rotametr 25–250 l/min → badany wąż → trójnik z manometrem przy króćcu (p_rob, Δp_wąż = p_komp − p_rob).",
            "2. p_th, M_start, M_stall: sztywne ramię R_ram = 100 mm oparte o wagę; M = m_waga·9.81·R_ram. Powolne podnoszenie ciśnienia bez ramienia do ruszenia rotora → p_th.",
            "3. n₀ i krzywa P(n): tachometr laserowy; hamulec Prony'ego — M = (m₁·g − F₂)·R_k; zmieniając m₁ wyznaczasz prostą M(n) i sprawdzasz P_max przy 0.5·n₀.",
        ] {
            ui.label(l);
        }

        ui.columns(2, |cols| {
            let ui = &mut cols[0];
            section(ui, "Pomiar momentu ramieniem na wadze");
            Grid::new("bench_arm").num_columns(2).show(ui, |ui| {
                ui.label("R_ram");
                num(ui, &mut b.arm_length, 1e3, 10.0..=500.0, " mm", 0);
                ui.end_row();
                ui.label("Wskazanie wagi");
                num(ui, &mut b.scale_mass_g, 1.0, 0.0..=20_000.0, " g", 1);
                ui.end_row();
            });
            let m_meas = b.scale_mass_g * 1e-3 * G * b.arm_length;
            Grid::new("bench_arm_res").num_columns(2).striped(true).show(ui, |ui| {
                kv(ui, "M zmierzony", fmt::torque(m_meas), "M = m·9.81·R_ram");
                if let Some(p) = report.as_ref().and_then(|r| r.performance) {
                    let ratio = m_meas / p.m_stall;
                    kv_state(
                        ui,
                        "M / M_stall (model)",
                        format!("{:.0} %  (model {})", ratio * 100.0, fmt::torque(p.m_stall)),
                        if (0.85..=1.15).contains(&ratio) { State::Ok } else { State::Warn },
                        "±15 % = zgodność",
                    );
                    kv(ui, "M_start (model)", fmt::torque(p.m_start), "k_start·M_stall");
                }
            });

            let ui = &mut cols[1];
            section(ui, "Hamulec Prony'ego");
            Grid::new("bench_prony").num_columns(2).show(ui, |ui| {
                ui.label("R_k (krążek)");
                num(ui, &mut b.brake_radius, 1e3, 5.0..=200.0, " mm", 1);
                ui.end_row();
                ui.label("m₁ (odważniki)");
                num(ui, &mut b.m1_g, 1.0, 0.0..=50_000.0, " g", 0);
                ui.end_row();
                ui.label("F₂ (waga bagażowa)");
                num(ui, &mut b.f2_n, 1.0, 0.0..=500.0, " N", 2);
                ui.end_row();
                ui.label("n zmierzone");
                num(ui, &mut b.measured_rpm, 1.0, 0.0..=60_000.0, " obr/min", 0);
                ui.end_row();
            });
            let m_brake = (b.m1_g * 1e-3 * G - b.f2_n) * b.brake_radius;
            Grid::new("bench_prony_res").num_columns(2).striped(true).show(ui, |ui| {
                kv(ui, "M obciążenia", fmt::torque(m_brake), "M = (m₁·g − F₂)·R_k");
                kv(ui, "P zmierzone", fmt::watt(m_brake * b.measured_rpm * std::f64::consts::PI / 30.0), "");
                if let Some(p) = report.as_ref().and_then(|r| r.performance) {
                    let m_model = p.torque_at(b.measured_rpm);
                    kv(ui, "M(n) z modelu", fmt::torque(m_model), "M_stall·(1 − n/n₀)");
                    if m_model > 0.0 {
                        let ratio = m_brake / m_model;
                        kv_state(
                            ui,
                            "Pomiar / model",
                            format!("{:.0} %", ratio * 100.0),
                            if (0.85..=1.15).contains(&ratio) { State::Ok } else { State::Warn },
                            "",
                        );
                    }
                }
            });
        });
    }
}

/// Sekcja eksportu: projekt, raporty, model 3D.
fn export_section(ui: &mut Ui, app: &mut PvmApp) {
    section(ui, "Projekt i eksport");
    ui.horizontal_wrapped(|ui| {
        if ui.button("Otwórz projekt…").clicked() {
            app.request(Action::Open);
        }
        if ui.button("Zapisz projekt").clicked() {
            app.request(Action::Save);
        }
        if ui.button("Zapisz jako…").clicked() {
            app.request(Action::SaveAs);
        }
        let file = app
            .project_path
            .as_ref()
            .map_or_else(|| "projekt niezapisany".to_string(), |p| p.display().to_string());
        ui.label(RichText::new(file).monospace().small().color(theme::TEXT_DIM));
    });
    ui.horizontal_wrapped(|ui| {
        for k in [ReportKind::Markdown, ReportKind::BomCsv, ReportKind::DfmCsv] {
            if ui.button(format!("{}…", k.label())).clicked() {
                app.request(Action::Export(k));
            }
        }
    });

    section(ui, "Model 3D (OpenSCAD → STL)");
    ui.label(
        RichText::new(
            "Generuje stator, rotor, łopatkę, pokrywy i wał z bieżącej geometrii (cad/build.sh). \
             Założenia konstrukcyjne: cad/README.md.",
        )
        .color(theme::TEXT_DIM),
    );
    ui.horizontal(|ui| {
        let running = app.stl_job.is_some();
        let label = if running { "Generuję…" } else { "Generuj STL" };
        if ui
            .add_enabled(!running && app.report.is_ok(), egui::Button::new(RichText::new(label).strong().color(theme::AMBER)))
            .clicked()
        {
            app.request(Action::ExportStl);
        }
        if running {
            ui.spinner();
            if let Some(j) = &app.stl_job {
                ui.label(RichText::new(format!("{} s — OpenSCAD renderuje 6 części (ok. 1 min)", j.started.elapsed().as_secs())).color(theme::WARN));
            }
        }
        if let Some(dir) = app.last_stl_dir.clone() {
            if ui.button("Otwórz folder STL").clicked() {
                app.request(Action::OpenStlFolder);
            }
            ui.label(RichText::new(dir.join("stl").display().to_string()).monospace().small().color(theme::TEXT_DIM));
        }
    });
    if !app.stl_log.is_empty() {
        egui::CollapsingHeader::new("Log ostatniego eksportu").default_open(true).show(ui, |ui| {
            theme::plate().fill(theme::BG_DEEP).show(ui, |ui| {
                ui.label(RichText::new(&app.stl_log).monospace().small().color(theme::STEEL));
            });
        });
    }
}

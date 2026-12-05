//! Sekcja „Wykonalne warianty”: przeszukanie geometrii (pvm_core::optimize) w tle
//! i lista najlepszych wariantów z przyciskiem „Zastosuj”.

use std::sync::mpsc::{Receiver, channel};

use egui::{ComboBox, Grid, RichText, Ui};
use pvm_core::DesignInput;
use pvm_core::optimize::{Goal, Variant, feasible_variants};

use crate::tabs::gearbox::{AutoGear, apply_auto};
use crate::theme;

/// Ile wariantów pokazać.
const SHOW: usize = 6;

pub struct VariantSearch {
    pub goal: Goal,
    results: Option<(DesignInput, Vec<Variant>)>,
    rx: Option<Receiver<(DesignInput, Vec<Variant>)>>,
    /// `PVM_VARIANTS=1` — szukaj od razu po starcie (zrzuty ekranu).
    autostart: bool,
}

impl Default for VariantSearch {
    fn default() -> Self {
        Self { goal: Goal::Power, results: None, rx: None, autostart: std::env::var("PVM_VARIANTS").is_ok() }
    }
}

impl VariantSearch {
    fn start(&mut self, base: &DesignInput, auto: Option<AutoGear>, ctx: &egui::Context) {
        let (tx, rx) = channel();
        let (base, goal, ctx) = (base.clone(), self.goal, ctx.clone());
        std::thread::spawn(move || {
            let adjust = |i: &mut DesignInput| {
                if let Some(ag) = &auto {
                    apply_auto(i, ag);
                }
            };
            let v = feasible_variants(&base, goal, SHOW, &adjust);
            let _ = tx.send((base, v));
            ctx.request_repaint();
        });
        self.rx = Some(rx);
    }

    /// Sekcja w lewym panelu. Zwraca `true`, gdy zastosowano wariant (wejście zmienione).
    pub fn show(&mut self, ui: &mut Ui, input: &mut DesignInput, auto: Option<AutoGear>) -> bool {
        if let Some(rx) = &self.rx {
            if let Ok(res) = rx.try_recv() {
                self.results = Some(res);
                self.rx = None;
            }
        }
        let mut applied = false;
        if std::mem::take(&mut self.autostart) {
            self.start(input, auto, ui.ctx());
        }
        ui.label(
            RichText::new(
                "Program sprawdza tysiące kombinacji liczby łopatek, rotora, pochylenia rowków, długości, \
                 grubości łopatek i otworu wlotowego. Korpus, materiał, zasilanie i wał zostają Twoje. \
                 Pokazuje tylko warianty bez błędów (z przekładnią, jeśli jest).",
            )
            .small()
            .color(theme::TEXT_DIM),
        );
        ui.horizontal(|ui| {
            ui.label("Cel:");
            ComboBox::from_id_salt("opt_goal").selected_text(self.goal.label()).show_ui(ui, |ui| {
                for g in Goal::ALL {
                    ui.selectable_value(&mut self.goal, g, g.label());
                }
            });
            let busy = self.rx.is_some();
            if ui.add_enabled(!busy, egui::Button::new(if busy { "Szukam…" } else { "Szukaj wariantów" })).clicked() {
                self.start(input, auto, ui.ctx());
            }
            if busy {
                ui.spinner();
            }
        });

        let Some((base, list)) = &self.results else { return false };
        if base != input && !list.iter().any(|v| &v.input == input) {
            ui.label(RichText::new("Projekt zmienił się od wyszukania — wyniki mogą być nieaktualne.").small().color(theme::WARN));
        }
        if list.is_empty() {
            ui.label(RichText::new("Brak wykonalnych wariantów przy tym korpusie i zasilaniu.").color(theme::ERR));
            return false;
        }
        let geared = list.iter().any(|v| v.ratio > 1.0);
        Grid::new("variants").striped(true).num_columns(8).spacing([8.0, 3.0]).show(ui, |ui| {
            for h in ["z", "κ_r", "α_v", "λ_L", "b_v", "Ø wlot", if geared { "moc / moment wyj." } else { "moc / moment" }, "uwagi", ""] {
                ui.label(RichText::new(h).small().color(theme::TEXT_DIM));
            }
            ui.end_row();
            for v in list {
                let m = &v.input.motor;
                let mono = |ui: &mut Ui, t: String| ui.label(RichText::new(t).monospace().small());
                mono(ui, m.z.to_string());
                mono(ui, format!("{:.2}", v.kappa_r));
                mono(ui, format!("{:.0}°", m.alpha_v_deg));
                mono(ui, format!("{:.2}", v.lambda_l));
                mono(ui, format!("{:.1}", m.b_v * 1e3));
                mono(ui, format!("{:.1}", v.d_in * 1e3));
                let m_txt = if v.m_stall >= 1.0 { format!("{:.2} Nm", v.m_stall) } else { format!("{:.0} mNm", v.m_stall * 1e3) };
                ui.label(RichText::new(format!("{:.0} W / {m_txt}", v.p_max)).monospace().small().color(theme::TEXT))
                    .on_hover_text(format!(
                        "Obroty bez obciążenia {:.0} obr/min, zużycie powietrza {:.0} l/min\nPiasta {:.2} mm, między rowkami {:.2} mm{}",
                        v.n0_rpm,
                        v.q_air * 60_000.0,
                        v.hub_wall * 1e3,
                        v.groove_web * 1e3,
                        if v.ratio > 1.0 { format!("\nPrzekładnia i = {:.2}", v.ratio) } else { String::new() }
                    ));
                ui.label(RichText::new(v.warnings.to_string()).small().color(if v.warnings == 0 { theme::OK } else { theme::WARN }));
                if v.current || &v.input == input {
                    ui.label(RichText::new("obecny").small().color(theme::AMBER));
                } else if ui.small_button("Zastosuj").clicked() {
                    *input = v.input.clone();
                    applied = true;
                }
                ui.end_row();
            }
        });
        applied
    }
}

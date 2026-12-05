//! Zakładka „Podgląd 3D”: złożenie z eksportu OpenSCAD.

use egui::{RichText, Ui, vec2};

use super::section;
use crate::app::{Action, PvmApp};
use crate::theme;
use crate::widgets::viewer3d;

/// Po ilu sekundach spokoju model przebudowuje się sam.
const AUTO_DELAY: std::time::Duration = std::time::Duration::from_millis(1500);

pub fn show(ui: &mut Ui, app: &mut PvmApp) {
    app.refresh_model();
    // Auto-przebudowa: model nieaktualny, nic się nie generuje, dane chwilę stoją.
    if app.auto_model && !app.model_current && app.stl_job.is_none() && app.report.is_ok() && app.auto_built_for.as_ref() != Some(&app.input) {
        let waited = app.input_changed_at.elapsed();
        if waited >= AUTO_DELAY {
            app.auto_built_for = Some(app.input.clone());
            app.request(Action::ExportStl);
        } else {
            ui.ctx().request_repaint_after(AUTO_DELAY - waited);
        }
    }
    section(ui, "Podgląd 3D złożenia");
    ui.horizontal_wrapped(|ui| {
        let running = app.stl_job.is_some();
        match (&app.model, app.model_current) {
            (Some(m), true) => {
                theme::led(ui, theme::OK, "MODEL AKTUALNY");
                ui.label(RichText::new(m.dir.display().to_string()).small().color(theme::TEXT_DIM));
            }
            (Some(_), false) if running => {
                theme::led(ui, theme::WARN, "PRZEBUDOWUJĘ — widzisz poprzednią wersję, nowa pojawi się sama");
            }
            (Some(_), false) => {
                theme::led(ui, theme::WARN, "MODEL NIEAKTUALNY — parametry zmieniły się od ostatniego eksportu");
            }
            (None, _) => {
                theme::led(ui, theme::TEXT_DIM, "BRAK MODELU 3D dla tego projektu");
            }
        }
        let label = if running { "Generuję…" } else if app.model.is_some() { "Przebuduj model" } else { "Generuj model 3D" };
        if ui
            .add_enabled(!running && app.report.is_ok(), egui::Button::new(RichText::new(label).strong().color(theme::AMBER)))
            .clicked()
        {
            app.request(Action::ExportStl);
        }
        ui.checkbox(&mut app.auto_model, "przebudowuj automatycznie")
            .on_hover_text("Po zmianie parametrów model 3D generuje się sam (OpenSCAD, ok. 1–2 min)");
        if running {
            ui.spinner();
            if let Some(j) = &app.stl_job {
                ui.label(RichText::new(format!("OpenSCAD: {} s (ok. 1–2 min)", j.started.elapsed().as_secs())).color(theme::WARN));
            }
        }
    });
    // Model da się zbudować mimo błędów krytycznych — ostrzeż, że to nie jest wykonalny projekt.
    if let Ok(r) = &app.report {
        if let Some(d) = r.diagnostics.iter().find(|d| d.severity == pvm_core::Severity::CriticalError) {
            ui.colored_label(
                theme::ERR,
                format!("Projekt ma błąd krytyczny — model pokazuje go, ale tak wydrukowany nie zadziała: {}. Zobacz „Wykonalne warianty”.", d.message),
            );
        }
    }
    if let Some(e) = &app.model_error {
        ui.colored_label(theme::ERR, e);
    }
    let Some(model) = &app.model else {
        ui.add_space(20.0);
        ui.label(
            RichText::new(
                "Model 3D powstaje z bieżących parametrów w OpenSCAD (cad/build.sh). \
                 Kliknij „Generuj model 3D” — wynik pojawi się tu automatycznie.",
            )
            .color(theme::TEXT_DIM),
        );
        return;
    };
    viewer3d::controls(ui, &mut app.viewer);
    let avail = ui.available_size();
    viewer3d::draw(ui, model, &mut app.viewer, vec2(avail.x, avail.y.max(300.0)));
}

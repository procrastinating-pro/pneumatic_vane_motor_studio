//! Zakładka „DFM (H2D vs Saturn 4 Ultra)”.

use egui::{Grid, RichText, ScrollArea, Ui};

use super::{kv, section};
use crate::app::PvmApp;
use crate::fmt;

pub fn show(ui: &mut Ui, app: &mut PvmApp) {
    let Some(r) = app.shown_report().cloned() else {
        ui.label("Brak poprawnego projektu.");
        return;
    };
    let d = &r.dfm.dimensions;
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        section(ui, &format!("Wymiary CAD po korektach — klasa {}", r.size_class.label()));
        Grid::new("dfm_dims").num_columns(2).striped(true).show(ui, |ui| {
            kv(ui, "Otwór tulei statora (mSLA)", fmt::mm(d.stator_bore_cad), "D_s + korekta skurczu");
            kv(ui, "Gniazdo łożyska (FDM)", fmt::opt(d.bearing_seat_cad, fmt::mm), "D łożyska + korekta");
            kv(ui, "Luz osiowy rotora Δ_ax", format!("{} ÷ {}", fmt::mm(d.axial_clearance.0), fmt::mm(d.axial_clearance.1)), "");
            kv(ui, "Szerokość rowka łopatki", fmt::mm(d.vane_slot_width_cad), "b_v + luz");
            kv(ui, "Długość łopatki", fmt::mm(d.vane_length), "L − 0.06 mm");
            kv(ui, "Offset zarysu zęba", fmt::mm(d.gear_flank_offset), "na bok zęba");
            kv(ui, "Czop pokrywy — H2D / Saturn", format!("{} / {}", fmt::mm(d.cover_spigot_h2d), fmt::mm(d.cover_spigot_saturn)), "spec. D29 — wartości tymczasowe");
            kv(ui, "Rowek O-ringu — H2D / Saturn", format!("{} / {}", fmt::mm(d.cover_groove_depth_h2d), fmt::mm(d.cover_groove_depth_saturn)), "H2D: h_row − 0.05 mm");
            kv(ui, "Wystawanie ścieżki TPU", fmt::mm(d.tpu_protrusion), "tylko uszczelnienia statyczne");
        });

        section(ui, "Tabela DFM (zwiad.pdf rozdz. 5)");
        Grid::new("dfm_rows").num_columns(5).striped(true).min_col_width(120.0).show(ui, |ui| {
            for h in ["Element", "Drukarka", "Materiał 1. / 2.", "Orientacja / parametry", "Luzy i pasowania"] {
                ui.strong(h);
            }
            ui.end_row();
            for row in &r.dfm.rows {
                ui.label(RichText::new(&row.element).strong());
                ui.label(&row.printer);
                ui.label(format!("1. {}\n2. {}", row.material_primary, row.material_alternative));
                ui.add(egui::Label::new(&row.orientation).wrap());
                ui.add(egui::Label::new(&row.fits).wrap());
                ui.end_row();
            }
        });

        if ui.button("Eksport tabeli DFM (CSV)…").clicked() {
            app.request(crate::app::Action::Export(crate::export::ReportKind::DfmCsv));
        }
        section(ui, "Lista kontrolna — najczęstsze przyczyny porażek");
        for (i, c) in r.dfm.checklist.iter().enumerate() {
            ui.label(format!("{}. {c}", i + 1));
        }
    });
}

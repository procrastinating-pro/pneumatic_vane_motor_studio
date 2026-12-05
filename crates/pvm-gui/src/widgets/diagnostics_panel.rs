//! Dolny panel diagnostyki.

use egui::{Color32, RichText, ScrollArea, Ui};

use crate::theme;
use pvm_core::{DesignReport, Diagnostic, LoadReport, PvmError, Severity};

pub fn severity_badge(s: Severity) -> RichText {
    match s {
        Severity::CriticalError => RichText::new(" BŁĄD  ").background_color(theme::ERR).color(Color32::BLACK),
        Severity::Warning => RichText::new(" UWAGA ").background_color(theme::WARN).color(Color32::BLACK),
        Severity::Info => RichText::new(" INFO  ").background_color(theme::INFO).color(Color32::BLACK),
    }
    .monospace()
    .strong()
}

fn rows(ui: &mut Ui, list: &[Diagnostic], prefix: &str) {
    let mut sorted: Vec<&Diagnostic> = list.iter().collect();
    sorted.sort_by_key(|d| std::cmp::Reverse(d.severity));
    for d in sorted {
        ui.horizontal_wrapped(|ui| {
            ui.label(severity_badge(d.severity));
            if !prefix.is_empty() {
                ui.label(RichText::new(prefix).weak());
            }
            ui.label(RichText::new(&d.message).color(theme::TEXT));
            ui.label(RichText::new(format!("[{}]", d.source)).small().color(theme::TEXT_DIM));
        });
    }
}

pub fn show(ui: &mut Ui, report: &Result<DesignReport, PvmError>, path_a: Option<&LoadReport>) {
    ui.horizontal(|ui| {
        theme::section(ui, "Diagnostyka");
        ui.label(RichText::new("warunki graniczne z zwiad.pdf i rozstrzygnięcia D1–D31").small().color(theme::TEXT_DIM));
    });
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| match report {
        Err(e) => {
            ui.horizontal(|ui| {
                ui.label(severity_badge(Severity::CriticalError));
                ui.label(format!("Nie można policzyć projektu: {e}"));
            });
        }
        Ok(r) => {
            rows(ui, &r.diagnostics, "");
            if let Some(a) = path_a {
                rows(ui, &a.diagnostics, "Ścieżka A:");
            }
        }
    });
}

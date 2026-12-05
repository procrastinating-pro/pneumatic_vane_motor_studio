pub mod bench;
pub mod dfm;
pub mod gearbox;
pub mod motor;
pub mod parts;
pub mod view3d;

use egui::{RichText, Ui};

pub use crate::theme::{State, section};
use crate::theme;

/// Wiersz „etykieta — wartość” w siatce (z podpowiedzią źródła).
pub fn kv(ui: &mut Ui, label: &str, value: impl Into<String>, hint: &str) {
    let l = ui.label(RichText::new(label).color(theme::STEEL));
    if !hint.is_empty() {
        l.on_hover_text(hint);
    }
    ui.label(RichText::new(value.into()).monospace().color(theme::TEXT));
    ui.end_row();
}

/// Wiersz z wyróżnieniem stanu (zielony OK / pomarańczowy ostrzeżenie / czerwony błąd).
pub fn kv_state(ui: &mut Ui, label: &str, value: impl Into<String>, state: State, hint: &str) {
    let l = ui.label(RichText::new(label).color(theme::STEEL));
    if !hint.is_empty() {
        l.on_hover_text(hint);
    }
    ui.label(RichText::new(value.into()).monospace().color(state.color()));
    ui.end_row();
}

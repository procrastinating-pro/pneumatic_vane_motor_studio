//! Pola liczbowe: przechowujemy SI, edytujemy w jednostkach warsztatowych.

use std::ops::RangeInclusive;

use egui::{Color32, CornerRadius, DragValue, Rect, Sense, Stroke, Ui, pos2, vec2};
use pvm_core::Dim;

use crate::probe::Probe;
use crate::theme::{self, State};

// ------------------------------------------------------------------ suwak ze strefami

/// Strefy suwaka (w jednostkach wyświetlanych): zielona = zalecane w zwiad.pdf,
/// czerwona = błąd obliczeń / warunek graniczny, reszta zakresu = żółta (dopuszczalne,
/// ale poza zaleceniem). Bez stref suwak jest neutralny.
#[derive(Debug, Clone, Copy, Default)]
pub struct Zones {
    pub good: Option<(f64, f64)>,
    pub bad_below: Option<f64>,
    pub bad_above: Option<f64>,
}

impl Zones {
    pub const NONE: Zones = Zones { good: None, bad_below: None, bad_above: None };

    pub fn good(lo: f64, hi: f64) -> Self {
        Self { good: Some((lo, hi)), ..Self::NONE }
    }

    pub fn bad_below(mut self, v: f64) -> Self {
        self.bad_below = Some(v);
        self
    }

    /// Te same strefy w innej jednostce (np. proporcja → mm).
    pub fn scaled(self, k: f64) -> Self {
        Self {
            good: self.good.map(|(a, b)| (a * k, b * k)),
            bad_below: self.bad_below.map(|v| v * k),
            bad_above: self.bad_above.map(|v| v * k),
        }
    }

    fn has_any(&self) -> bool {
        self.good.is_some() || self.bad_below.is_some() || self.bad_above.is_some()
    }

    /// Ocena wartości (`None` = suwak neutralny).
    pub fn state(&self, v: f64) -> Option<State> {
        if self.bad_below.is_some_and(|b| v < b) || self.bad_above.is_some_and(|b| v > b) {
            return Some(State::Bad);
        }
        match self.good {
            Some((a, b)) if v >= a - 1e-12 && v <= b + 1e-12 => Some(State::Ok),
            Some(_) => Some(State::Warn),
            None if self.has_any() => Some(State::Ok),
            None => None,
        }
    }

    fn describe(&self, suffix: &str, decimals: usize) -> String {
        let f = |v: f64| format!("{v:.decimals$}{suffix}");
        let mut lines = Vec::new();
        if let Some((a, b)) = self.good {
            lines.push(format!("Zielone: zalecane {} – {} (zwiad.pdf)", f(a), f(b)));
        }
        if let Some(b) = self.bad_below {
            lines.push(format!("Czerwone: poniżej {} — błąd", f(b)));
        }
        if let Some(b) = self.bad_above {
            lines.push(format!("Czerwone: powyżej {} — błąd", f(b)));
        }
        if self.good.is_some() {
            lines.push("Żółte: da się policzyć, ale poza zaleceniem".into());
        }
        lines.join("\n")
    }
}

/// Najszerszy suwak [pt] — dłuższy nic nie daje, a w siatkach (Grid) chroni przed rozpychaniem.
const MAX_SLIDER_WIDTH: f32 = 420.0;

fn round_to(v: f64, decimals: usize) -> f64 {
    let k = 10f64.powi(decimals as i32);
    (v * k).round() / k
}

fn worst(a: Option<State>, b: Option<State>) -> Option<State> {
    let rank = |s: Option<State>| match s {
        None => 0,
        Some(State::Ok) => 1,
        Some(State::Warn) => 2,
        Some(State::Bad) => 3,
    };
    if rank(b) > rank(a) { b } else { a }
}

/// Suwak ze strefami + pole do dokładnego wpisania. `v` w jednostkach wyświetlanych.
pub fn zone_slider(
    ui: &mut Ui,
    v: &mut f64,
    range: RangeInclusive<f64>,
    zones: Zones,
    suffix: &str,
    decimals: usize,
) -> bool {
    zone_slider_p(ui, v, range, zones, None, suffix, decimals)
}

/// Suwak ze strefami i (opcjonalnie) sondą: pasek pokolorowany wynikiem przeliczenia
/// projektu w każdym punkcie zakresu + linia mocy i podpowiedź „co tu się psuje”.
pub fn zone_slider_p(
    ui: &mut Ui,
    v: &mut f64,
    range: RangeInclusive<f64>,
    zones: Zones,
    probe: Option<&Probe>,
    suffix: &str,
    decimals: usize,
) -> bool {
    let (lo, hi) = (*range.start(), *range.end());
    let mut changed = false;
    // Szerokość z góry ograniczona: element nigdy nie żąda więcej miejsca, niż dostał.
    // (Liczenie paska z available_width() + dokładanie pola obok poszerzało panel
    // o kilka pikseli w każdej klatce i rozpychało okno.)
    let total = ui.available_width().clamp(160.0, MAX_SLIDER_WIDTH);
    let state_at = |x: f64| worst(zones.state(x), probe.and_then(|p| p.at(x)).map(|s| s.state));
    let st = state_at(*v);
    ui.allocate_ui_with_layout(vec2(total, 22.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
        // kropka stanu (zawsze rezerwuje miejsce, żeby pasek nie skakał)
        let (dot, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
        if let Some(st) = st {
            ui.painter().circle_filled(dot.center(), 3.5, st.color());
        }
        let r = ui.add(
            DragValue::new(v)
                .range(range.clone())
                .suffix(suffix.to_string())
                .speed(speed(&range))
                .max_decimals(decimals),
        );
        changed |= r.changed();
        let w = ui.available_width().max(40.0);
        let (rect, resp) = ui.allocate_exact_size(vec2(w, 20.0), Sense::click_and_drag());
        let pad = 7.0;
        let span = (hi - lo).max(1e-12);
        let x_of = |x: f64| {
            let t = ((x - lo) / span).clamp(0.0, 1.0) as f32;
            rect.left() + pad + t * (rect.width() - 2.0 * pad)
        };
        if resp.dragged() || resp.clicked() {
            if let Some(p) = resp.interact_pointer_pos() {
                let t = f64::from(((p.x - rect.left() - pad) / (rect.width() - 2.0 * pad)).clamp(0.0, 1.0));
                let nv = round_to(lo + t * span, decimals).clamp(lo, hi);
                if (nv - *v).abs() > 1e-12 {
                    *v = nv;
                    changed = true;
                }
            }
        }
        let painter = ui.painter_at(rect.expand(2.0));
        let cy = rect.center().y;
        let track = |a: f64, b: f64, c: Color32| {
            let r = Rect::from_min_max(pos2(x_of(a), cy - 3.0), pos2(x_of(b), cy + 3.0));
            painter.rect_filled(r, CornerRadius::same(2), c);
        };
        let fill = |s: Option<State>| match s {
            Some(State::Ok) => theme::OK.gamma_multiply(0.85),
            Some(State::Warn) => theme::WARN.gamma_multiply(0.55),
            Some(State::Bad) => theme::ERR.gamma_multiply(0.75),
            None => theme::WIDGET_ACTIVE,
        };
        if let Some(p) = probe {
            // pasek z przeliczeń: każdy punkt sondy maluje odcinek do połowy drogi do sąsiadów;
            // sąsiednie odcinki w tym samym kolorze scalane w jeden (bez „koralików”)
            let xs: Vec<f64> = p.samples.iter().map(|s| s.x).collect();
            let mut run: Option<(f64, f64, Color32)> = None;
            for (i, smp) in p.samples.iter().enumerate() {
                let a = if i == 0 { lo } else { 0.5 * (xs[i - 1] + xs[i]) };
                let b = if i + 1 == xs.len() { hi } else { 0.5 * (xs[i] + xs[i + 1]) };
                // nieaktualny wynik (trwa przeliczanie) — przygaszony
                let c = fill(worst(Some(smp.state), zones.state(smp.x)));
                let c = if p.stale { c.gamma_multiply(0.45) } else { c };
                run = match run {
                    Some((ra, _, rc)) if rc == c => Some((ra, b, rc)),
                    Some((ra, rb, rc)) => {
                        track(ra, rb, rc);
                        Some((a, b, c))
                    }
                    None => Some((a, b, c)),
                };
            }
            if let Some((ra, rb, rc)) = run {
                track(ra, rb, rc);
            }
            // linia mocy maksymalnej (gdzie silnik rusza)
            if p.p_peak > 0.0 {
                let pts: Vec<_> = p
                    .samples
                    .iter()
                    .filter_map(|s| s.p_max.map(|pm| pos2(x_of(s.x), rect.bottom() - 1.0 - (pm / p.p_peak) as f32 * (rect.height() - 3.0))))
                    .collect();
                painter.add(egui::Shape::line(pts, Stroke::new(1.0, theme::CYAN.gamma_multiply(0.7))));
            }
        } else {
            // podkład: żółty, gdy jest strefa zalecana; neutralny bez stref
            let base = if zones.good.is_some() { theme::WARN.gamma_multiply(0.45) } else { theme::WIDGET_ACTIVE };
            track(lo, hi, base);
        }
        if let (None, Some((a, b))) = (probe, zones.good) {
            track(a.max(lo), b.min(hi), theme::OK.gamma_multiply(0.85));
        }
        if let (None, Some(b)) = (probe, zones.bad_below) {
            if b > lo {
                track(lo, b.min(hi), theme::ERR.gamma_multiply(0.75));
            }
        }
        if let (None, Some(b)) = (probe, zones.bad_above) {
            if b < hi {
                track(b.max(lo), hi, theme::ERR.gamma_multiply(0.75));
            }
        }
        // znacznik wartości
        let col = st.map_or(theme::AMBER, State::color);
        let x = x_of(*v);
        let hovered = resp.hovered() || resp.dragged();
        let knob = Rect::from_center_size(pos2(x, cy), vec2(if hovered { 7.0 } else { 5.0 }, 16.0));
        painter.rect_filled(knob, CornerRadius::same(2), col);
        painter.rect_stroke(knob, CornerRadius::same(2), Stroke::new(1.0, theme::BG_DEEP), egui::StrokeKind::Outside);
        match probe {
            Some(p) => {
                // podpowiedź dla miejsca pod kursorem
                if let Some(hp) = resp.hover_pos() {
                    let t = f64::from(((hp.x - rect.left() - pad) / (rect.width() - 2.0 * pad)).clamp(0.0, 1.0));
                    let x = lo + t * span;
                    if let Some(smp) = p.at(x) {
                        let mut text = format!("Przy {x:.decimals$}{suffix}: ");
                        text.push_str(match state_at(x) {
                            Some(State::Bad) => "BŁĄD",
                            Some(State::Warn) => "uwaga",
                            _ => "OK",
                        });
                        for w in &smp.why {
                            text.push_str(&format!("\n• {w}"));
                        }
                        if smp.why.is_empty() && zones.state(x) == Some(State::Warn) {
                            text.push_str("\n• poza zakresem zalecanym w zwiad.pdf");
                        }
                        match (smp.p_max, smp.m_stall) {
                            (Some(pm), Some(ms)) => text.push_str(&format!("\nMoc max {pm:.1} W, moment utyku {:.0} mNm", ms * 1e3)),
                            _ => text.push_str("\nSilnik nie ruszy"),
                        }
                        text.push_str("\n\nKolor paska = wynik przeliczenia całego projektu przy tej wartości\n(reszta ustawień bez zmian). Niebieska linia = moc maksymalna.");
                        resp.on_hover_text(text);
                    }
                }
            }
            None => {
                if zones.has_any() {
                    resp.on_hover_text(zones.describe(suffix, decimals));
                }
            }
        }
    });
    changed
}

/// `zone_slider_p` dla wartości SI: `scale` = mnożnik SI → jednostka wyświetlana.
#[allow(clippy::too_many_arguments)]
pub fn zone_num_p(
    ui: &mut Ui,
    si: &mut f64,
    scale: f64,
    range: RangeInclusive<f64>,
    zones: Zones,
    probe: Option<&Probe>,
    suffix: &str,
    decimals: usize,
) -> bool {
    let mut v = *si * scale;
    if zone_slider_p(ui, &mut v, range, zones, probe, suffix, decimals) {
        *si = v / scale;
        true
    } else {
        false
    }
}

/// `zone_slider` dla wartości SI: `scale` = mnożnik SI → jednostka wyświetlana.
pub fn zone_num(
    ui: &mut Ui,
    si: &mut f64,
    scale: f64,
    range: RangeInclusive<f64>,
    zones: Zones,
    suffix: &str,
    decimals: usize,
) -> bool {
    let mut v = *si * scale;
    if zone_slider(ui, &mut v, range, zones, suffix, decimals) {
        *si = v / scale;
        true
    } else {
        false
    }
}

fn speed(range: &RangeInclusive<f64>) -> f64 {
    ((range.end() - range.start()) / 400.0).max(1e-4)
}

/// Pole przeciągane. `scale` = mnożnik SI → jednostka wyświetlana (np. 1e3 dla mm).
pub fn num(
    ui: &mut Ui,
    si: &mut f64,
    scale: f64,
    range: RangeInclusive<f64>,
    suffix: &str,
    decimals: usize,
) -> bool {
    let mut v = *si * scale;
    let sp = speed(&range);
    let r = ui.add(
        DragValue::new(&mut v)
            .range(range)
            .suffix(suffix.to_string())
            .speed(sp)
            .max_decimals(decimals),
    );
    if r.changed() {
        *si = v / scale;
        true
    } else {
        false
    }
}

/// Opis pola `Dim`.
pub struct DimSpec<'a> {
    pub ratio_range: RangeInclusive<f64>,
    pub ratio_hint: &'a str,
    pub mm_range: RangeInclusive<f64>,
    /// Wymiar odniesienia proporcji [m] (np. D_s dla κ_r).
    pub reference: f64,
    /// Bieżąca wartość wymiaru [m] (z ostatniego raportu).
    pub current: f64,
    pub ratio_decimals: usize,
    /// Strefy w jednostkach proporcji (dla trybu mm przeliczane przez `reference`).
    pub zones: Zones,
    /// Sondy przeliczeń: (tryb proporcji, tryb mm).
    pub probe: (Option<&'a Probe>, Option<&'a Probe>),
}

/// Edytor `Dim`: przełącznik „proporcja / mm” + suwak ze strefami (w wybranej jednostce).
pub fn dim_edit(ui: &mut Ui, dim: &mut Dim, spec: &DimSpec<'_>) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        let is_ratio = matches!(dim, Dim::Ratio(_));
        if ui
            .selectable_label(is_ratio, "×")
            .on_hover_text(format!("Proporcja: {}", spec.ratio_hint))
            .clicked()
            && !is_ratio
            && spec.reference > 0.0
        {
            *dim = Dim::Ratio(spec.current / spec.reference);
            changed = true;
        }
        if ui
            .selectable_label(!is_ratio, "mm")
            .on_hover_text("Wymiar jawny")
            .clicked()
            && is_ratio
        {
            *dim = Dim::Explicit(spec.current);
            changed = true;
        }
        match dim {
            Dim::Ratio(_) => ui.weak(format!("proporcja ({}) = {:.2} mm", spec.ratio_hint, spec.current * 1e3)),
            Dim::Explicit(_) if spec.reference > 0.0 => ui.weak(format!("wymiar = {:.3}× ({})", spec.current / spec.reference, spec.ratio_hint)),
            Dim::Explicit(_) => ui.weak("wymiar"),
        };
    });
    match dim {
        Dim::Ratio(r) => {
            changed |= zone_slider_p(ui, r, spec.ratio_range.clone(), spec.zones, spec.probe.0, "×", spec.ratio_decimals);
        }
        Dim::Explicit(v) => {
            let zones = if spec.reference > 0.0 { spec.zones.scaled(spec.reference * 1e3) } else { Zones::NONE };
            changed |= zone_num_p(ui, v, 1e3, spec.mm_range.clone(), zones, spec.probe.1, " mm", 2);
        }
    }
    changed
}

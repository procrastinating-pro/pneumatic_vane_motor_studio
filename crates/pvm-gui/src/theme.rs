//! Motyw „Industrial Dark Mode”: grafitowe panele, akcent ostrzegawczy (amber),
//! stalowe szarości, ostre narożniki, odczyty liczbowe jak na wyświetlaczu maszyny.
//!
//! Wszystkie kolory w GUI pochodzą z tego modułu — nie wpisuj `Color32` na sztywno.

use egui::{
    Color32, CornerRadius, FontFamily, FontId, Frame, Margin, Pos2, RichText, Sense, Shadow, Shape,
    Stroke, TextStyle, ThemePreference, Ui, Vec2, Visuals, pos2, vec2,
};

const fn hex(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

// ---------------------------------------------------------------- paleta
pub const BG_DEEP: Color32 = hex(0x0B0D10);
pub const PANEL: Color32 = hex(0x14171B);
pub const PANEL_ALT: Color32 = hex(0x1A1E23);
pub const WIDGET: Color32 = hex(0x22272D);
pub const WIDGET_HOVER: Color32 = hex(0x2B3138);
pub const WIDGET_ACTIVE: Color32 = hex(0x353C44);
pub const BORDER: Color32 = hex(0x2C3238);
pub const BORDER_HI: Color32 = hex(0x48515B);
pub const TEXT: Color32 = hex(0xD5D9DE);
pub const TEXT_DIM: Color32 = hex(0x88919B);
pub const STEEL: Color32 = hex(0xA3ADB8);
pub const AMBER: Color32 = hex(0xFFB000);
pub const AMBER_DIM: Color32 = hex(0x7A5600);
pub const OK: Color32 = hex(0x3DDC84);
pub const WARN: Color32 = hex(0xFF8F1F);
pub const ERR: Color32 = hex(0xFF4040);
pub const INFO: Color32 = hex(0x4FA3FF);
pub const CYAN: Color32 = hex(0x2EC4D6);

// Rysunki techniczne (przekrój, schemat przekładni)
pub const DRAW_HOUSING: Color32 = hex(0x3A4149);
pub const DRAW_CHAMBER: Color32 = hex(0x0F1418);
pub const DRAW_ROTOR: Color32 = hex(0x7E8893);
pub const DRAW_GROOVE: Color32 = hex(0x0A0C0E);
pub const DRAW_VANE: Color32 = AMBER;
pub const DRAW_SHAFT: Color32 = hex(0xC9CED4);
pub const DRAW_LINE: Color32 = hex(0x05070A);
pub const DRAW_ERR_FILL: Color32 = Color32::from_rgba_premultiplied(110, 16, 16, 120);
pub const DRAW_ORING: Color32 = Color32::from_rgba_premultiplied(30, 80, 140, 150);
pub const DRAW_BEARING: Color32 = Color32::from_rgba_premultiplied(110, 110, 40, 90);

/// Stan wartości w tabelach i wskaźnikach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Ok,
    Warn,
    Bad,
}

impl State {
    pub fn color(self) -> Color32 {
        match self {
            State::Ok => OK,
            State::Warn => WARN,
            State::Bad => ERR,
        }
    }
}

// ---------------------------------------------------------------- styl
pub fn apply(ctx: &egui::Context) {
    let mut v = Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = PANEL;
    v.extreme_bg_color = BG_DEEP;
    v.faint_bg_color = PANEL_ALT;
    v.window_stroke = Stroke::new(1.0, BORDER_HI);
    v.window_corner_radius = CornerRadius::same(2);
    v.menu_corner_radius = CornerRadius::same(2);
    v.window_shadow = Shadow::NONE;
    v.popup_shadow = Shadow::NONE;
    v.hyperlink_color = AMBER;
    v.warn_fg_color = WARN;
    v.error_fg_color = ERR;
    v.selection.bg_fill = AMBER_DIM;
    v.selection.stroke = Stroke::new(1.0, AMBER);
    v.slider_trailing_fill = true;
    v.grid.striped = true;
    v.grid.stripe_fill = Some(PANEL_ALT);

    let w = &mut v.widgets;
    let cr = CornerRadius::same(2);
    w.noninteractive.bg_fill = PANEL;
    w.noninteractive.weak_bg_fill = PANEL;
    w.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    w.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    w.noninteractive.corner_radius = cr;
    w.inactive.bg_fill = WIDGET;
    w.inactive.weak_bg_fill = WIDGET;
    w.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    w.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    w.inactive.corner_radius = cr;
    w.hovered.bg_fill = WIDGET_HOVER;
    w.hovered.weak_bg_fill = WIDGET_HOVER;
    w.hovered.bg_stroke = Stroke::new(1.0, AMBER_DIM);
    w.hovered.fg_stroke = Stroke::new(1.5, hex(0xF2F4F6));
    w.hovered.corner_radius = cr;
    w.active.bg_fill = WIDGET_ACTIVE;
    w.active.weak_bg_fill = WIDGET_ACTIVE;
    w.active.bg_stroke = Stroke::new(1.0, AMBER);
    w.active.fg_stroke = Stroke::new(2.0, AMBER);
    w.active.corner_radius = cr;
    w.open.bg_fill = WIDGET_HOVER;
    w.open.weak_bg_fill = WIDGET_HOVER;
    w.open.bg_stroke = Stroke::new(1.0, BORDER_HI);
    w.open.fg_stroke = Stroke::new(1.0, AMBER);
    w.open.corner_radius = cr;

    ctx.all_styles_mut(|s| {
        s.visuals = v.clone();
        s.spacing.item_spacing = vec2(8.0, 5.0);
        s.spacing.button_padding = vec2(8.0, 3.0);
        s.spacing.interact_size.y = 22.0;
        s.spacing.slider_width = 150.0;
        s.text_styles = [
            (TextStyle::Heading, FontId::new(18.0, FontFamily::Proportional)),
            (TextStyle::Body, FontId::new(13.5, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(13.5, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace)),
            (TextStyle::Small, FontId::new(11.0, FontFamily::Proportional)),
        ]
        .into();
    });
    ctx.set_theme(ThemePreference::Dark);
}

// ---------------------------------------------------------------- ramki
pub fn bar_frame() -> Frame {
    Frame::new()
        .fill(BG_DEEP)
        .inner_margin(Margin::symmetric(10, 6))
        .stroke(Stroke::new(1.0, BORDER))
}

pub fn side_frame() -> Frame {
    Frame::new()
        .fill(PANEL)
        .inner_margin(Margin::symmetric(10, 8))
        .stroke(Stroke::new(1.0, BORDER))
}

pub fn central_frame() -> Frame {
    Frame::new().fill(hex(0x111417)).inner_margin(Margin::same(10))
}

/// Ramka „płyty” z obramowaniem — grupuje bloki wyników.
pub fn plate() -> Frame {
    Frame::new()
        .fill(PANEL)
        .inner_margin(Margin::same(8))
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(2))
}

// ---------------------------------------------------------------- elementy
/// Nagłówek sekcji: znacznik amber + tytuł wersalikami.
pub fn section(ui: &mut Ui, title: &str) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(4.0, 14.0), Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::ZERO, AMBER);
        ui.label(RichText::new(title.to_uppercase()).color(AMBER).strong().size(12.5));
    });
    let r = ui.available_rect_before_wrap();
    ui.painter().line_segment(
        [pos2(r.left(), r.top()), pos2(r.right(), r.top())],
        Stroke::new(1.0, BORDER),
    );
    ui.add_space(3.0);
}

/// Pas ostrzegawczy (żółto-czarne skosy) na pełną szerokość.
pub fn hazard_stripe(ui: &mut Ui, height: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let painter = ui.painter().with_clip_rect(rect);
    painter.rect_filled(rect, CornerRadius::ZERO, hex(0x111111));
    let step = 16.0;
    let mut x = rect.left() - height;
    while x < rect.right() + height {
        let pts = vec![
            pos2(x, rect.bottom()),
            pos2(x + step / 2.0, rect.bottom()),
            pos2(x + step / 2.0 + height, rect.top()),
            pos2(x + height, rect.top()),
        ];
        painter.add(Shape::convex_polygon(pts, AMBER, Stroke::NONE));
        x += step;
    }
}

/// Dioda stanu z etykietą.
pub fn led(ui: &mut Ui, color: Color32, text: impl Into<String>) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
        let c: Pos2 = rect.center();
        ui.painter().circle_filled(c, 4.5, color.gamma_multiply(0.25));
        ui.painter().circle_filled(c, 3.0, color);
        ui.label(RichText::new(text.into()).monospace().color(color));
    });
}

/// Odczyt „wyświetlacza”: mała etykieta nad wartością.
pub fn readout(ui: &mut Ui, label: &str, value: &str, color: Color32) {
    plate().inner_margin(Margin::symmetric(8, 3)).show(ui, |ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.label(RichText::new(label).size(10.0).color(TEXT_DIM));
            ui.label(RichText::new(value).monospace().size(15.0).color(color).strong());
        });
    });
}

/// Etykieta wersalikami dla przycisków zakładek.
pub fn tab_text(t: &str, selected: bool) -> RichText {
    let rt = RichText::new(t.to_uppercase()).size(12.5).strong();
    if selected { rt.color(AMBER) } else { rt.color(STEEL) }
}

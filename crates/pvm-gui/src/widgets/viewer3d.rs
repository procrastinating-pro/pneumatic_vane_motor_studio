//! Programowy podgląd 3D złożenia: rzut ortogonalny, rasteryzacja z z-buforem na CPU,
//! cieniowanie Lamberta i kontury części (krawędzie głębokości / granice części).
//! Bez zależności od GPU — obraz trafia do egui jako tekstura.

use std::collections::HashSet;

use egui::{Align2, Color32, ColorImage, FontId, Rect, Sense, Stroke, TextureHandle, TextureOptions, Ui, Vec2, pos2, vec2};

use crate::model3d::{Group, Model, V3};
use crate::theme;

pub struct Camera {
    /// Obrót wokół osi pionowej ekranu [rad].
    pub yaw: f32,
    /// Pochylenie [rad].
    pub pitch: f32,
    /// Powiększenie (1 = model mieści się w oknie).
    pub zoom: f32,
    pub pan: Vec2,
}

impl Default for Camera {
    fn default() -> Self {
        // oś silnika poziomo (wyjście w prawo), lekko z góry i z boku
        Self { yaw: -0.35, pitch: -1.2, zoom: 1.0, pan: Vec2::ZERO }
    }
}

pub struct ViewerState {
    pub cam: Camera,
    pub hidden: HashSet<Group>,
    pub section: bool,
    pub explode: f32,
    pub ghost_housing: bool,
    cache: Option<CacheKey>,
    texture: Option<TextureHandle>,
}

impl Default for ViewerState {
    fn default() -> Self {
        Self {
            cam: Camera::default(),
            hidden: HashSet::new(),
            section: false,
            explode: 0.0,
            ghost_housing: false,
            cache: None,
            texture: None,
        }
    }
}

#[derive(PartialEq, Clone)]
struct CacheKey {
    rect: Rect,
    yaw: f32,
    pitch: f32,
    zoom: f32,
    pan: Vec2,
    hidden: Vec<Group>,
    section: bool,
    explode: f32,
    ghost: bool,
    tris: usize,
    dir: std::path::PathBuf,
    ppp: f32,
}

fn part_color(name: &str) -> Color32 {
    match name {
        "stator" => Color32::from_rgb(70, 86, 104),
        n if n.starts_with("ring_gear") => Color32::from_rgb(64, 72, 82),
        "cover_front" | "cover_rear" | "gear_cover" => Color32::from_rgb(120, 130, 142),
        "rotor" => Color32::from_rgb(196, 110, 30),
        "vanes_asm" | "sun_gear" => theme::AMBER,
        "shaft" | "output_shaft" => Color32::from_rgb(200, 205, 212),
        "planets_asm" => theme::CYAN,
        n if n.starts_with("carrier") => Color32::from_rgb(150, 96, 40),
        _ => Color32::from_rgb(150, 150, 140),
    }
}

/// Rzut: model obrócony tak, by oś silnika (Z modelu) leżała poziomo (świat X = −Z modelu,
/// góra świata = Y modelu), potem obrót wokół pionu (yaw) i pochylenie (pitch).
/// Zwraca (x, y, głębokość; większa = bliżej widza).
fn rot(v: V3, yaw: f32, pitch: f32) -> V3 {
    let w = V3::new(-v.z, -v.x, v.y);
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    let x = w.x * cy - w.y * sy;
    let y = w.x * sy + w.y * cy;
    let z = w.z;
    V3::new(x, y * cp - z * sp, y * sp + z * cp)
}

pub fn controls(ui: &mut Ui, st: &mut ViewerState) {
    ui.horizontal_wrapped(|ui| {
        ui.checkbox(&mut st.section, "Przekrój połówkowy");
        ui.checkbox(&mut st.ghost_housing, "Korpus półprzezroczysty")
            .on_hover_text("Stator i wieńce przekładni, a z zaworem także pokrywa tylna (korpus zaworu)");
        ui.label("Rozstrzelenie");
        ui.add(egui::Slider::new(&mut st.explode, 0.0..=1.5).show_value(false));
        if ui.button("Widok domyślny").clicked() {
            st.cam = Camera::default();
        }
        use std::f32::consts::FRAC_PI_2;
        for (label, yaw, pitch) in [("Bok", 0.0, -FRAC_PI_2), ("Góra", 0.0, 0.0), ("Od wyjścia", -FRAC_PI_2, -FRAC_PI_2)] {
            if ui.button(label).clicked() {
                st.cam.yaw = yaw;
                st.cam.pitch = pitch;
                st.cam.pan = Vec2::ZERO;
            }
        }
    });
    ui.horizontal_wrapped(|ui| {
        for g in Group::ALL {
            let mut vis = !st.hidden.contains(&g);
            if ui.checkbox(&mut vis, g.label()).changed() {
                if vis {
                    st.hidden.remove(&g);
                } else {
                    st.hidden.insert(g);
                }
            }
        }
    });
}

pub fn draw(ui: &mut Ui, model: &Model, st: &mut ViewerState, size: Vec2) {
    let (resp, painter) = ui.allocate_painter(size, Sense::click_and_drag());
    let rect = resp.rect;

    // --- sterowanie myszą
    if resp.dragged_by(egui::PointerButton::Primary) {
        let d = resp.drag_delta();
        st.cam.yaw -= d.x * 0.01;
        st.cam.pitch = (st.cam.pitch + d.y * 0.01).clamp(-3.1, 3.1);
    }
    if resp.dragged_by(egui::PointerButton::Secondary) || resp.dragged_by(egui::PointerButton::Middle) {
        st.cam.pan += resp.drag_delta();
    }
    if resp.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll != 0.0 {
            st.cam.zoom = (st.cam.zoom * (1.0 + scroll * 0.0015)).clamp(0.2, 20.0);
        }
    }
    if resp.double_clicked() {
        st.cam = Camera::default();
    }

    // --- obraz (przeliczany tylko przy zmianie widoku)
    let mut hidden: Vec<Group> = st.hidden.iter().copied().collect();
    hidden.sort_by_key(|g| *g as u8);
    let key = CacheKey {
        rect,
        yaw: st.cam.yaw,
        pitch: st.cam.pitch,
        zoom: st.cam.zoom,
        pan: st.cam.pan,
        hidden,
        section: st.section,
        explode: st.explode,
        ghost: st.ghost_housing,
        tris: model.triangles,
        dir: model.dir.clone(),
        ppp: ui.ctx().pixels_per_point(),
    };
    if st.cache.as_ref() != Some(&key) || st.texture.is_none() {
        let img = render(model, st, rect, key.ppp);
        match &mut st.texture {
            Some(t) => t.set(img, TextureOptions::LINEAR),
            None => st.texture = Some(ui.ctx().load_texture("pvm_view3d", img, TextureOptions::LINEAR)),
        }
        st.cache = Some(key);
    }
    if let Some(t) = &st.texture {
        painter.image(t.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    }

    // --- osie
    let o = pos2(rect.left() + 46.0, rect.bottom() - 46.0);
    for (axis, color, label) in [
        (V3::new(1.0, 0.0, 0.0), theme::ERR, "X"),
        (V3::new(0.0, 1.0, 0.0), theme::OK, "Y"),
        (V3::new(0.0, 0.0, 1.0), theme::INFO, "Z"),
    ] {
        let r = rot(axis, st.cam.yaw, st.cam.pitch);
        let tip = o + vec2(r.x, -r.y) * 30.0;
        painter.line_segment([o, tip], Stroke::new(2.0, color));
        painter.text(tip, Align2::CENTER_CENTER, label, FontId::monospace(11.0), color);
    }
    painter.text(
        rect.right_top() + vec2(-8.0, 8.0),
        Align2::RIGHT_TOP,
        format!("{} części · {} trójkątów", model.parts.len(), model.triangles),
        FontId::monospace(11.0),
        theme::TEXT_DIM,
    );
    painter.text(
        rect.left_top() + vec2(8.0, 8.0),
        Align2::LEFT_TOP,
        "LPM: obrót · PPM/ŚPM: przesuń · kółko: zoom · 2×klik: reset",
        FontId::proportional(11.0),
        theme::TEXT_DIM,
    );
    painter.rect_stroke(rect, 0.0, Stroke::new(1.0, theme::BORDER), egui::StrokeKind::Inside);
}

struct Raster {
    w: usize,
    h: usize,
    color: Vec<[f32; 3]>,
    depth: Vec<f32>,
    id: Vec<u16>,
    /// Tolerancja głębokości — pokrywające się powierzchnie nie migoczą.
    eps: f32,
    /// Okres szrafury przekroju [px].
    hatch: usize,
}

impl Raster {
    fn new(w: usize, h: usize) -> Self {
        let bg = theme::BG_DEEP;
        let mut color = vec![[f32::from(bg.r()), f32::from(bg.g()), f32::from(bg.b())]; w * h];
        // delikatna siatka tła co 40 px (logicznych)
        for y in 0..h {
            for x in 0..w {
                if x % 48 == 0 || y % 48 == 0 {
                    let c = &mut color[y * w + x];
                    for v in c.iter_mut() {
                        *v += 7.0;
                    }
                }
            }
        }
        Self { w, h, color, depth: vec![f32::NEG_INFINITY; w * h], id: vec![u16::MAX; w * h], eps: 0.0, hatch: 6 }
    }

    /// Rasteryzacja trójkąta (piksele, głębokość: większa = bliżej widza).
    fn tri(&mut self, p: [[f32; 3]; 3], rgb: [f32; 3], id: u16, alpha: Option<f32>, hatch: bool) {
        let [a, b, c] = p;
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if area.abs() < 1e-6 {
            return;
        }
        let min_x = a[0].min(b[0]).min(c[0]).floor().max(0.0) as usize;
        let max_x = (a[0].max(b[0]).max(c[0]).ceil() as isize).min(self.w as isize - 1);
        let min_y = a[1].min(b[1]).min(c[1]).floor().max(0.0) as usize;
        let max_y = (a[1].max(b[1]).max(c[1]).ceil() as isize).min(self.h as isize - 1);
        if max_x < 0 || max_y < 0 {
            return;
        }
        let inv = 1.0 / area;
        for y in min_y..=max_y as usize {
            let py = y as f32 + 0.5;
            for x in min_x..=max_x as usize {
                let px = x as f32 + 0.5;
                let w0 = ((b[0] - px) * (c[1] - py) - (b[1] - py) * (c[0] - px)) * inv;
                let w1 = ((c[0] - px) * (a[1] - py) - (c[1] - py) * (a[0] - px)) * inv;
                let w2 = 1.0 - w0 - w1;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                let z = w0 * a[2] + w1 * b[2] + w2 * c[2];
                let i = y * self.w + x;
                if z <= self.depth[i] + self.eps {
                    continue;
                }
                match alpha {
                    None => {
                        self.depth[i] = z;
                        // szrafura przekroju: ukośne pasy co `hatch` px
                        self.color[i] = if hatch && ((x + y) / self.hatch) % 2 == 0 { rgb.map(|v| v * 0.55) } else { rgb };
                        self.id[i] = id;
                    }
                    Some(al) => {
                        let d = &mut self.color[i];
                        for k in 0..3 {
                            d[k] = d[k] * (1.0 - al) + rgb[k] * al;
                        }
                    }
                }
            }
        }
    }

    /// Kontury: skok głębokości albo granica dwóch części → ciemna linia.
    fn outlines(&mut self, depth_jump: f32) {
        let (w, h) = (self.w, self.h);
        let mut edge = vec![false; w * h];
        for y in 0..h.saturating_sub(1) {
            for x in 0..w.saturating_sub(1) {
                let i = y * w + x;
                for j in [i + 1, i + w] {
                    let (ia, ib) = (self.id[i], self.id[j]);
                    if ia == u16::MAX && ib == u16::MAX {
                        continue;
                    }
                    let jump = ia != ib || (self.depth[i] - self.depth[j]).abs() > depth_jump;
                    if jump {
                        edge[i] = true;
                    }
                }
            }
        }
        for (c, e) in self.color.iter_mut().zip(edge) {
            if e {
                for v in c.iter_mut() {
                    *v *= 0.25;
                }
            }
        }
    }

    fn image(self) -> ColorImage {
        let px: Vec<Color32> = self
            .color
            .iter()
            .map(|c| Color32::from_rgb(c[0].clamp(0.0, 255.0) as u8, c[1].clamp(0.0, 255.0) as u8, c[2].clamp(0.0, 255.0) as u8))
            .collect();
        ColorImage::new([self.w, self.h], px)
    }
}

/// Skala „model w kadrze” liczona z obrysu prostopadłościanu w widoku domyślnym (stała
/// przy obracaniu — kółko myszy zmienia tylko `zoom`). `explode` wydłuża obrys wzdłuż osi.
fn fit_scale(model: &Model, w: f32, h: f32, explode: f32) -> f32 {
    let cam = Camera::default();
    let c = model.center();
    let (lo, hi) = (model.min.sub(c), model.max.sub(c));
    let (z_lo, z_hi) = (lo.z - explode / 2.0, hi.z + explode / 2.0);
    let (mut dx, mut dy) = (0.0f32, 0.0f32);
    for &x in &[lo.x, hi.x] {
        for &y in &[lo.y, hi.y] {
            for &z in &[z_lo, z_hi] {
                let p = rot(V3::new(x, y, z), cam.yaw, cam.pitch);
                dx = dx.max(p.x.abs());
                dy = dy.max(p.y.abs());
            }
        }
    }
    // 92 % kadru; obrys prostopadłościanu jest nieco większy od bryły, więc wychodzi ciasno
    0.92 * (w / (2.0 * dx.max(1e-3))).min(h / (2.0 * dy.max(1e-3)))
}

/// Docina trójkąt do półprzestrzeni x ≤ 0 modelu (płaszczyzna przekroju przez oś silnika;
/// odpada połowa zwrócona do widza w widoku domyślnym).
fn clip_x(t: &[V3; 3]) -> Vec<[V3; 3]> {
    let inside: Vec<bool> = t.iter().map(|v| v.x <= 0.0).collect();
    match inside.iter().filter(|b| **b).count() {
        3 => vec![*t],
        0 => Vec::new(),
        _ => {
            let mut poly = Vec::with_capacity(4);
            for i in 0..3 {
                let (a, b) = (t[i], t[(i + 1) % 3]);
                if a.x <= 0.0 {
                    poly.push(a);
                }
                if (a.x <= 0.0) != (b.x <= 0.0) {
                    let k = a.x / (a.x - b.x);
                    poly.push(a.add(b.sub(a).scale(k)));
                }
            }
            (1..poly.len().saturating_sub(1)).map(|i| [poly[0], poly[i], poly[i + 1]]).collect()
        }
    }
}

fn render(model: &Model, st: &ViewerState, rect: Rect, ppp: f32) -> ColorImage {
    let w = ((rect.width() * ppp).round() as usize).max(1);
    let h = ((rect.height() * ppp).round() as usize).max(1);
    let mut r = Raster::new(w, h);
    r.eps = model.radius() * 2e-4;
    r.hatch = ((5.0 * ppp) as usize).max(2);
    let c = model.center();
    let span = (model.max.z - model.min.z).max(1.0);
    // kadr obejmuje też rozsunięte części
    let scale = fit_scale(model, w as f32, h as f32, st.explode * span * 1.2) * st.cam.zoom;
    let (ox, oy) = (w as f32 / 2.0 + st.cam.pan.x * ppp, h as f32 / 2.0 + st.cam.pan.y * ppp);
    let light = V3::new(-0.35, 0.45, 1.0).norm(); // w układzie kamery

    let mut ghosts = Vec::new();
    // Z zaworem pokrywa tylna jest korpusem zaworu — półprzezroczysta razem ze statorem,
    // żeby było widać suwak i kanały.
    let has_valve = model.parts.iter().any(|p| p.name == "valve_spool");
    for (pi, part) in model.parts.iter().enumerate() {
        if st.hidden.contains(&part.group) {
            continue;
        }
        let base = part_color(&part.name);
        let rgb = [f32::from(base.r()), f32::from(base.g()), f32::from(base.b())];
        let ghost = st.ghost_housing && (part.group == Group::Housing || (has_valve && part.name == "cover_rear"));
        let offset = V3::new(0.0, 0.0, (part.center.z - c.z) / span * st.explode * span * 1.2);
        let cut = st.section && !ghost;
        for (t, n) in part.tris.iter().zip(&part.normals) {
            let nv = rot(*n, st.cam.yaw, st.cam.pitch);
            // Ściana tylna widoczna przez przekrój = wnętrze bryły → szrafura (przekrój jak na rysunku).
            let back = cut && nv.z < 0.0;
            let k = if back { 0.55 } else { 0.35 + 0.75 * nv.dot(light).abs() };
            let col = if back { [235.0, 150.0, 30.0].map(|x: f32| x * 0.75) } else { rgb.map(|x| x * k) };
            let pieces = if cut { clip_x(t) } else { vec![*t] };
            for piece in pieces {
                let v = piece.map(|p| rot(p.add(offset).sub(c), st.cam.yaw, st.cam.pitch));
                let pts = v.map(|q| [ox + q.x * scale, oy - q.y * scale, q.z]);
                if ghost {
                    ghosts.push((pts, col));
                } else {
                    r.tri(pts, col, pi as u16, None, back);
                }
            }
        }
    }
    r.outlines(model.radius() * 0.02);
    for (pts, col) in ghosts {
        r.tri(pts, col, u16::MAX - 1, Some(0.22), false);
    }
    r.image()
}

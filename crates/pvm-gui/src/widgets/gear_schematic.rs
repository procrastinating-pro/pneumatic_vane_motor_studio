//! Schemat przekładni planetarnej (widok czołowy) — rzeczywiste zarysy ewolwentowe
//! z `pvm_core::gear_profile`, satelity i wieniec ustawione w fazie zazębienia.

use std::f64::consts::{PI, TAU};

use egui::{Align2, Color32, FontId, Mesh, Pos2, Sense, Shape, Stroke, Ui, Vec2, pos2};
use pvm_core::gear_profile::{center_distance, external_profile, internal_hole_profile, mesh_phases};
use pvm_core::gearbox::GearResult;
use pvm_core::input::PlanetarySpec;

use crate::theme;

pub struct GearView {
    /// Kąt obrotu wału silnika (koła słonecznego) [rad].
    pub angle: f64,
    pub animate: bool,
}

impl Default for GearView {
    fn default() -> Self {
        Self { angle: 0.0, animate: false }
    }
}

struct Tf {
    c: Pos2,
    s: f64,
}

impl Tf {
    fn p(&self, v: [f64; 2]) -> Pos2 {
        pos2(self.c.x + (v[0] * self.s) as f32, self.c.y - (v[1] * self.s) as f32)
    }
}

/// Wypełnia zarys gwiaździsty względem `center` wachlarzem trójkątów.
fn fan(tf: &Tf, center: [f64; 2], outline: &[[f64; 2]], color: Color32) -> Shape {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(tf.p(center), color);
    for p in outline {
        mesh.colored_vertex(tf.p(*p), color);
    }
    let n = outline.len() as u32;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    Shape::mesh(mesh)
}

fn closed(tf: &Tf, outline: &[[f64; 2]], stroke: Stroke) -> Shape {
    Shape::closed_line(outline.iter().map(|p| tf.p(*p)).collect(), stroke)
}

fn shift(poly: Vec<[f64; 2]>, d: [f64; 2]) -> Vec<[f64; 2]> {
    poly.into_iter().map(|p| [p[0] + d[0], p[1] + d[1]]).collect()
}

pub fn controls(ui: &mut Ui, view: &mut GearView) {
    ui.horizontal(|ui| {
        ui.checkbox(&mut view.animate, "Animacja");
        // Suwak zaokrągla do pełnych stopni — przy animacji tylko pokazuje kąt, nie zapisuje go
        // (inaczej w każdej klatce cofałby mały przyrost kąta i koła stałyby w miejscu).
        let mut deg = view.angle.to_degrees().rem_euclid(360.0);
        let resp = ui.add_enabled(
            !view.animate,
            egui::Slider::new(&mut deg, 0.0..=360.0).suffix("° wału").max_decimals(0),
        );
        if resp.changed() && !view.animate {
            view.angle = deg.to_radians();
        }
    });
}

/// `input_div` — iloczyn przełożeń stopni przed tym (wejście stopnia obraca się wolniej niż wał).
#[allow(clippy::too_many_arguments)]
pub fn draw(ui: &mut Ui, spec: &PlanetarySpec, g: &GearResult, d_ext: f64, d_shaft: f64, input_div: f64, view: &mut GearView, size: f32) {
    if view.animate {
        let dt = f64::from(ui.ctx().input(|i| i.stable_dt));
        // pełny cykl: wał × wieniec × iloczyn przełożeń, by kąt nie przeskakiwał przy zawinięciu
        view.angle = (view.angle + dt * TAU * 0.12).rem_euclid(TAU * f64::from(spec.z_r) * 1e3);
        ui.ctx().request_repaint();
    }
    let (resp, painter) = ui.allocate_painter(Vec2::splat(size), Sense::hover());
    let tf = Tf { c: resp.rect.center(), s: f64::from(size) * 0.90 / d_ext };
    let m = spec.module;
    let o = [0.0, 0.0];

    // Kinematyka: wieniec nieruchomy, jarzmo ω_c = ω_s / i, satelita obraca się o −(z_s/z_p)·(θ_s − θ_c) względem jarzma.
    let theta_s = view.angle / input_div.max(1.0);
    let theta_c = theta_s / g.ratio.max(1.0);
    let ph = mesh_phases(spec, 0.0, PI / 2.0);
    let planet_spin = -(f64::from(spec.z_s) / f64::from(spec.z_p)) * (theta_s - theta_c);

    // Korpus + wieniec
    let rim_bad = g.t_rim < g.t_rim_min;
    painter.circle_filled(tf.p(o), (d_ext / 2.0 * tf.s) as f32, if rim_bad { theme::ERR } else { theme::DRAW_HOUSING });
    painter.circle_filled(tf.p(o), (g.d_fr / 2.0 * tf.s + 1.0) as f32, theme::DRAW_ROTOR);
    let hole = internal_hole_profile(m, spec.z_r, ph.ring_gap);
    painter.add(fan(&tf, o, &hole, theme::DRAW_CHAMBER));
    painter.add(closed(&tf, &hole, Stroke::new(1.0, theme::DRAW_LINE)));

    // Satelity
    let a = center_distance(spec);
    let planet_color = if g.neighbour_ok { theme::CYAN } else { theme::ERR };
    for (th0, phi0) in ph.carrier.iter().zip(&ph.planets) {
        let th = th0 + theta_c;
        let c = [a * th.cos(), a * th.sin()];
        let prof = shift(external_profile(m, spec.z_p, phi0 + theta_c + planet_spin), c);
        painter.add(fan(&tf, c, &prof, planet_color.gamma_multiply(0.85)));
        painter.add(closed(&tf, &prof, Stroke::new(1.0, theme::DRAW_LINE)));
        painter.circle_filled(tf.p(c), (m * 2.0 * tf.s) as f32, theme::DRAW_CHAMBER);
        painter.circle_stroke(tf.p(c), (m * 2.0 * tf.s) as f32, Stroke::new(1.0, theme::STEEL));
    }
    // ramię jarzma
    for th0 in &ph.carrier {
        let th = th0 + theta_c;
        painter.line_segment([tf.p(o), tf.p([a * th.cos(), a * th.sin()])], Stroke::new(1.5, theme::STEEL.gamma_multiply(0.6)));
    }

    // Koło słoneczne na wale
    let sun_bad = g.sun_hub_wall < pvm_core::gearbox::SUN_HUB_CRITICAL;
    let sun = external_profile(m, spec.z_s, ph.sun + theta_s);
    painter.add(fan(&tf, o, &sun, if sun_bad { theme::ERR } else { theme::AMBER }));
    painter.add(closed(&tf, &sun, Stroke::new(1.0, theme::DRAW_LINE)));
    painter.circle_filled(tf.p(o), (d_shaft / 2.0 * tf.s) as f32, theme::DRAW_SHAFT);

    let lines = [
        format!("i = {:.2}   N_p = {}   m = {:.2} mm   α = 20°", g.ratio, spec.n_p, m * 1e3),
        format!("z_s/z_p/z_r = {}/{}/{}", spec.z_s, spec.z_p, spec.z_r),
        format!("t_rim {:.2} mm (min {:.2})", g.t_rim * 1e3, g.t_rim_min * 1e3),
    ];
    for (i, l) in lines.iter().enumerate() {
        painter.text(
            resp.rect.left_top() + Vec2::new(4.0, 4.0 + 15.0 * i as f32),
            Align2::LEFT_TOP,
            l,
            FontId::monospace(11.5),
            theme::TEXT,
        );
    }
    if ph.ring_mismatch > 1e-6 {
        painter.text(
            resp.rect.left_bottom() + Vec2::new(4.0, -4.0),
            Align2::LEFT_BOTTOM,
            "Warunek montażowy niespełniony — satelity nie trafiają w wieniec",
            FontId::proportional(12.0),
            theme::ERR,
        );
    }
}

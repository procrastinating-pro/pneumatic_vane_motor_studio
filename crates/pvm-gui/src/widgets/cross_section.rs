//! Przekrój poprzeczny silnika rysowany wektorowo (egui::Painter).
//!
//! Układ: środek statora w (0,0), punkt najmniejszego zbliżenia (φ = 0) na górze,
//! środek rotora przesunięty o mimośród e w górę. Obrót przeciwnie do ruchu wskazówek zegara.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use egui::{Align2, Color32, FontId, Pos2, Sense, Shape, Stroke, Ui, Vec2, pos2};
use pvm_core::DesignReport;
use pvm_core::parts::shaft::ShaftConnection;

use crate::theme;

pub struct SectionView {
    /// Kąt obrotu wirnika [rad].
    pub angle: f64,
    pub animate: bool,
    /// Prędkość animacji [obr/s].
    pub anim_speed: f64,
    pub show_cover_oring: bool,
    pub show_bearing: bool,
    pub show_limits: bool,
    /// Silnik dwukierunkowy: obrót w drugą stronę (zasilany port B).
    pub reverse: bool,
}

impl Default for SectionView {
    fn default() -> Self {
        Self {
            angle: 0.0,
            animate: false,
            anim_speed: 0.15,
            show_cover_oring: false,
            show_bearing: false,
            show_limits: true,
            reverse: false,
        }
    }
}

const HOUSING: Color32 = theme::DRAW_HOUSING;
const CHAMBER: Color32 = theme::DRAW_CHAMBER;
const ROTOR: Color32 = theme::DRAW_ROTOR;
const GROOVE: Color32 = theme::DRAW_GROOVE;
const VANE: Color32 = theme::DRAW_VANE;
const SHAFT: Color32 = theme::DRAW_SHAFT;
const RED: Color32 = theme::ERR;
const RED_FILL: Color32 = theme::DRAW_ERR_FILL;
const OK_LINE: Color32 = theme::OK;
const ORING: Color32 = theme::DRAW_ORING;
const BEARING: Color32 = theme::DRAW_BEARING;
const TEXT: Color32 = theme::TEXT;
const LINE: Color32 = theme::DRAW_LINE;

#[derive(Clone, Copy)]
struct V2 {
    x: f64,
    y: f64,
}

impl V2 {
    fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
    fn polar(r: f64, a: f64) -> Self {
        Self::new(r * a.cos(), r * a.sin())
    }
    fn add(self, o: V2) -> V2 {
        V2::new(self.x + o.x, self.y + o.y)
    }
    fn scale(self, k: f64) -> V2 {
        V2::new(self.x * k, self.y * k)
    }
    fn dot(self, o: V2) -> f64 {
        self.x * o.x + self.y * o.y
    }
    fn rot(self, a: f64) -> V2 {
        let (s, c) = a.sin_cos();
        V2::new(self.x * c - self.y * s, self.x * s + self.y * c)
    }
    fn perp(self) -> V2 {
        V2::new(-self.y, self.x)
    }
}

struct Tf {
    c: Pos2,
    s: f64,
}

impl Tf {
    fn p(&self, v: V2) -> Pos2 {
        pos2(self.c.x + (v.x * self.s) as f32, self.c.y - (v.y * self.s) as f32)
    }
    fn len(&self, l: f64) -> f32 {
        (l * self.s) as f32
    }
}

fn circle_points(tf: &Tf, center: V2, r: f64, n: usize) -> Vec<Pos2> {
    (0..=n)
        .map(|i| tf.p(center.add(V2::polar(r, TAU * i as f64 / n as f64))))
        .collect()
}

fn dashed_circle(painter: &egui::Painter, tf: &Tf, center: V2, r: f64, stroke: Stroke) {
    let pts = circle_points(tf, center, r, 160);
    painter.extend(Shape::dashed_line(&pts, stroke, 6.0, 4.0));
}

/// Wielokąt wału z ewentualnymi ścięciami (punkty rzutowane na cięciwy).
fn shaft_polygon(tf: &Tf, center: V2, r: f64, flats: &[(V2, f64)]) -> Vec<Pos2> {
    (0..96)
        .map(|i| {
            let mut p = V2::polar(r, TAU * i as f64 / 96.0);
            for (n, dist) in flats {
                let proj = p.dot(*n);
                if proj > *dist {
                    p = p.add(n.scale(dist - proj));
                }
            }
            tf.p(center.add(p))
        })
        .collect()
}

pub fn controls(ui: &mut Ui, view: &mut SectionView, reversible: bool) {
    if !reversible {
        view.reverse = false;
    }
    ui.horizontal_wrapped(|ui| {
        if reversible {
            ui.label("Kierunek:");
            ui.selectable_value(&mut view.reverse, false, "⟲ zasilanie A").on_hover_text("Powietrze do portu A, wydech przez B i port dolny");
            ui.selectable_value(&mut view.reverse, true, "⟳ zasilanie B").on_hover_text("Powietrze do portu B, wydech przez A i port dolny");
        }
        ui.checkbox(&mut view.animate, "Animacja obrotu");
        // Suwak zaokrągla do pełnych stopni — przy animacji tylko pokazuje kąt, nie zapisuje go
        // (inaczej w każdej klatce cofałby przyrost i rotor stałby w miejscu).
        let mut deg = view.angle.to_degrees().rem_euclid(360.0);
        let resp = ui.add_enabled(!view.animate, egui::Slider::new(&mut deg, 0.0..=360.0).suffix("°").max_decimals(0));
        if resp.changed() && !view.animate {
            view.angle = deg.to_radians();
        }
        ui.checkbox(&mut view.show_limits, "Strefy kolizji");
        ui.checkbox(&mut view.show_cover_oring, "O-ring pokrywy");
        ui.checkbox(&mut view.show_bearing, "Łożysko");
    });
}

pub fn draw(ui: &mut Ui, r: &DesignReport, view: &mut SectionView, size: f32) {
    if view.animate {
        let dt = f64::from(ui.ctx().input(|i| i.stable_dt));
        let dir = if view.reverse { -1.0 } else { 1.0 };
        view.angle = (view.angle + dir * dt * TAU * view.anim_speed).rem_euclid(TAU);
        ui.ctx().request_repaint();
    }

    let (resp, painter) = ui.allocate_painter(Vec2::splat(size), Sense::hover());
    let g = &r.geometry;
    let tf = Tf {
        c: resp.rect.center(),
        s: f64::from(size) * 0.90 / g.d_ext,
    };
    let origin = V2::new(0.0, 0.0);
    let collision = r.rotor_hub.collision;

    // Korpus i komora
    painter.circle_filled(tf.p(origin), tf.len(g.d_ext / 2.0), HOUSING);
    painter.circle_filled(tf.p(origin), tf.len(g.d_s / 2.0), CHAMBER);
    painter.circle_stroke(tf.p(origin), tf.len(g.d_s / 2.0), Stroke::new(1.0, LINE));

    // Okna dolotu i wylotu (strefa rozprężania przy obrocie CCW leży po lewej).
    // Dwukierunkowy: porty A/B symetryczne względem linii uszczelnienia (góra) + wydech
    // pomocniczy na dole (największa szczelina) — ten sam układ co w CAD.
    let ports: Vec<(f64, &str, Color32)> = if r.input.motor.reversible {
        let (a, b) = if view.reverse { (theme::STEEL, theme::CYAN) } else { (theme::CYAN, theme::STEEL) };
        vec![
            (FRAC_PI_2 + 0.75, if view.reverse { "A (wydech)" } else { "A (zasilanie)" }, a),
            (FRAC_PI_2 - 0.75, if view.reverse { "B (zasilanie)" } else { "B (wydech)" }, b),
            (-FRAC_PI_2, "WYDECH", theme::STEEL),
        ]
    } else {
        vec![(FRAC_PI_2 + 0.75, "WLOT", theme::CYAN), (FRAC_PI_2 + PI + 0.75, "WYLOT", theme::STEEL)]
    };
    for (ang, label, color) in ports {
        let dir = V2::polar(1.0, ang);
        let n = dir.perp().scale(g.d_in / 2.0);
        let a = dir.scale(g.d_s / 2.0);
        let b = dir.scale(g.d_ext / 2.0);
        painter.add(Shape::convex_polygon(
            vec![tf.p(a.add(n)), tf.p(b.add(n)), tf.p(b.add(n.scale(-1.0))), tf.p(a.add(n.scale(-1.0)))],
            color,
            Stroke::NONE,
        ));
        // podpis na zewnątrz korpusu, wyrównany od strony portu (nie wchodzi na rysunek)
        let align = if dir.x < -0.2 {
            Align2::RIGHT_CENTER
        } else if dir.x > 0.2 {
            Align2::LEFT_CENTER
        } else {
            Align2::CENTER_CENTER
        };
        painter.text(
            tf.p(dir.scale(g.d_ext / 2.0 * 1.04)),
            align,
            label,
            FontId::proportional(11.0),
            color,
        );
    }

    // Rotor
    let o_r = V2::new(0.0, g.e);
    let r_r = g.d_r / 2.0;
    let r_s = g.d_s / 2.0;
    painter.circle_filled(tf.p(o_r), tf.len(r_r), ROTOR);

    // Rowki i łopatki
    let vane_h = g.g_row * 0.97;
    for k in 0..g.z {
        let theta = view.angle + FRAC_PI_2 + TAU * f64::from(k) / f64::from(g.z);
        let p = o_r.add(V2::polar(r_r, theta));
        let d = V2::polar(1.0, theta + PI).rot(g.alpha_v); // w głąb rowka
        let n = d.perp();
        let half = g.b_v / 2.0;
        let bottom = p.add(d.scale(g.g_row));
        let groove = vec![
            tf.p(p.add(n.scale(half * 1.15))),
            tf.p(bottom.add(n.scale(half * 1.15))),
            tf.p(bottom.add(n.scale(-half * 1.15))),
            tf.p(p.add(n.scale(-half * 1.15))),
        ];
        painter.add(Shape::convex_polygon(
            groove,
            if collision || r.rotor_hub.web_too_thin { RED } else { GROOVE },
            Stroke::NONE,
        ));
        // Wierzchołek zaokrąglony półkolem R = b_v/2 (jak w CAD): środek łuku leży
        // R_s − R od osi statora, więc łuk styka się ze statorem: |p − t·d| = R_s − R
        let tip_r = half;
        let r_c = r_s - tip_r;
        let pd = p.dot(d);
        let disc = pd * pd - p.dot(p) + r_c * r_c;
        let t = pd + disc.max(0.0).sqrt();
        let c = p.add(d.scale(-t));
        let inner = c.add(d.scale(vane_h - tip_r));
        let mut outline = vec![tf.p(inner.add(n.scale(-half))), tf.p(inner.add(n.scale(half)))];
        const ARC: u32 = 12;
        for i in 0..=ARC {
            // od +n przez −d (na zewnątrz) do −n
            let a = PI * f64::from(i) / f64::from(ARC);
            outline.push(tf.p(c.add(n.scale(tip_r * a.cos())).add(d.scale(-tip_r * a.sin()))));
        }
        painter.add(Shape::convex_polygon(outline, VANE, Stroke::new(0.5, LINE)));
    }

    // Strefy kolizji: promień dna rowków i wymagany promień piasty
    if view.show_limits {
        let hub_req = r.rotor_hub.shaft_radius + r.rotor_hub.t_hub_min;
        if collision {
            painter.circle_filled(tf.p(o_r), tf.len(hub_req), RED_FILL);
        }
        dashed_circle(
            &painter,
            &tf,
            o_r,
            hub_req,
            Stroke::new(1.5, if collision { RED } else { OK_LINE }),
        );
        dashed_circle(
            &painter,
            &tf,
            o_r,
            g.r_dno.max(0.0),
            Stroke::new(1.0, theme::WARN),
        );
    }

    // Wał (obraca się razem z rotorem)
    let rs = r.shaft.d / 2.0;
    let up = V2::polar(1.0, view.angle + FRAC_PI_2);
    match r.shaft.connection {
        ShaftConnection::DFlat => {
            let t = r.shaft.t_d.unwrap_or(0.15 * r.shaft.d);
            painter.add(Shape::convex_polygon(shaft_polygon(&tf, o_r, rs, &[(up, rs - t)]), SHAFT, Stroke::new(1.0, LINE)));
        }
        ShaftConnection::DoubleDFlat => {
            let t = r.shaft.t_d.unwrap_or(0.15 * r.shaft.d);
            painter.add(Shape::convex_polygon(
                shaft_polygon(&tf, o_r, rs, &[(up, rs - t), (up.scale(-1.0), rs - t)]),
                SHAFT,
                Stroke::new(1.0, LINE),
            ));
        }
        ShaftConnection::Key(k) => {
            painter.circle(tf.p(o_r), tf.len(rs), SHAFT, Stroke::new(1.0, LINE));
            let n = up.perp();
            let r0 = rs - (k.h - k.t2);
            let r1 = rs + k.t2;
            painter.add(Shape::convex_polygon(
                vec![
                    tf.p(o_r.add(up.scale(r0)).add(n.scale(k.b / 2.0))),
                    tf.p(o_r.add(up.scale(r1)).add(n.scale(k.b / 2.0))),
                    tf.p(o_r.add(up.scale(r1)).add(n.scale(-k.b / 2.0))),
                    tf.p(o_r.add(up.scale(r0)).add(n.scale(-k.b / 2.0))),
                ],
                theme::STEEL,
                Stroke::new(1.0, LINE),
            ));
        }
        ShaftConnection::Pin => {
            painter.circle(tf.p(o_r), tf.len(rs), SHAFT, Stroke::new(1.0, LINE));
            let n = up.perp();
            painter.line_segment([tf.p(o_r.add(n.scale(rs))), tf.p(o_r.add(n.scale(-rs)))], Stroke::new(2.0, theme::BORDER_HI));
        }
    }

    // Nakładki: O-ring pokrywy i łożysko (współosiowe odpowiednio ze statorem i wałem)
    if view.show_cover_oring {
        let o = &r.cover_orings;
        painter.circle_stroke(tf.p(origin), tf.len(o.id / 2.0 + o.cs / 2.0), Stroke::new(tf.len(o.cs).max(1.0), ORING));
        dashed_circle(&painter, &tf, origin, o.d_row / 2.0, Stroke::new(1.0, theme::INFO));
    }
    if view.show_bearing {
        if let Some(b) = &r.bearings_motor {
            let mid = (b.outer_d + b.d) / 4.0;
            painter.circle_stroke(tf.p(o_r), tf.len(mid), Stroke::new(tf.len((b.outer_d - b.d) / 2.0).max(1.0), BEARING));
        }
        dashed_circle(&painter, &tf, o_r, 0.58 * g.d_ext / 2.0, Stroke::new(1.0, theme::STEEL));
    }

    // Strzałka kierunku obrotu
    let (a0, sweep) = if view.reverse { (PI - 0.3, -1.2) } else { (0.3, 1.2) };
    let arc: Vec<Pos2> = (0..=24)
        .map(|i| tf.p(o_r.add(V2::polar(r_r * 0.55, a0 + sweep * f64::from(i) / 24.0))))
        .collect();
    if let (Some(&a), Some(&b)) = (arc.get(arc.len() - 2), arc.last()) {
        painter.arrow(a, (b - a) * 4.0, Stroke::new(1.5, TEXT));
    }
    painter.add(Shape::line(arc, Stroke::new(1.5, TEXT)));

    // Opis
    let lines = [
        format!("D_ext {:.1}  D_s {:.2}  D_r {:.2} mm", g.d_ext * 1e3, g.d_s * 1e3, g.d_r * 1e3),
        format!("e {:.2}  h_max {:.2}  g_row {:.1}  r_dno {:.2} mm", g.e * 1e3, g.h_max * 1e3, g.g_row * 1e3, g.r_dno * 1e3),
        format!(
            "wał Ø{:.0} ({})  piasta {:.2} mm{}",
            r.shaft.d * 1e3,
            r.shaft.connection.label(),
            r.rotor_hub.hub_wall * 1e3,
            if collision { "  — KOLIZJA!" } else { "" }
        ),
        format!(
            "między rowkami {:.2} mm{}",
            r.rotor_hub.groove_web * 1e3,
            if r.rotor_hub.web_too_thin { "  — ZA BLISKO!" } else { "" }
        ),
    ];
    for (i, l) in lines.iter().enumerate() {
        painter.text(
            resp.rect.left_top() + Vec2::new(4.0, 4.0 + 15.0 * i as f32),
            Align2::LEFT_TOP,
            l,
            FontId::monospace(11.5),
            if collision && i == 2 { RED } else { TEXT },
        );
    }
    let legend = "■ łopatki  ■ rotor  ┅ zielony/czerwony: min. promień piasty  ┅ żółty: dno rowków";
    painter.text(
        resp.rect.left_bottom() + Vec2::new(4.0, -4.0),
        Align2::LEFT_BOTTOM,
        legend,
        FontId::proportional(10.5),
        theme::TEXT_DIM,
    );
}

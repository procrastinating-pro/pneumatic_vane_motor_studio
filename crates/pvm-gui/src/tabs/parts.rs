//! Zakładka „Dobór części & BOM”.

use egui::{Grid, ScrollArea, Ui};
use pvm_core::parts::bearing::BearingSelection;
use pvm_core::parts::shaft::ShaftSelection;

use super::{State, kv, kv_state, section};
use crate::app::PvmApp;
use crate::fmt;

fn shaft_grid(ui: &mut Ui, id: &str, s: &ShaftSelection, steel: &str) {
    Grid::new(id).num_columns(2).striped(true).show(ui, |ui| {
        kv(ui, "F_r / M_gn", format!("{} / {}", fmt::newton(s.f_r), fmt::torque(s.m_gn)), "F_r ≈ p_rob·D_r·L; M_gn = F_r/2·a_ram");
        kv(ui, "M_skr / M_red", format!("{} / {}", fmt::torque(s.m_skr), fmt::torque(s.m_red)), "wzór 25 (HMH)");
        kv(ui, "σ_dop", format!("{} ({steel})", fmt::mpa(s.sigma_dop)), "R_e/(3.0·1.45)");
        kv(ui, "d_min → dobrano", format!("{} → Ø{:.0} mm", fmt::mm(s.d_min), s.d * 1e3), "wzór 26 + szereg ISO (spec. D18/D19)");
        kv(ui, "Połączenie", s.connection.label(), "spec. D20");
        if let (Some(t), Some(l)) = (s.t_d, s.l_d) {
            kv(ui, "t_D / l_D", format!("{} / {}", fmt::mm(t), fmt::mm(l)), "t_D = 0.15·d; l_D = L − 2 mm");
        }
        if let Some(p) = s.p_doc {
            kv_state(ui, "p_doc,max", fmt::mpa(p), if p <= 18e6 { State::Ok } else { State::Bad }, "wzór 27, ≤ 18 MPa");
        }
    });
}

fn bearing_row(ui: &mut Ui, role: &str, b: Option<&BearingSelection>) {
    ui.label(role);
    match b {
        Some(b) => {
            ui.monospace(&b.designation);
            ui.monospace(format!("{:.0}×{:.0}×{:.1}", b.d * 1e3, b.outer_d * 1e3, b.width * 1e3));
            ui.monospace(format!("{:.2} kN", b.c_dyn * 1e-3));
            ui.monospace(format!("{:.0}", b.n_max_rpm));
            ui.monospace(fmt::opt(b.l10h, |h| format!("{h:.0} h")));
            ui.monospace(format!("{}", b.qty));
        }
        None => {
            ui.monospace("—");
            for _ in 0..5 {
                ui.label("");
            }
        }
    }
    ui.end_row();
}

pub fn show(ui: &mut Ui, app: &mut PvmApp) {
    let Some(r) = app.shown_report().cloned() else {
        ui.label("Brak poprawnego projektu.");
        return;
    };
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        ui.columns(2, |cols| {
            let ui = &mut cols[0];
            section(ui, "Wał silnika (wzory 25–27)");
            shaft_grid(ui, "shaft_motor", &r.shaft, r.input.shaft.steel.name());
            if let Some(o) = &r.output_shaft {
                section(ui, "Wał wyjściowy przekładni");
                shaft_grid(ui, "shaft_out", o, r.input.shaft.steel.name());
            }

            let ui = &mut cols[1];
            section(ui, "Uszczelnienia (wzór 29, spec. D25–D28)");
            let o = &r.cover_orings;
            Grid::new("seals").num_columns(2).striped(true).show(ui, |ui| {
                kv(ui, "O-ring pokrywy", format!("2 × {:.1} × {:.1} mm {}", o.id * 1e3, o.cs * 1e3, o.material.label()), "");
                kv(ui, "Rowek h × b", format!("{} × {}", fmt::mm(o.groove.depth), fmt::mm(o.groove.width)), "0.78·CS × 1.35·CS");
                kv(ui, "d_row (dno rowka na czopie)", fmt::mm(o.d_row), "d_row = D_s − 2·h_row");
                kv_state(ui, "Naciąg", fmt::pct(o.stretch), if (0.02..=0.06).contains(&o.stretch) { State::Ok } else { State::Warn }, "2–6 %");
                match &r.shaft_seal {
                    Some(s) => {
                        kv(ui, "Uszczelnienie wału", format!("{} {}", s.kind.label(), s.material.label()), "spec. D27");
                        kv(ui, "v_shaft (n_opt / n₀)", format!("{} / {}", fmt::ms(s.v_shaft_opt), fmt::ms(s.v_shaft_n0)), "");
                        if let Some(gr) = s.groove {
                            kv(ui, "Rowek dynamiczny h × b", format!("{} × {}", fmt::mm(gr.depth), fmt::mm(gr.width)), "0.90·CS × 1.20·CS");
                        }
                    }
                    None => kv_state(ui, "Uszczelnienie wału", "brak w katalogu", State::Bad, ""),
                }
            });
        });

        section(ui, "Łożyska (wzór 28: D ≤ 0.58·D_ext, n_max ≥ 1.3·n₀, L10h ≥ 2000 h)");
        Grid::new("bearings").num_columns(7).striped(true).show(ui, |ui| {
            for h in ["Rola", "Oznaczenie", "d×D×B [mm]", "C", "n_max", "L10h", "szt."] {
                ui.strong(h);
            }
            ui.end_row();
            bearing_row(ui, "Wał silnika (-ZZ)", r.bearings_motor.as_ref());
            if r.gearbox.is_some() {
                bearing_row(ui, "Wyjście (-2RS)", r.bearings_output.as_ref());
                let mounts = r.planet_mounts();
                let multi = mounts.len() > 1;
                for (k, m) in mounts.iter().enumerate() {
                    let role = if multi { format!("Satelity st. {} (HK)", k + 1) } else { "Satelity (HK)".into() };
                    match (&m.bearing, &m.bearing_rejected, m.wall) {
                        (None, Some(b), Some(w)) => {
                            ui.label(role);
                            ui.colored_label(
                                crate::theme::AMBER,
                                format!(
                                    "bez łożyska — {} nie mieści się (ścianka {} < 1.2 mm), sworzeń Ø{:.0}",
                                    b.designation,
                                    fmt::mm(w),
                                    m.pin_d * 1e3
                                ),
                            );
                            ui.end_row();
                        }
                        _ => bearing_row(ui, &role, m.bearing.as_ref()),
                    }
                }
            }
        });
        ui.weak(format!("Gabaryt gniazda: D ≤ {}", fmt::mm(0.58 * r.geometry.d_ext)));

        if let Some(v) = &r.valve {
            section(ui, "Zawór LEWO–STOP–PRAWO i gniazdo szybkozłączki [ZAŁ.]");
            Grid::new("valve").num_columns(3).striped(true).show(ui, |ui| {
                let t = &v.port;
                let form = if t.form == pvm_core::parts::valve::ThreadForm::Bspp { "BSPP 55°" } else { "metryczny 60°" };
                kv(ui, "Gniazdo", format!("{} {}{}", t.size.label(), form, if v.auto { " (AUTO)" } else { " (wymuszone)" }), "najmniejsze z v ≤ 25 m/s");
                kv(ui, "Pobór przy n_opt", format!("{:.1} l/min FAD · {:.3} l/s rzeczywiste", v.q_max_fad * 6e4, v.q_max_actual * 1e3), "wzory 6, 18: Q/Π");
                let st = if v.v_port > pvm_core::parts::valve::V_PORT_MAX {
                    State::Bad
                } else if v.v_port > pvm_core::parts::valve::V_PORT_DESIGN {
                    State::Warn
                } else {
                    State::Ok
                };
                kv_state(ui, "Prędkość w przelocie", format!("{:.1} m/s (Ø{:.1} mm)", v.v_port, t.bore * 1e3), st, "≤ 25 m/s, > 30 dławi");
                kv(ui, "Gwint D × P / D₁ / długość / kierunek", format!("{} × {} / {} / {} / {}", fmt::mm(t.d_major), fmt::mm(t.pitch), fmt::mm(v.thread_minor), fmt::mm(t.depth), v.thread_hand.label()), "ISO 261 / ISO 228-1");
                kv(ui, "Luz / faza 45° / ścianka bossu", format!("{} / {} / {}", fmt::mm(v.thread_clearance), fmt::mm(v.chamfer), fmt::mm(v.boss_wall)), "druk 3D");
                kv(ui, "Suwak / kanały", format!("Ø{:.2} / Ø{:.1} mm, port ±{:.1}°", v.spool_d * 1e3, v.channel_d * 1e3, v.port_half_angle_deg), "pole kanałów ≥ przelot");
                kv(ui, "Kieszeń P→A/B", format!("{} × {} ({:.1} mm²)", fmt::mm(v.pocket_h), fmt::mm(v.pocket_depth), v.pocket_area * 1e6), "strop sfazowany 45°");
                kv(ui, "O-ringi suwaka / czołowe", format!("2 × {:.0}×{:.1} / 2 × {:.0}×{:.1} mm", v.spool_oring.id * 1e3, v.spool_oring.cs * 1e3, v.face_oring.id * 1e3, v.face_oring.cs * 1e3), "naciąg suwaka 4 %");
            });
        }

        section(ui, "BOM — części znormalizowane");
        Grid::new("bom").num_columns(4).striped(true).show(ui, |ui| {
            for h in ["Pozycja", "Specyfikacja", "Ilość", "Źródło"] {
                ui.label(egui::RichText::new(h).strong().color(crate::theme::AMBER));
            }
            ui.end_row();
            for it in pvm_core::report::bom(&r) {
                ui.label(it.position);
                ui.monospace(it.spec);
                ui.monospace(it.qty.to_string());
                ui.label(egui::RichText::new(it.source).small().color(crate::theme::TEXT_DIM));
                ui.end_row();
            }
        });
        ui.horizontal(|ui| {
            if ui.button("Eksport BOM (CSV)…").clicked() {
                app.request(crate::app::Action::Export(crate::export::ReportKind::BomCsv));
            }
            if ui.button("Pełny raport (Markdown)…").clicked() {
                app.request(crate::app::Action::Export(crate::export::ReportKind::Markdown));
            }
        });
    });
}

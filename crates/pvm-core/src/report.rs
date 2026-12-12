//! Raporty tekstowe projektu: BOM, Markdown i CSV.
//!
//! Funkcje są czyste (raport → `String`). Zapis do pliku robi warstwa GUI/CLI.
//! Liczby w raportach podawane są w jednostkach warsztatowych (mm, bar, l/min, N·m).

use std::fmt::Write as _;

use crate::design::DesignReport;
use crate::diagnostics::Severity;
use crate::parts::bearing::PLANET_WALL_MIN;
use crate::physics::flow::{FlowRegime, SpeedLimit};

/// Pozycja listy materiałowej (części kupowane i wał).
#[derive(Debug, Clone, PartialEq)]
pub struct BomItem {
    pub position: String,
    pub spec: String,
    pub qty: u32,
    /// Skąd wynika dobór (wzór / rozstrzygnięcie).
    pub source: &'static str,
}

/// [ZAŁ.] Luz satelity na sworzniu bez łożyska (średnicowo, `planet_bore` w pvm_motor.scad) [m].
const PLANET_PIN_CLEARANCE: f64 = 0.15e-3;

/// Lista materiałowa części znormalizowanych i kupowanych.
pub fn bom(r: &DesignReport) -> Vec<BomItem> {
    let mut v = Vec::new();
    v.push(BomItem {
        position: "Wał silnika".into(),
        spec: format!(
            "Ø{:.0} mm h6, {} — {}",
            r.shaft.d * 1e3,
            r.input.shaft.steel.name(),
            r.shaft.connection.label()
        ),
        qty: 1,
        source: "wzory 25–27, D18, D20",
    });
    if let Some(o) = &r.output_shaft {
        v.push(BomItem {
            position: "Wał wyjściowy".into(),
            spec: format!("Ø{:.0} mm h6 — {}", o.d * 1e3, o.connection.label()),
            qty: 1,
            source: "wzory 25–26, D19",
        });
    }
    let bearing_spec = |b: &crate::parts::bearing::BearingSelection| {
        format!("{} ({:.0}×{:.0}×{:.1} mm)", b.designation, b.d * 1e3, b.outer_d * 1e3, b.width * 1e3)
    };
    for (role, b) in [("Łożysko wału silnika", &r.bearings_motor), ("Łożysko wyjścia", &r.bearings_output)] {
        if let Some(b) = b {
            v.push(BomItem { position: role.into(), spec: bearing_spec(b), qty: b.qty, source: "wzór 28" });
        }
    }
    // Satelity: łożysko + sworzeń pod jego otwór albo sam sworzeń (decyzja jak w CAD, planet_mounts).
    let mounts = r.planet_mounts();
    let multi = mounts.len() > 1;
    for (k, m) in mounts.iter().enumerate() {
        let st = if multi { format!(" — stopień {}", k + 1) } else { String::new() };
        let pin = format!("Ø{:.0} × {:.1} mm, stal (kołek walcowy ISO 8734 m6, przyciąć)", m.pin_d * 1e3, m.pin_len * 1e3);
        if let Some(b) = &m.bearing {
            v.push(BomItem {
                position: format!("Łożysko satelity{st}"),
                spec: bearing_spec(b),
                qty: b.qty,
                source: "wzór 28, D24",
            });
            v.push(BomItem {
                position: format!("Sworzeń satelity{st}"),
                spec: format!("{pin} — wcisk w jarzmo, bieżnia {} (d = {:.0} mm)", b.designation, b.d * 1e3),
                qty: m.qty,
                source: "[ZAŁ.] CAD: wcisk ≥ 1.5·d",
            });
        } else {
            let why = match (&m.bearing_rejected, m.wall) {
                (Some(b), Some(w)) => format!("; {} odrzucone — ścianka satelity {:.2} mm < {:.1} mm", b.designation, w * 1e3, PLANET_WALL_MIN * 1e3),
                _ => "; brak łożyska w katalogu".into(),
            };
            v.push(BomItem {
                position: format!("Sworzeń satelity{st}"),
                spec: format!("{pin} — wcisk w jarzmo, satelita bez łożyska (otwór Ø{:.2} mm){why}", (m.pin_d + PLANET_PIN_CLEARANCE) * 1e3),
                qty: m.qty,
                source: "[ZAŁ.] CAD: wcisk ≥ 1.5·d, D24",
            });
        }
    }
    let o = &r.cover_orings;
    v.push(BomItem {
        position: "O-ring pokrywy".into(),
        spec: format!("{:.1} × {:.1} mm {}", o.id * 1e3, o.cs * 1e3, o.material.label()),
        qty: o.qty,
        source: "wzór 29, D25–D26",
    });
    if let Some(s) = &r.shaft_seal {
        v.push(BomItem {
            position: "Uszczelnienie wału".into(),
            spec: format!("{} {}", s.kind.label(), s.material.label()),
            qty: 1,
            source: "D27",
        });
    }
    if let Some(vd) = &r.valve {
        let t = &vd.port;
        v.push(BomItem {
            position: "Szybkozłączka zasilania".into(),
            spec: format!(
                "wtykowa prosta {} (gwint walcowy, uszczelka czołowa) — wąż Ø{:.0} mm, przelot ≥ Ø{:.1} mm",
                t.size.label(),
                t.tube_od * 1e3,
                t.bore * 1e3
            ),
            qty: 1,
            source: "[ZAŁ.] zawór: v_port ≤ 25 m/s",
        });
        let o = &vd.spool_oring;
        v.push(BomItem {
            position: "O-ring suwaka zaworu".into(),
            spec: format!("{:.0} × {:.1} mm NBR 70 (rowek dynamiczny, naciąg {:.1} %)", o.id * 1e3, o.cs * 1e3, o.stretch * 100.0),
            qty: o.qty,
            source: "[ZAŁ.] zawór, rowek jak D27",
        });
        let f = &vd.face_oring;
        v.push(BomItem {
            position: "O-ring czołowy kanałów A/B".into(),
            spec: format!("{:.0} × {:.1} mm NBR 70 (styk stator–pokrywa)", f.id * 1e3, f.cs * 1e3),
            qty: f.qty,
            source: "[ZAŁ.] zawór, rowek jak D25",
        });
        v.push(BomItem {
            position: "Kołek ustalający suwak".into(),
            spec: format!("Ø{:.0} × {:.0} mm, stal (kołek walcowy ISO 8734)", vd.pin_d * 1e3, vd.pin_len * 1e3),
            qty: 1,
            source: "[ZAŁ.] zawór",
        });
    }
    v.push(BomItem {
        position: "Sprężynki pod łopatki".into(),
        spec: "drut nierdzewny Ø0.25–0.30 mm, D_spr 1.5–2.0 mm".into(),
        qty: 2 * u32::from(r.geometry.z),
        source: "rozdz. 5, przyczyna porażki nr 2",
    });
    v
}

// ------------------------------------------------------------------ CSV

/// Pole CSV: separator `;` (Excel w polskiej lokalizacji), cudzysłowy przy potrzebie.
fn csv_field(s: &str) -> String {
    if s.contains([';', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn csv_line(fields: &[&str]) -> String {
    let mut line = fields.iter().map(|f| csv_field(f)).collect::<Vec<_>>().join(";");
    line.push_str("\r\n");
    line
}

/// BOM jako CSV (`;`, CRLF, UTF-8 z BOM dla Excela).
pub fn bom_csv(r: &DesignReport) -> String {
    let mut out = String::from("\u{feff}");
    out.push_str(&csv_line(&["Lp", "Pozycja", "Specyfikacja", "Ilość", "Źródło"]));
    for (i, it) in bom(r).iter().enumerate() {
        out.push_str(&csv_line(&[
            &(i + 1).to_string(),
            &it.position,
            &it.spec,
            &it.qty.to_string(),
            it.source,
        ]));
    }
    out
}

/// Tabela DFM jako CSV.
pub fn dfm_csv(r: &DesignReport) -> String {
    let mut out = String::from("\u{feff}");
    out.push_str(&csv_line(&[
        "Element",
        "Drukarka",
        "Materiał 1.",
        "Materiał 2.",
        "Orientacja / parametry",
        "Luzy i pasowania",
    ]));
    for row in &r.dfm.rows {
        out.push_str(&csv_line(&[
            &row.element,
            &row.printer,
            &row.material_primary,
            &row.material_alternative,
            &row.orientation,
            &row.fits,
        ]));
    }
    out
}

// ------------------------------------------------------------------ Markdown

fn mm(x: f64) -> String {
    format!("{:.2} mm", x * 1e3)
}
fn bar(x: f64) -> String {
    format!("{:.2} bar", x * 1e-5)
}
fn torque(x: f64) -> String {
    if x.abs() < 1.0 {
        format!("{:.1} mNm", x * 1e3)
    } else {
        format!("{x:.3} Nm")
    }
}
fn md_cell(s: &str) -> String {
    s.replace('|', "\\|").replace('\n', "<br>")
}

struct Md(String);

impl Md {
    fn h(&mut self, level: usize, t: &str) {
        let _ = writeln!(self.0, "\n{} {t}\n", "#".repeat(level));
    }
    fn p(&mut self, t: &str) {
        let _ = writeln!(self.0, "{t}");
    }
    fn table(&mut self, head: &[&str], rows: &[Vec<String>]) {
        let _ = writeln!(self.0, "| {} |", head.join(" | "));
        let _ = writeln!(self.0, "|{}", "---|".repeat(head.len()));
        for r in rows {
            let cells: Vec<String> = r.iter().map(|c| md_cell(c)).collect();
            let _ = writeln!(self.0, "| {} |", cells.join(" | "));
        }
    }
    fn kv(&mut self, rows: &[(&str, String, &str)]) {
        let rows: Vec<Vec<String>> = rows
            .iter()
            .map(|(k, v, s)| vec![(*k).to_string(), v.clone(), (*s).to_string()])
            .collect();
        self.table(&["Wielkość", "Wartość", "Źródło"], &rows);
    }
}

/// Pełny raport projektu w Markdown (wyniki, części, DFM, diagnostyka).
pub fn markdown(r: &DesignReport) -> String {
    let mut m = Md(String::new());
    let g = &r.geometry;
    let s = &r.supply;
    let f = &s.flow;

    m.p(&format!("# Raport projektu — {}", r.input.name));
    m.p("");
    m.p(&format!(
        "Pneumatic Vane Motor Studio {} · klasa {} · źródło wzorów: `zwiad.pdf`",
        env!("CARGO_PKG_VERSION"),
        r.size_class.label()
    ));
    let crit = r.diagnostics.iter().filter(|d| d.severity == Severity::CriticalError).count();
    let warn = r.diagnostics.iter().filter(|d| d.severity == Severity::Warning).count();
    m.p("");
    m.p(&format!(
        "**Status:** {} — błędy krytyczne: {crit}, ostrzeżenia: {warn}",
        if crit == 0 { "projekt wykonalny" } else { "PROJEKT NIEWYKONALNY" }
    ));

    m.h(2, "Geometria (ścieżka B, wzory 7–11)");
    m.kv(&[
        ("D_ext", mm(g.d_ext), ""),
        ("t_wall (Barlow / t_min)", format!("{} ({} / {})", mm(g.t_wall), mm(g.t_barlow), mm(g.t_min_tech)), "wzór 7"),
        ("D_s / D_r", format!("{} / {}", mm(g.d_s), mm(g.d_r)), "wzór 8"),
        ("e / h_max", format!("{} / {}", mm(g.e), mm(g.h_max)), "wzór 9"),
        ("z / b_v / α_v", format!("{} / {} / {:.1}°", g.z, mm(g.b_v), g.alpha_v.to_degrees()), ""),
        ("g_row / r_dno", format!("{} / {}", mm(g.g_row), mm(g.r_dno)), "wzór 10 (D8, D9)"),
        ("Piasta rotora", format!("{} (min {})", mm(r.rotor_hub.hub_wall), mm(r.rotor_hub.t_hub_min)), "wzór 10"),
        ("L", mm(g.length), "wzór 11"),
        ("V_g", format!("{:.3} cm³/obr", g.v_g * 1e6), "wzór 11"),
        ("d_in", mm(g.d_in), "D10"),
    ]);

    m.h(2, "Zasilanie i przepływ (ścieżka C)");
    m.kv(&[
        ("p_komp → p_rob", format!("{} → {}", bar(r.input.supply.p_komp), bar(s.p_rob)), "wzory 18–21"),
        ("Δp węża", bar(s.hose.delta_p), "wzór 20"),
        ("Q_air (FAD)", format!("{:.1} l/min", s.q_air * 60_000.0), "wzór 6"),
        ("v w wężu / Re", format!("{:.2} m/s / {:.0}", s.hose.velocity, s.hose.re), "wzór 19"),
        (
            "Reżim dolotu",
            match f.regime {
                FlowRegime::Choked => format!("krytyczny Φ = {:.4}", f.flow_factor),
                FlowRegime::Subcritical { beta } => format!("podkrytyczny β = {beta:.3}, Ψ = {:.4}", f.flow_factor),
            },
            "wzór 15",
        ),
        (
            "n₀ / n_opt",
            format!(
                "{:.0} / {:.0} obr/min ({})",
                f.n0_rpm,
                f.n_opt_rpm,
                match f.limit {
                    SpeedLimit::TipSpeed => "ogranicza v_tip",
                    SpeedLimit::InletFlow => "ogranicza dolot",
                }
            ),
            "wzory 14–15",
        ),
        ("Iteracje pętli", format!("{}{}", s.iterations, if s.converged { "" } else { " (brak zbieżności)" }), "D11"),
    ]);

    m.h(2, "Osiągi");
    match r.performance {
        Some(p) => {
            m.kv(&[
                ("M_stall", torque(p.m_stall), "wzór 12"),
                ("M_start / M_rob", format!("{} / {}", torque(p.m_start), torque(p.m_rob)), "wzór 13"),
                ("P_max przy n_opt", format!("{:.1} W", p.p_max), "wzór 16"),
            ]);
            if let Ok(sweep) = r.pressure_sweep(2e5, 8e5, 7) {
                m.p("");
                m.p("Wrażliwość na ciśnienie (wzory 22–24):");
                m.p("");
                let rows: Vec<Vec<String>> = sweep
                    .iter()
                    .map(|sp| {
                        vec![
                            bar(sp.p),
                            torque(sp.m_stall),
                            torque(sp.m_rob),
                            format!("{:.0}", sp.n0_rpm),
                            if sp.runs { format!("{:.1} W", sp.p_max) } else { "nie rusza".into() },
                        ]
                    })
                    .collect();
                m.table(&["p_rob", "M_stall", "M_rob", "n₀ [obr/min]", "P_max"], &rows);
            }
        }
        None => m.p("**Silnik nie ruszy: p_rob ≤ p_th.**"),
    }

    if let Some(train) = &r.gearbox {
        let n = train.stages.len();
        m.h(2, &format!("Przekładnia planetarna — {n} {} (wzór 17)", if n == 1 { "stopień" } else { "stopnie" }));
        m.kv(&[
            ("Przełożenie całkowite i", format!("{:.3}", train.ratio), "Π i_k"),
            ("Sprawność całkowita η", format!("{:.3}", train.eta_g), "Π η_k"),
            ("n_out / M_out,rob", format!("{:.0} obr/min / {}", train.n_out_rpm, train.m_out_rob.map_or("—".into(), torque)), ""),
        ]);
        let rows: Vec<Vec<String>> = train
            .stages
            .iter()
            .zip(r.input.gear_stages())
            .enumerate()
            .map(|(k, (gr, spec))| {
                vec![
                    (k + 1).to_string(),
                    format!("{:.2} mm", spec.module * 1e3),
                    format!("{}/{}/{}", spec.z_s, spec.z_p, spec.z_r),
                    spec.n_p.to_string(),
                    format!("{:.3}", gr.ratio),
                    format!("{} / {} / {}", ok(gr.coaxial_ok), ok(gr.assembly_ok), ok(gr.neighbour_ok)),
                    format!("{} ({})", mm(gr.t_rim), mm(gr.t_rim_min)),
                    format!("{} / {:.1} MPa", gr.sigma_stall.map_or("—".into(), |x| format!("{:.1} MPa", x * 1e-6)), gr.sigma_dop * 1e-6),
                ]
            })
            .collect();
        m.table(&["Stopień", "m", "z_s/z_p/z_r", "N_p", "i", "współos. / montaż / sąsiedztwo", "t_rim (min)", "σ_F,stall / σ_dop"], &rows);
        if let Some(gr) = train.stages.first() {
            m.kv(&[("Piasta koła słonecznego (1. stopień)", mm(gr.sun_hub_wall), "D15")]);
        }
    }

    if let Some(vd) = &r.valve {
        let t = &vd.port;
        m.h(2, "Zawór LEWO–STOP–PRAWO i gniazdo szybkozłączki [ZAŁ.]");
        m.kv(&[
            ("Gniazdo", format!("{} ({}){}", t.size.label(), if t.form == crate::parts::valve::ThreadForm::Bspp { "BSPP 55°" } else { "metryczny 60°" }, if vd.auto { ", dobór AUTO" } else { ", wymuszone" }), "v_port ≤ 25 m/s"),
            ("Q_air przy n_opt (FAD / rzeczywiste)", format!("{:.1} l/min / {:.3} l/s", vd.q_max_fad * 6e4, vd.q_max_actual * 1e3), "wzory 6, 18"),
            ("Prędkość w przelocie", format!("{:.1} m/s (przelot Ø{:.1} mm)", vd.v_port, t.bore * 1e3), "Q_rzecz / (π·d²/4)"),
            ("Gwint D × P, D₁, długość, kierunek", format!("{} × {} , {}, {}, {}", mm(t.d_major), mm(t.pitch), mm(vd.thread_minor), mm(t.depth), vd.thread_hand.label()), "ISO 261 / ISO 228-1"),
            ("Luz gwintu / faza 45° / ścianka bossu", format!("{} / {} / {}", mm(vd.thread_clearance), mm(vd.chamfer), mm(vd.boss_wall)), "druk 3D"),
            ("Kanały zaworu, suwak", format!("Ø{:.1} mm, suwak Ø{:.2} mm, port ±{:.1}°", vd.channel_d * 1e3, vd.spool_d * 1e3, vd.port_half_angle_deg), "pole ≥ przelot"),
            ("Kieszeń P→A/B", format!("{} × {} (pole {:.1} mm² ≥ {:.1} mm²)", mm(vd.pocket_h), mm(vd.pocket_depth), vd.pocket_area * 1e6, std::f64::consts::PI * vd.channel_d.powi(2) / 4.0 * 1e6), ""),
            ("O-ringi suwaka / czołowe", format!("2 × {:.0}×{:.1} / 2 × {:.0}×{:.1} mm", vd.spool_oring.id * 1e3, vd.spool_oring.cs * 1e3, vd.face_oring.id * 1e3, vd.face_oring.cs * 1e3), ""),
        ]);
    }

    m.h(2, "Części");
    m.kv(&[
        ("Wał silnika", format!("Ø{:.0} mm, d_min {} — {}", r.shaft.d * 1e3, mm(r.shaft.d_min), r.shaft.connection.label()), "wzory 25–27"),
        ("p_doc (D-shaft)", r.shaft.p_doc.map_or("—".into(), |p| format!("{:.1} MPa", p * 1e-6)), "wzór 27"),
        (
            "Łożyska silnika",
            r.bearings_motor.as_ref().map_or("brak w katalogu".into(), |b| {
                format!("{} × {}, L10h {}", b.qty, b.designation, b.l10h.map_or("—".into(), |h| format!("{h:.0} h")))
            }),
            "wzór 28",
        ),
        ("d_row / naciąg O-ringu", format!("{} / {:.1} %", mm(r.cover_orings.d_row), r.cover_orings.stretch * 100.0), "wzór 29"),
    ]);

    m.h(3, "BOM");
    let rows: Vec<Vec<String>> = bom(r)
        .into_iter()
        .enumerate()
        .map(|(i, it)| vec![(i + 1).to_string(), it.position, it.spec, it.qty.to_string(), it.source.into()])
        .collect();
    m.table(&["Lp", "Pozycja", "Specyfikacja", "Ilość", "Źródło"], &rows);

    m.h(2, "DFM — H2D vs Saturn 4 Ultra");
    let d = &r.dfm.dimensions;
    m.kv(&[
        ("Otwór tulei statora (CAD)", mm(d.stator_bore_cad), "mSLA"),
        ("Gniazdo łożyska (CAD)", d.bearing_seat_cad.map_or("—".into(), mm), "FDM"),
        ("Luz osiowy Δ_ax", format!("{} ÷ {}", mm(d.axial_clearance.0), mm(d.axial_clearance.1)), ""),
        ("Rowek łopatki (CAD) / długość łopatki", format!("{} / {}", mm(d.vane_slot_width_cad), mm(d.vane_length)), ""),
        ("Czop pokrywy H2D / Saturn", format!("{} / {}", mm(d.cover_spigot_h2d), mm(d.cover_spigot_saturn)), "D29 ❓"),
    ]);
    m.p("");
    let rows: Vec<Vec<String>> = r
        .dfm
        .rows
        .iter()
        .map(|row| {
            vec![
                row.element.clone(),
                row.printer.clone(),
                format!("1. {}\n2. {}", row.material_primary, row.material_alternative),
                row.orientation.clone(),
                row.fits.clone(),
            ]
        })
        .collect();
    m.table(&["Element", "Drukarka", "Materiał", "Orientacja", "Luzy i pasowania"], &rows);
    m.h(3, "Lista kontrolna");
    for (i, c) in r.dfm.checklist.iter().enumerate() {
        m.p(&format!("{}. {c}", i + 1));
    }

    m.h(2, "Diagnostyka");
    if r.diagnostics.is_empty() {
        m.p("Brak komunikatów.");
    } else {
        let mut list: Vec<_> = r.diagnostics.iter().collect();
        list.sort_by_key(|d| std::cmp::Reverse(d.severity));
        let rows: Vec<Vec<String>> = list
            .iter()
            .map(|d| {
                vec![
                    match d.severity {
                        Severity::CriticalError => "BŁĄD".into(),
                        Severity::Warning => "UWAGA".into(),
                        Severity::Info => "INFO".into(),
                    },
                    format!("{:?}", d.code),
                    d.message.clone(),
                    d.source.clone(),
                ]
            })
            .collect();
        m.table(&["Poziom", "Kod", "Komunikat", "Źródło"], &rows);
    }
    m.0
}

fn ok(b: bool) -> &'static str {
    if b { "OK" } else { "NIE" }
}

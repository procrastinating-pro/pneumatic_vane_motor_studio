//! `pvm-cad` — liczy projekt w `pvm-core` (ścieżka B + dobory) i zapisuje
//! parametry geometrii w milimetrach jako plik OpenSCAD (`params.scad`).
//!
//! Użycie: `pvm-cad <micro|standard|heavy|projekt.json> <plik_wyjściowy.scad>`
//!         `pvm-cad <preset> <projekt.json>` — zapis presetu jako pliku projektu GUI.
//!
//! Wszystkie liczby pochodzą z raportu `pvm-core`; ten program niczego nie liczy
//! poza konwersją SI → mm. Założenia konstrukcyjne (kołnierze, czopy, grubości
//! pokryw) są w `cad/pvm_motor.scad` i są tam opisane jako założenia.

use std::fmt::Write as _;
use std::process::ExitCode;

use pvm_core::parts::sealing::ShaftSealKind;
use pvm_core::parts::shaft::ShaftConnection;
use pvm_core::gear_profile::{center_distance, external_profile, internal_hole_profile, mesh_phases};
use pvm_core::input::PlanetarySpec;
use pvm_core::{DesignInput, DesignReport, Preset, Severity, design};

fn mm(x: f64) -> f64 {
    x * 1e3
}

struct Out(String);

fn poly_mm(p: &[[f64; 2]]) -> String {
    let pts: Vec<String> = p.iter().map(|q| format!("[{:.4},{:.4}]", q[0] * 1e3, q[1] * 1e3)).collect();
    format!("[{}]", pts.join(","))
}

fn list(v: &[f64]) -> String {
    let s: Vec<String> = v.iter().map(|x| format!("{x:.5}")).collect();
    format!("[{}]", s.join(","))
}

/// Parametry przekładni (listy, element k = stopień k+1): zarysy ewolwentowe z fazą
/// zazębienia, łożyska satelitów, wał i łożyska wyjścia.
fn gearbox_params(o: &mut Out, r: &DesignReport, flank_offset: f64, seat_corr: f64) -> Result<(), String> {
    o.line("");
    o.line("// --- Przekładnia planetarna (wzór 17, zarys ewolwentowy 20°), listy: [stopień 1, stopień 2, …] ---");
    let stages = r.input.gear_stages();
    let Some(train) = r.gearbox.as_ref().filter(|_| !stages.is_empty()) else {
        o.int("has_gearbox", 0, "brak przekładni");
        o.int("g_n", 0, "liczba stopni");
        // Wartości zastępcze — model nie używa ich, gdy has_gearbox = 0.
        for name in ["g_flank", "g_ratio", "out_d", "out_t_D", "out_key_b", "out_key_h", "out_key_t2",
                     "out_bearing_D", "out_bearing_B", "out_bearing_seat"] {
            o.num(name, 0.0, "—");
        }
        for name in ["gm", "gz_s", "gz_p", "gz_r", "gn_p", "gb_w", "g_a", "g_d_fp", "g_d_fr", "g_ratios",
                     "g_carrier_deg", "g_planet_deg", "g_sun_profile", "g_planet_profile", "g_ring_hole",
                     "planet_bearing_name", "planet_pin_d", "planet_bearing_D", "planet_bearing_B"] {
            o.line(&format!("{name} = [];"));
        }
        for name in ["out_conn", "out_bearing_name"] {
            o.text(name, "", "—");
        }
        return Ok(());
    };
    let n = stages.len();
    o.int("has_gearbox", 1, "wieńce nieruchome, wyjście z jarzma ostatniego stopnia");
    o.int("g_n", n as i64, "liczba stopni");
    let ints = |f: &dyn Fn(&PlanetarySpec) -> u16| {
        format!("[{}]", stages.iter().map(|s| f(s).to_string()).collect::<Vec<_>>().join(","))
    };
    let mms = |v: Vec<f64>| list(&v.into_iter().map(mm).collect::<Vec<_>>());
    o.line(&format!("gm = {}; // moduł", mms(stages.iter().map(|s| s.module).collect())));
    o.line(&format!("gz_s = {}; // zęby słonecznego", ints(&|s| s.z_s)));
    o.line(&format!("gz_p = {}; // zęby satelity", ints(&|s| s.z_p)));
    o.line(&format!("gz_r = {}; // zęby wieńca", ints(&|s| s.z_r)));
    o.line(&format!("gn_p = {}; // liczba satelitów", ints(&|s| u16::from(s.n_p))));
    o.line(&format!("gb_w = {}; // szerokość kół", mms(stages.iter().map(|s| s.b_w).collect())));
    o.line(&format!("g_a = {}; // rozstaw osi a = m(z_s+z_p)/2", mms(stages.iter().map(|s| center_distance(s)).collect())));
    o.line(&format!("g_d_fp = {}; // średnica stóp satelity", mms(train.stages.iter().map(|g| g.d_fp).collect())));
    o.line(&format!("g_d_fr = {}; // średnica stóp wieńca", mms(train.stages.iter().map(|g| g.d_fr).collect())));
    o.line(&format!("g_ratios = {}; // przełożenia stopni", list(&train.stages.iter().map(|g| g.ratio).collect::<Vec<_>>())));
    o.num("g_ratio", train.ratio, "przełożenie całkowite");
    o.num("g_flank", mm(flank_offset), "offset boku zęba (DFM, ujemny = luz)");

    let deg = |v: &[f64]| list(&v.iter().map(|x| x.to_degrees()).collect::<Vec<_>>());
    let (mut carrier, mut planet, mut sun, mut pl, mut ring) = (vec![], vec![], vec![], vec![], vec![]);
    for (k, spec) in stages.iter().enumerate() {
        let ph = mesh_phases(spec, 0.0, std::f64::consts::FRAC_PI_2);
        if ph.ring_mismatch > 1e-6 {
            eprintln!("UWAGA — stopień {}: warunek montażowy niespełniony, satelity nie zazębią się jednocześnie z wieńcem", k + 1);
        }
        carrier.push(deg(&ph.carrier));
        planet.push(deg(&ph.planets));
        sun.push(poly_mm(&external_profile(spec.module, spec.z_s, 0.0)));
        pl.push(poly_mm(&external_profile(spec.module, spec.z_p, 0.0)));
        ring.push(poly_mm(&internal_hole_profile(spec.module, spec.z_r, ph.ring_gap)));
    }
    o.line(&format!("g_carrier_deg = [{}]; // kąty osi satelitów", carrier.join(",")));
    o.line(&format!("g_planet_deg = [{}]; // obrót satelitów do zazębienia", planet.join(",")));
    o.line(&format!("g_sun_profile = [{}];", sun.join(",")));
    o.line(&format!("g_planet_profile = [{}];", pl.join(",")));
    o.line(&format!("g_ring_hole = [{}];", ring.join(",")));

    let out = r.output_shaft.as_ref().ok_or("brak doboru wału wyjściowego")?;
    o.num("out_d", mm(out.d), "wał wyjściowy (D19)");
    let (oc, ot, kb, kh, kt2) = match out.connection {
        ShaftConnection::DFlat => ("dflat", out.t_d.unwrap_or(0.0), 0.0, 0.0, 0.0),
        ShaftConnection::DoubleDFlat => ("ddflat", out.t_d.unwrap_or(0.0), 0.0, 0.0, 0.0),
        ShaftConnection::Key(k) => ("key", 0.0, k.b, k.h, k.t2),
        ShaftConnection::Pin => ("pin", 0.0, 0.0, 0.0, 0.0),
    };
    o.text("out_conn", oc, &out.connection.label());
    o.num("out_t_D", mm(ot), "ścięcie D wału wyjściowego");
    o.num("out_key_b", mm(kb), "wpust wyjścia b");
    o.num("out_key_h", mm(kh), "wpust wyjścia h");
    o.num("out_key_t2", mm(kt2), "wpust wyjścia t2");
    let bo = r.bearings_output.as_ref().ok_or("brak łożyska wyjścia w katalogu")?;
    o.text("out_bearing_name", &bo.designation, "łożyska jarzma");
    o.num("out_bearing_D", mm(bo.outer_d), "");
    o.num("out_bearing_B", mm(bo.width), "");
    o.num("out_bearing_seat", mm(bo.outer_d + seat_corr), "gniazdo (korekta H2D jak dla łożyska silnika)");

    // Satelity: łożysko tylko gdy mieści się w satelicie (pvm-core planet_mounts, spec. D24),
    // inaczej sam sworzeń; [ZAŁ.] Ø3 bez łożyska w katalogu.
    let mounts = r.planet_mounts();
    let bp: Vec<Option<&pvm_core::parts::bearing::BearingSelection>> =
        (0..n).map(|k| mounts.get(k).and_then(|m| m.bearing.as_ref())).collect();
    let names: Vec<String> = bp.iter().map(|b| format!("\"{}\"", b.map_or("", |b| b.designation.as_str()))).collect();
    o.line(&format!("planet_bearing_name = [{}]; // łożysko satelity (\"\" = sworzeń bez łożyska)", names.join(",")));
    o.line(&format!("planet_pin_d = {}; // sworzeń satelity = otwór łożyska z katalogu",
        list(&(0..n).map(|k| mounts.get(k).map_or(3.0, |m| mm(m.pin_d))).collect::<Vec<_>>())));
    o.line(&format!("planet_bearing_D = {};", list(&bp.iter().map(|b| b.map_or(0.0, |b| mm(b.outer_d))).collect::<Vec<_>>())));
    o.line(&format!("planet_bearing_B = {};", list(&bp.iter().map(|b| b.map_or(0.0, |b| mm(b.width))).collect::<Vec<_>>())));
    Ok(())
}

/// [ZAŁ.] Zawór LEWO–STOP–PRAWO i gniazdo szybkozłączki (pvm-core parts::valve).
/// Bez zaworu wszystkie wymiary są zerami, żeby model nie odwoływał się do niezdefiniowanych nazw.
fn valve_params(o: &mut Out, r: &DesignReport) {
    use pvm_core::parts::valve::{ThreadForm, VALVE_TURN_DEG};
    o.line("");
    o.line("// --- [ZAŁ.] Zawór LEWO–STOP–PRAWO + gniazdo szybkozłączki (pvm-core parts::valve) ---");
    let v = r.valve.as_ref();
    o.int("has_valve", i64::from(v.is_some()), "1 = zawór w tylnej pokrywie (silnik dwukierunkowy)");
    let f = |g: &dyn Fn(&pvm_core::parts::valve::ValveDesign) -> f64| v.map_or(0.0, |v| mm(g(v)));
    o.text("port_name", v.map_or("", |v| v.port.size.label()), if v.is_some_and(|v| v.auto) { "dobór AUTO" } else { "wymuszony" });
    o.int("port_bspp", i64::from(v.is_some_and(|v| v.port.form == ThreadForm::Bspp)), "1 = BSPP 55°, 0 = metryczny 60°");
    o.num("th_D", f(&|v| v.port.d_major), "gwint: średnica nominalna D");
    o.num("th_P", f(&|v| v.port.pitch), "gwint: skok P");
    o.num("th_D1", f(&|v| v.thread_minor), "gwint wewnętrzny: D1");
    o.num("th_len", f(&|v| v.port.depth), "długość gwintu w gnieździe");
    o.int("th_lh", i64::from(r.input.valve.thread_hand == pvm_core::input::ThreadHand::Left), "1 = gwint lewy, 0 = prawy");
    o.num("th_clear", f(&|v| v.thread_clearance), "luz promieniowy gwintu drukowanego (suwak w GUI)");
    o.num("th_chamfer", f(&|v| v.chamfer), "fazowanie wejścia 45°");
    o.num("port_wall", f(&|v| v.boss_wall), "ścianka bossu wokół gwintu");
    o.num("port_body_d", f(&|v| v.port.body_d), "obrys korpusu szybkozłączki");
    o.num("v_dc", f(&|v| v.channel_d), "kanały zaworu = przelot szybkozłączki");
    o.num("v_D", f(&|v| v.spool_d), "średnica suwaka (otwór nominalny)");
    o.num("v_pocket_h", f(&|v| v.pocket_h), "kieszeń P→A/B: wysokość osiowa");
    o.num("v_pocket_t", f(&|v| v.pocket_depth), "kieszeń P→A/B: głębokość");
    o.num("v_exh_d", f(&|v| v.exhaust_d), "kanał wydechu w osi suwaka");
    o.num("v_body_r", f(&|v| v.body_r), "promień korpusu zaworu");
    o.num("v_turn", if v.is_some() { VALVE_TURN_DEG } else { 0.0 }, "obrót STOP → PRAWO/LEWO [°]");
    o.num("v_or_id", f(&|v| v.spool_oring.id), "O-ring suwaka: ID");
    o.num("v_or_cs", f(&|v| v.spool_oring.cs), "O-ring suwaka: CS");
    o.num("v_or_h", f(&|v| v.spool_oring.groove.depth), "rowek suwaka: głębokość (od otworu)");
    o.num("v_or_w", f(&|v| v.spool_oring.groove.width), "rowek suwaka: szerokość");
    o.num("f_or_id", f(&|v| v.face_oring.id), "O-ring czołowy A/B: ID");
    o.num("f_or_cs", f(&|v| v.face_oring.cs), "O-ring czołowy A/B: CS");
    o.num("f_or_h", f(&|v| v.face_oring.groove.depth), "rowek czołowy: głębokość");
    o.num("f_or_w", f(&|v| v.face_oring.groove.width), "rowek czołowy: szerokość");
    o.num("v_pin_d", f(&|v| v.pin_d), "kołek ustalający suwak: Ø");
    o.num("v_pin_len", f(&|v| v.pin_len), "kołek ustalający suwak: długość");
}

impl Out {
    fn num(&mut self, name: &str, v: f64, comment: &str) {
        let _ = writeln!(self.0, "{name} = {v:.4}; // {comment}");
    }
    fn int(&mut self, name: &str, v: i64, comment: &str) {
        let _ = writeln!(self.0, "{name} = {v}; // {comment}");
    }
    fn text(&mut self, name: &str, v: &str, comment: &str) {
        let _ = writeln!(self.0, "{name} = \"{v}\"; // {comment}");
    }
    fn line(&mut self, s: &str) {
        let _ = writeln!(self.0, "{s}");
    }
}

fn params(r: &DesignReport) -> Result<String, String> {
    let g = &r.geometry;
    let d = &r.dfm.dimensions;
    let mut o = Out(String::new());

    o.line(&format!("// Wygenerowano przez pvm-cad z projektu: {}", r.input.name));
    o.line("// NIE EDYTUJ RĘCZNIE — zmień dane w programie i wygeneruj ponownie.");
    o.line("");
    o.line("// --- Ścieżka B (wzory 7–11) ---");
    o.num("D_ext", mm(g.d_ext), "średnica zewnętrzna korpusu");
    o.num("t_wall", mm(g.t_wall), "ścianka (wzór 7)");
    o.num("D_s", mm(g.d_s), "otwór statora nominalny (wzór 8)");
    o.num("D_r", mm(g.d_r), "średnica rotora (wzór 8)");
    o.num("e_ecc", mm(g.e), "mimośród (wzór 9)");
    o.num("h_max", mm(g.h_max), "maks. wysunięcie łopatki (wzór 9)");
    o.int("z_vanes", i64::from(g.z), "liczba łopatek");
    o.num("b_v", mm(g.b_v), "grubość łopatki");
    o.num("alpha_v", g.alpha_v.to_degrees(), "pochylenie rowka [°]");
    o.num("g_row", mm(g.g_row), "głębokość rowka (wzór 10, D8)");
    o.num("r_dno", mm(g.r_dno), "promień dna rowków (wzór 10, D9)");
    o.num("L_ch", mm(g.length), "długość komory (wzór 11)");
    o.num("d_in", mm(g.d_in), "średnica otworu dolotowego");
    o.int("reversible", i64::from(r.input.motor.reversible), "1 = dwukierunkowy: porty A/B + wydech dolny");
    o.num("t_min_tech", mm(g.t_min_tech), "min. ścianka technologiczna");

    o.line("");
    o.line("// --- DFM (zwiad.pdf rozdz. 5) ---");
    o.num("bore_cad", mm(d.stator_bore_cad), "otwór statora w CAD (+ korekta skurczu mSLA)");
    o.num("ax_clear", mm(0.5 * (d.axial_clearance.0 + d.axial_clearance.1)), "luz osiowy rotora Δ_ax (środek zakresu)");
    o.num("slot_w_cad", mm(d.vane_slot_width_cad), "szerokość rowka łopatki w CAD");
    o.num("vane_len", mm(d.vane_length), "długość łopatki L − 0.06");
    o.num("spigot_d", mm(d.cover_spigot_h2d), "czop pokrywy H2D (D29 ❓ tymczasowe)");
    o.num("cover_groove_h", mm(d.cover_groove_depth_h2d), "głębokość rowka O-ringu H2D");

    o.line("");
    o.line("// --- Wał (wzory 25–27, D18, D20) ---");
    o.num("d_shaft", mm(r.shaft.d), "średnica wału");
    let (conn, t_d, l_d, key_b, key_h, key_t2) = match r.shaft.connection {
        ShaftConnection::DFlat => ("dflat", r.shaft.t_d.unwrap_or(0.0), r.shaft.l_d.unwrap_or(0.0), 0.0, 0.0, 0.0),
        ShaftConnection::DoubleDFlat => ("ddflat", r.shaft.t_d.unwrap_or(0.0), r.shaft.l_d.unwrap_or(0.0), 0.0, 0.0, 0.0),
        ShaftConnection::Key(k) => ("key", 0.0, 0.0, k.b, k.h, k.t2),
        ShaftConnection::Pin => ("pin", 0.0, 0.0, 0.0, 0.0, 0.0),
    };
    o.text("shaft_conn", conn, &r.shaft.connection.label());
    o.num("t_D", mm(t_d), "głębokość ścięcia D");
    o.num("l_D", mm(l_d), "długość ścięcia D");
    o.num("key_b", mm(key_b), "wpust: szerokość b");
    o.num("key_h", mm(key_h), "wpust: wysokość h");
    o.num("key_t2", mm(key_t2), "wpust: głębokość w piaście t2");

    o.line("");
    o.line("// --- Łożyska (wzór 28) ---");
    let b = r
        .bearings_motor
        .as_ref()
        .ok_or("brak łożyska wału silnika w katalogu — model niemożliwy")?;
    o.text("bearing_name", &b.designation, "łożysko wału silnika");
    o.num("bearing_D", mm(b.outer_d), "średnica zewnętrzna łożyska");
    o.num("bearing_B", mm(b.width), "szerokość łożyska");
    o.num("bearing_seat", mm(d.bearing_seat_cad.unwrap_or(b.outer_d)), "gniazdo łożyska w CAD (H2D)");

    o.line("");
    o.line("// --- Uszczelnienia (wzór 29, D25–D28) ---");
    let c = &r.cover_orings;
    o.num("oring_cs", mm(c.cs), "O-ring pokrywy: grubość sznura");
    o.num("oring_id", mm(c.id), "O-ring pokrywy: ID");
    o.num("oring_groove_w", mm(c.groove.width), "rowek O-ringu pokrywy: szerokość");
    o.num("d_row", mm(c.d_row), "dno rowka nominalne d_row = D_s − 2·h_row");
    let seal = r.shaft_seal.as_ref().ok_or("brak uszczelnienia wału w katalogu — model niemożliwy")?;
    match seal.kind {
        ShaftSealKind::LipSeal { outer_d, width, .. } => {
            o.text("seal_kind", "lip", &seal.kind.label());
            o.num("seal_pocket_d", mm(outer_d), "gniazdo simmeringu D");
            o.num("seal_pocket_w", mm(width), "gniazdo simmeringu B");
            o.num("seal_groove_h", 0.0, "—");
            o.num("seal_groove_w", 0.0, "—");
            o.num("seal_cs", 0.0, "—");
        }
        ShaftSealKind::ORing { cs, .. } | ShaftSealKind::XRing { cs, .. } => {
            let gr = seal.groove.ok_or("brak wymiarów rowka uszczelnienia wału")?;
            o.text("seal_kind", "ring", &seal.kind.label());
            o.num("seal_pocket_d", 0.0, "—");
            o.num("seal_pocket_w", 0.0, "—");
            o.num("seal_groove_h", mm(gr.depth), "rowek dynamiczny: głębokość (od wału)");
            o.num("seal_groove_w", mm(gr.width), "rowek dynamiczny: szerokość");
            o.num("seal_cs", mm(cs), "pierścień wału: grubość sznura");
        }
    }
    o.line("");
    o.line("// --- Części drukowane do próbnego montażu ---");
    o.num("pb_gap", mm(r.input.print.bearing_gap), "łożysko drukowane: łączny luz wałeczek–bieżnie (suwak w GUI)");
    valve_params(&mut o, r);
    gearbox_params(&mut o, r, d.gear_flank_offset, d.bearing_seat_cad.map_or(0.0, |s| s - b.outer_d))?;
    o.line("");
    o.int("size_class", match r.size_class {
        pvm_core::empirical::SizeClass::Micro => 0,
        pvm_core::empirical::SizeClass::Standard => 1,
        pvm_core::empirical::SizeClass::Heavy => 2,
    }, "0 MICRO, 1 STANDARD, 2 HEAVY");
    Ok(o.0)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let (Some(preset), Some(out)) = (args.get(1), args.get(2)) else {
        eprintln!("Użycie: pvm-cad <micro|standard|heavy|projekt.json> <params.scad>");
        return ExitCode::from(2);
    };
    let input = match preset.to_lowercase().as_str() {
        "micro" => DesignInput::preset(Preset::Micro),
        "standard" => DesignInput::preset(Preset::Standard),
        "heavy" => DesignInput::preset(Preset::Heavy),
        path if path.ends_with(".json") => {
            let parsed = std::fs::read_to_string(preset)
                .map_err(|e| e.to_string())
                .and_then(|t| serde_json::from_str::<DesignInput>(&t).map_err(|e| e.to_string()));
            match parsed {
                Ok(i) => i,
                Err(e) => {
                    eprintln!("Nie można wczytać projektu {preset}: {e}");
                    return ExitCode::from(2);
                }
            }
        }
        other => {
            eprintln!("Nieznany preset: {other} (micro|standard|heavy|plik.json)");
            return ExitCode::from(2);
        }
    };
    if out.ends_with(".json") {
        // Tryb pomocniczy: zapis danych wejściowych jako plik projektu (jak „Zapisz” w GUI).
        return match serde_json::to_string_pretty(&input).map_err(|e| e.to_string()).and_then(|j| std::fs::write(out, j).map_err(|e| e.to_string())) {
            Ok(()) => {
                println!("Zapisano projekt {out}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("Zapis {out}: {e}");
                ExitCode::FAILURE
            }
        };
    }
    let report = match design(&input) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Błąd obliczeń: {e}");
            return ExitCode::FAILURE;
        }
    };
    for dgn in report.diagnostics.iter().filter(|d| d.severity == Severity::CriticalError) {
        eprintln!("UWAGA — błąd krytyczny projektu: {}", dgn.message);
    }
    let text = match params(&report) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Nie można zbudować modelu: {e}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(e) = std::fs::write(out, text) {
        eprintln!("Zapis {out}: {e}");
        return ExitCode::FAILURE;
    }
    println!("Zapisano {out} ({})", report.input.name);
    ExitCode::SUCCESS
}

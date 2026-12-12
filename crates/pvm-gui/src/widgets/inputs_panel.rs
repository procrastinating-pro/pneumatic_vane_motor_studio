//! Lewy panel: wszystkie parametry projektu z natychmiastowym przeliczaniem.
//! Każdy parametr ma nazwę po ludzku, symbol ze wzorów, suwak ze strefami
//! (zielone = zalecane w zwiad.pdf) i krótkie wyjaśnienie, na co wpływa.

use egui::{CollapsingHeader, ComboBox, RichText, ScrollArea, Ui, vec2};
use pvm_core::empirical::{EmpiricalCoeffs, Lubrication, SizeClass};
use pvm_core::input::{HOSE_SERIES, PortSize, Tank, ThreadHand, zeta};
use pvm_core::parts::valve::{V_PORT_DESIGN, V_PORT_MAX};
use pvm_core::materials::{HousingMaterial, ShaftSteel};
use pvm_core::parts::catalog::{BEARINGS, BearingKind, COVER_CS_SERIES};
use pvm_core::parts::shaft::SHAFT_SERIES;
use pvm_core::recommended as rec;
use pvm_core::{DesignInput, DesignReport};

use pvm_core::Dim;

use super::inputs::{DimSpec, Zones, dim_edit, num, zone_num_p, zone_slider_p};
use super::variants::VariantSearch;
use crate::probe::{Probe, Probes, Setter};
use crate::tabs::gearbox::AutoGear;
use crate::theme;

/// Kontekst sond: projekt sprzed edycji w tej klatce + pamięć przeliczeń.
pub struct Ctx<'p> {
    pub probes: &'p mut Probes,
    pub base: &'p DesignInput,
}

impl Ctx<'_> {
    fn probe(&mut self, id: &str, lo: f64, hi: f64, set: Setter) -> Option<Probe> {
        self.probes.get(self.base, id, lo, hi, set).cloned()
    }
}

/// Suwak wartości SI z dynamicznymi strefami z przeliczeń.
#[allow(clippy::too_many_arguments)]
fn pnum(
    ui: &mut Ui,
    cx: &mut Ctx,
    id: &str,
    si: &mut f64,
    scale: f64,
    range: std::ops::RangeInclusive<f64>,
    zones: Zones,
    suffix: &str,
    decimals: usize,
    set: fn(&mut DesignInput, f64),
) -> bool {
    let pr = cx.probe(id, *range.start(), *range.end(), Setter::Num(set, scale));
    zone_num_p(ui, si, scale, range, zones, pr.as_ref(), suffix, decimals)
}

/// Edytor `Dim` z sondą dla aktualnego trybu (proporcja albo mm).
fn pdim(ui: &mut Ui, cx: &mut Ctx, id: &str, dim: &mut Dim, spec: DimSpec<'_>, set: fn(&mut DesignInput, Dim)) -> bool {
    let probe = match dim {
        Dim::Ratio(_) => (cx.probe(&format!("{id}:r"), *spec.ratio_range.start(), *spec.ratio_range.end(), Setter::Ratio(set)), None),
        Dim::Explicit(_) => (None, cx.probe(&format!("{id}:mm"), *spec.mm_range.start(), *spec.mm_range.end(), Setter::Explicit(set, 1e3))),
    };
    // nowa zmienna = krótszy czas życia (sondy są lokalne)
    let mut spec: DimSpec<'_> = spec;
    spec.probe = (probe.0.as_ref(), probe.1.as_ref());
    dim_edit(ui, dim, &spec)
}

/// Karta parametru: nazwa + symbol, kontrolka, opis.
/// Wybór łożysk kulkowych z katalogu: „auto” albo konkretne oznaczenie (d × D × B).
fn bearing_combo(ui: &mut Ui, id: &str, value: &mut Option<String>) -> bool {
    let before = value.clone();
    let label = |name: &str| {
        BEARINGS.iter().find(|b| b.designation == name).map_or(name.to_string(), |b| {
            format!("{}  {:.0}×{:.0}×{:.0}", b.designation, b.d * 1e3, b.outer_d * 1e3, b.width * 1e3)
        })
    };
    let text = value.as_deref().map_or("auto".to_string(), label);
    ComboBox::from_id_salt(id).selected_text(text).width(200.0).show_ui(ui, |ui| {
        ui.selectable_value(value, None, "auto");
        let mut balls: Vec<_> = BEARINGS.iter().filter(|b| b.kind == BearingKind::Ball).collect();
        balls.sort_by(|a, b| a.d.total_cmp(&b.d).then(a.outer_d.total_cmp(&b.outer_d)));
        for b in balls {
            ui.selectable_value(value, Some(b.designation.to_string()), label(b.designation));
        }
    });
    before != *value
}

fn param(ui: &mut Ui, title: &str, symbol: &str, help: &str, add: impl FnOnce(&mut Ui) -> bool) -> bool {
    ui.add_space(3.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).color(theme::TEXT));
        if !symbol.is_empty() {
            ui.label(RichText::new(symbol).small().monospace().color(theme::AMBER_DIM.gamma_multiply(1.8)));
        }
    });
    let c = add(ui);
    if !help.is_empty() {
        ui.label(RichText::new(help).small().color(theme::TEXT_DIM));
    }
    ui.add_space(3.0);
    c
}

fn legend(ui: &mut Ui) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (c, t) in [
            (theme::OK, "zalecane (zwiad.pdf)"),
            (theme::WARN, "możliwe, poza zaleceniem"),
            (theme::ERR, "błąd"),
        ] {
            let (r, _) = ui.allocate_exact_size(vec2(14.0, 6.0), egui::Sense::hover());
            ui.painter().rect_filled(r, 2.0, c);
            ui.label(RichText::new(t).small().color(theme::TEXT_DIM));
            ui.add_space(6.0);
        }
    });
}

pub fn show(
    ui: &mut Ui,
    input: &mut DesignInput,
    lubrication: &mut Lubrication,
    last: Option<&DesignReport>,
    probes: &mut Probes,
    variants: &mut VariantSearch,
    auto: Option<AutoGear>,
) -> bool {
    let mut changed = false;
    let base = input.clone();
    let mut cx = Ctx { probes, base: &base };
    let g = last.map(|r| &r.geometry);
    let d_s = g.map_or(input.motor.d_ext * 0.75, |g| g.d_s);
    let h_max = g.map_or(1e-3, |g| g.h_max);
    let class = SizeClass::from_d_ext(input.motor.d_ext);
    let cr = class.ranges();

    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        ui.label(RichText::new(&input.name).strong().color(theme::AMBER));
        ui.label(RichText::new(format!("Klasa wielkości: {}", class.label())).color(theme::TEXT_DIM));
        legend(ui);
        ui.add_space(4.0);

        // ------------------------------------------------------------ kierunek (na samej górze)
        ui.horizontal(|ui| {
            ui.label(RichText::new("Kierunek obrotów:").strong().color(theme::AMBER));
            let before = input.motor.reversible;
            ui.selectable_value(&mut input.motor.reversible, false, "↻ jeden kierunek")
                .on_hover_text("Rowki pochylone (α_v), wlot + wylot — najmocniejszy przy danym wale.");
            ui.selectable_value(&mut input.motor.reversible, true, "⇄ w obie strony")
                .on_hover_text(
                    "Rowki promieniowe (α_v = 0°), porty A/B + wydech dolny; kierunek zmienia rozdzielacz 5/3.\n\
                     Rowki promieniowe sięgają bliżej wału — jeśli zrobi się czerwono, użyj „Wykonalne warianty”.",
                );
            if before != input.motor.reversible {
                if input.motor.reversible {
                    input.motor.alpha_v_deg = 0.0;
                }
                changed = true;
            }
        });

        // ------------------------------------------------------------ zawór [ZAŁ.]
        CollapsingHeader::new(RichText::new("Zawór LEWO–STOP–PRAWO i szybkozłączka").strong())
            .default_open(input.valve.enabled)
            .show(ui, |ui| {
                let vi = &mut input.valve;
                changed |= param(ui, "Zawór w tylnej pokrywie", "",
                    "Obrotowy suwak zasilany jednym wężem: PRAWO = zasilanie portu A, STOP = odcięte i obie komory na wydech (wał kręci się swobodnie), LEWO = port B. Wymaga silnika „w obie strony”.",
                    |ui| {
                        let r = ui.checkbox(&mut vi.enabled, "zintegrowany zawór rewersyjny");
                        r.changed()
                    });
                if input.valve.enabled && !input.motor.reversible {
                    input.motor.reversible = true;
                    input.motor.alpha_v_deg = 0.0;
                    changed = true;
                }
                let vi = &mut input.valve;
                ui.add_enabled_ui(vi.enabled, |ui| {
                    changed |= param(ui, "Gniazdo szybkozłączki", "port_size",
                        "AUTO = najmniejszy gwint walcowy, przy którym powietrze w przelocie szybkozłączki płynie ≤ 25 m/s przy poborze w punkcie mocy maksymalnej.",
                        |ui| {
                            let before = vi.port;
                            ComboBox::from_id_salt("port_size").selected_text(vi.port.label()).show_ui(ui, |ui| {
                                for p in [PortSize::Auto, PortSize::M5, PortSize::G1_8, PortSize::G1_4, PortSize::G3_8, PortSize::G1_2] {
                                    ui.selectable_value(&mut vi.port, p, p.label());
                                }
                            });
                            before != vi.port
                        });
                    changed |= param(ui, "Kierunek gwintu", "thread_hand",
                        "Kierunek gwintu w gnieździe pod szybkozłączkę. Typowe złączki mają gwint prawy; lewy tylko dla specjalnych złączek LH. Działa po „Przebuduj model”.",
                        |ui| {
                            let before = vi.thread_hand;
                            ui.horizontal(|ui| {
                                for h in [ThreadHand::Right, ThreadHand::Left] {
                                    ui.selectable_value(&mut vi.thread_hand, h, h.label());
                                }
                            });
                            before != vi.thread_hand
                        });
                    changed |= param(ui, "Luz gwintu drukowanego", "thread_clearance",
                        "Luz promieniowy gwintu pod metalową szybkozłączkę. Za mały — złączka się zakleszcza, za duży — gwint nie trzyma. Działa po „Przebuduj model”.",
                        |ui| {
                            let mut v = vi.thread_clearance * 1e3;
                            let r = ui.add(egui::Slider::new(&mut v, 0.0..=0.6).step_by(0.01).suffix(" mm").fixed_decimals(2));
                            if r.changed() {
                                vi.thread_clearance = v * 1e-3;
                            }
                            r.changed()
                        });
                    if let Some(v) = last.and_then(|r| r.valve.as_ref()) {
                        let col = if v.v_port > V_PORT_MAX {
                            theme::ERR
                        } else if v.v_port > V_PORT_DESIGN {
                            theme::WARN
                        } else {
                            theme::OK
                        };
                        ui.label(
                            RichText::new(format!(
                                "{}{} · przelot Ø{:.1} mm · {:.1} m/s · suwak Ø{:.1} mm",
                                v.port.size.label(),
                                if v.auto { " (auto)" } else { "" },
                                v.port.bore * 1e3,
                                v.v_port,
                                v.spool_d * 1e3
                            ))
                            .monospace()
                            .color(col),
                        );
                    }
                });
            });
        ui.add_space(2.0);

        // ------------------------------------------------------------ warianty
        CollapsingHeader::new(RichText::new("Wykonalne warianty (optymalizacja)").strong())
            .default_open(true)
            .show(ui, |ui| {
                changed |= variants.show(ui, input, auto);
            });
        ui.add_space(2.0);

        // ------------------------------------------------------------ korpus
        CollapsingHeader::new(RichText::new("Korpus").strong())
            .default_open(true)
            .show(ui, |ui| {
                let m = &mut input.motor;
                changed |= param(
                    ui,
                    "Średnica korpusu",
                    "D_ext",
                    "Zewnętrzna średnica silnika. Od niej program liczy całą resztę: \
                     większy korpus = więcej momentu, ale też większe zużycie powietrza.",
                    |ui| pnum(ui, &mut cx, "motor.d_ext", &mut m.d_ext, 1e3, 12.0..=90.0, Zones::good(rec::D_EXT.0 * 1e3, rec::D_EXT.1 * 1e3), " mm", 1, |i, v| i.motor.d_ext = v),
                );
                changed |= param(
                    ui,
                    "Materiał korpusu",
                    "",
                    "Z czego drukujesz korpus. Mocniejszy materiał pozwala na cieńszą ściankę.",
                    |ui| {
                        let before = m.housing_material;
                        ComboBox::from_id_salt("housing")
                            .selected_text(m.housing_material.name())
                            .show_ui(ui, |ui| {
                                for hm in [HousingMaterial::HighTempResin, HousingMaterial::ToughResin, HousingMaterial::Pa12Cf] {
                                    ui.selectable_value(&mut m.housing_material, hm, hm.name());
                                }
                            });
                        before != m.housing_material
                    },
                );
                let t_wall = g.map_or(0.0, |g| g.t_wall);
                // ścianka cieńsza niż Barlow albo minimum technologiczne = błąd krytyczny
                let t_need = g.map_or(0.0, |g| g.t_barlow.max(g.t_min_tech));
                let d_ext = m.d_ext;
                changed |= param(
                    ui,
                    "Grubość ścianki",
                    "t_wall",
                    "Ścianka wokół komory. Za cienka — korpus pęknie od ciśnienia (czerwone); \
                     za gruba — zostaje mniej miejsca na komorę i silnik słabnie.",
                    |ui| {
                        pdim(ui, &mut cx, "wall", &mut m.wall, DimSpec {
                            ratio_range: 0.05..=0.20,
                            ratio_hint: "k_w = t_wall / D_ext",
                            mm_range: 0.5..=15.0,
                            reference: d_ext,
                            current: t_wall,
                            ratio_decimals: 3,
                            zones: Zones::good(rec::K_W.0, rec::K_W.1).bad_below(t_need / d_ext.max(1e-9)),
                            probe: (None, None),
                        }, |i, d| i.motor.wall = d)
                    },
                );
                changed |= param(
                    ui,
                    "Zapas wytrzymałości ścianki",
                    "S_F",
                    "Ile razy ścianka ma być mocniejsza, niż wynika z samego ciśnienia. \
                     Wydruki mają rozrzut wytrzymałości, dlatego zapas ≥ 3,5.",
                    |ui| pnum(ui, &mut cx, "motor.wall_safety", &mut m.wall_safety, 1.0, 1.0..=8.0, Zones::good(rec::WALL_SAFETY_MIN, 8.0), "", 2, |i, v| i.motor.wall_safety = v),
                );
                changed |= param(
                    ui,
                    "Kanały w ściance",
                    "głębokość",
                    "Jeśli w ściance są rowki lub kanały, podaj ich głębokość — program odejmie ją \
                     od nośnej ścianki. 0 = brak.",
                    |ui| pnum(ui, &mut cx, "motor.cut_depth", &mut m.cut_depth, 1e3, 0.0..=5.0, Zones::NONE, " mm", 2, |i, v| i.motor.cut_depth = v),
                );
            });

        // ------------------------------------------------------------ stator/rotor
        CollapsingHeader::new(RichText::new("Rotor i łopatki").strong())
            .default_open(true)
            .show(ui, |ui| {
                let m = &mut input.motor;
                let d_r = g.map_or(0.0, |g| g.d_r);
                changed |= param(
                    ui,
                    "Średnica rotora",
                    "D_r",
                    "Rotor kręci się mimośrodowo w komorze. Mniejszy rotor = łopatki wysuwają się \
                     dalej i jest więcej momentu, ale piasta robi się cienka.",
                    |ui| {
                        pdim(ui, &mut cx, "rotor", &mut m.rotor, DimSpec {
                            ratio_range: 0.70..=0.92,
                            ratio_hint: "κ_r = D_r / D_s",
                            mm_range: 3.0..=80.0,
                            reference: d_s,
                            current: d_r,
                            ratio_decimals: 3,
                            zones: Zones::good(rec::KAPPA_R.0, rec::KAPPA_R.1),
                            probe: (None, None),
                        }, |i, d| i.motor.rotor = d)
                    },
                );
                changed |= param(
                    ui,
                    "Luz rotora przy ściance",
                    "δ_top",
                    "Najmniejsza szczelina między rotorem a ścianką komory. Za mała — rotor zaczyna \
                     trzeć po wydruku; za duża — powietrze ucieka bokiem.",
                    |ui| pnum(ui, &mut cx, "motor.delta_top", &mut m.delta_top, 1e3, 0.02..=0.40, Zones::good(rec::DELTA_TOP.0 * 1e3, rec::DELTA_TOP.1 * 1e3), " mm", 3, |i, v| i.motor.delta_top = v),
                );
                let len = g.map_or(0.0, |g| g.length);
                changed |= param(
                    ui,
                    "Długość komory",
                    "L",
                    "Długość rotora wzdłuż osi. Dłuższa komora = więcej momentu przy tej samej \
                     średnicy, ale długie łopatki łatwiej się wyginają i klinują.",
                    |ui| {
                        pdim(ui, &mut cx, "length", &mut m.length, DimSpec {
                            ratio_range: 0.3..=1.5,
                            ratio_hint: "λ_L = L / D_s",
                            mm_range: 3.0..=120.0,
                            reference: d_s,
                            current: len,
                            ratio_decimals: 3,
                            zones: Zones::good(rec::LAMBDA_L.0, rec::LAMBDA_L.1),
                            probe: (None, None),
                        }, |i, d| i.motor.length = d)
                    },
                );
                changed |= param(
                    ui,
                    "Liczba łopatek",
                    "z",
                    "Więcej łopatek = równiejszy moment i mniej przecieków, ale więcej tarcia \
                     i więcej rowków osłabiających rotor.",
                    |ui| {
                        let before = m.z;
                        ui.horizontal(|ui| {
                            for z in [4u8, 6, 8] {
                                ui.radio_value(&mut m.z, z, z.to_string());
                            }
                        });
                        before != m.z
                    },
                );
                changed |= param(
                    ui,
                    "Grubość łopatki",
                    "b_v",
                    "Cieńsza łopatka mniej waży i mniej trze; grubsza jest sztywniejsza i trwalsza.",
                    |ui| pnum(ui, &mut cx, "motor.b_v", &mut m.b_v, 1e3, 0.5..=4.0, Zones::good(rec::B_V.0 * 1e3, rec::B_V.1 * 1e3), " mm", 2, |i, v| i.motor.b_v = v),
                );
                changed |= param(
                    ui,
                    "Pochylenie rowków",
                    "α_v",
                    "Rowki pochylone do przodu pomagają łopatkom wysuwać się bez klinowania. \
                     0° = rowki promieniowe.",
                    |ui| {
                        if m.reversible {
                            ui.label(RichText::new("0° — wymuszone przez silnik dwukierunkowy").color(theme::TEXT_DIM));
                            return false;
                        }
                        let pr = cx.probe("alpha_v", 0.0, 45.0, Setter::Num(|i, v| i.motor.alpha_v_deg = v, 1.0));
                        zone_slider_p(ui, &mut m.alpha_v_deg, 0.0..=45.0, Zones::good(rec::ALPHA_V_DEG.0, rec::ALPHA_V_DEG.1), pr.as_ref(), "°", 1)
                    },
                );
                let g_row = g.map_or(0.0, |g| g.g_row);
                changed |= param(
                    ui,
                    "Głębokość rowka łopatki",
                    "g_row",
                    "Jak głęboko łopatka siedzi w rotorze. Musi być co najmniej 1,75 × jej \
                     największe wysunięcie, inaczej łopatka się zakleszczy (czerwone).",
                    |ui| {
                        pdim(ui, &mut cx, "groove", &mut m.groove_depth, DimSpec {
                            ratio_range: 1.5..=3.0,
                            ratio_hint: "g_row / h_max",
                            mm_range: 1.0..=40.0,
                            reference: h_max,
                            current: g_row,
                            ratio_decimals: 2,
                            zones: Zones::NONE.bad_below(rec::G_ROW_FACTOR_MIN),
                            probe: (None, None),
                        }, |i, d| i.motor.groove_depth = d)
                    },
                );
                let d_in = g.map_or(0.0, |g| g.d_in);
                changed |= param(
                    ui,
                    "Otwór wlotowy powietrza",
                    "d_in",
                    "Średnica otworu, którym powietrze wchodzi do komory. Za mały ogranicza obroty \
                     — diagnostyka powie, kiedy to on jest wąskim gardłem.",
                    |ui| {
                        pdim(ui, &mut cx, "inlet", &mut m.inlet_diameter, DimSpec {
                            ratio_range: 0.03..=0.3,
                            ratio_hint: "d_in / D_s",
                            mm_range: 0.5..=15.0,
                            reference: d_s,
                            current: d_in,
                            ratio_decimals: 3,
                            zones: Zones::NONE,
                            probe: (None, None),
                        }, |i, d| i.motor.inlet_diameter = d)
                    },
                );
            });

        // ------------------------------------------------------------ zasilanie
        CollapsingHeader::new(RichText::new("Zasilanie powietrzem").strong())
            .default_open(true)
            .show(ui, |ui| {
                let p_th_bar = input.motor.coeffs.p_th * 1e-5;
                let s = &mut input.supply;
                changed |= param(
                    ui,
                    "Ciśnienie z reduktora",
                    "p_komp",
                    "Nadciśnienie ustawione na reduktorze. Poniżej ciśnienia startowego \
                     (czerwone) silnik w ogóle nie ruszy.",
                    |ui| pnum(ui, &mut cx, "supply.p_komp", &mut s.p_komp, 1e-5, 0.0..=10.0, Zones::good(rec::P_KOMP.0 * 1e-5, rec::P_KOMP.1 * 1e-5).bad_below(p_th_bar), " bar", 2, |i, v| i.supply.p_komp = v),
                );
                changed |= param(
                    ui,
                    "Średnica węża",
                    "d_wąż",
                    "Wewnętrzna średnica węża od sprężarki. Za cienki wąż dławi silnik.",
                    |ui| {
                        let before = s.hose.d;
                        ComboBox::from_id_salt("hose_d")
                            .selected_text(format!("{:.0} mm", s.hose.d * 1e3))
                            .show_ui(ui, |ui| {
                                for d in HOSE_SERIES {
                                    ui.selectable_value(&mut s.hose.d, d, format!("{:.0} mm", d * 1e3));
                                }
                            });
                        before != s.hose.d
                    },
                );
                changed |= param(
                    ui,
                    "Długość węża",
                    "L_wąż",
                    "Im dłuższy wąż, tym większy spadek ciśnienia po drodze.",
                    |ui| pnum(ui, &mut cx, "supply.hose.length", &mut s.hose.length, 1.0, 0.0..=20.0, Zones::NONE, " m", 1, |i, v| i.supply.hose.length = v),
                );
                changed |= param(
                    ui,
                    "Opory złączek i kolanek",
                    "Σζ",
                    "Każda szybkozłączka, kolanko czy reduktor dławi przepływ. Dodaj je przyciskiem +.",
                    |ui| {
                        let mut c = false;
                        ui.horizontal(|ui| {
                            ui.menu_button("+", |ui| {
                                for (name, z) in [
                                    ("szybkozłączka (ζ = 2.0)", zeta::QUICK_COUPLING),
                                    ("kolanko 90° (ζ = 1.1)", zeta::ELBOW_90),
                                    ("reduktor / trójnik (ζ = 1.5)", zeta::REDUCER_TEE),
                                ] {
                                    if ui.button(name).clicked() {
                                        s.hose.zeta_sum += z;
                                        c = true;
                                    }
                                }
                                if ui.button("wyzeruj").clicked() {
                                    s.hose.zeta_sum = 0.0;
                                    c = true;
                                }
                            });
                            c |= pnum(ui, &mut cx, "supply.hose.zeta_sum", &mut s.hose.zeta_sum, 1.0, 0.0..=20.0, Zones::NONE, "", 1, |i, v| i.supply.hose.zeta_sum = v);
                        });
                        c
                    },
                );
                changed |= param(
                    ui,
                    "Wydajność sprężarki",
                    "FAD",
                    "Opcjonalnie: ile powietrza daje sprężarka. Program sprawdzi, czy nadąży.",
                    |ui| {
                        let mut on = s.q_komp_fad.is_some();
                        let mut c = false;
                        ui.horizontal(|ui| {
                            if ui.checkbox(&mut on, "").changed() {
                                s.q_komp_fad = on.then_some(250.0 / 60_000.0);
                                c = true;
                            }
                            if let Some(q) = &mut s.q_komp_fad {
                                c |= num(ui, q, 60_000.0, 10.0..=3000.0, " l/min", 0);
                            }
                        });
                        c
                    },
                );
                changed |= param(
                    ui,
                    "Zbiornik",
                    "V, p",
                    "Opcjonalnie: pojemność i ciśnienie zbiornika — program policzy, jak długo \
                     silnik pracuje ze zbiornika.",
                    |ui| {
                        let mut on = s.tank.is_some();
                        let mut c = false;
                        ui.horizontal(|ui| {
                            if ui.checkbox(&mut on, "").changed() {
                                s.tank = on.then_some(Tank { volume: 0.05, p_charge: 8e5 });
                                c = true;
                            }
                            if let Some(t) = &mut s.tank {
                                c |= num(ui, &mut t.volume, 1e3, 1.0..=1000.0, " l", 0);
                                c |= num(ui, &mut t.p_charge, 1e-5, 1.0..=12.0, " bar", 1);
                            }
                        });
                        c
                    },
                );
            });

        // ------------------------------------------------------------ współczynniki
        CollapsingHeader::new(RichText::new("Współczynniki z doświadczeń").strong())
            .default_open(false)
            .show(ui, |ui| {
                ui.label(
                    RichText::new(
                        "Liczby z pomiarów opisanych w zwiad.pdf. Zielone pola to zakres dla klasy \
                         wielkości silnika. Zostaw domyślne, chyba że masz własne pomiary.",
                    )
                    .small()
                    .color(theme::TEXT_DIM),
                );
                ui.horizontal(|ui| {
                    ui.label("Smarowanie:");
                    ui.radio_value(lubrication, Lubrication::Dry, "na sucho");
                    ui.radio_value(lubrication, Lubrication::OilMist, "mgła olejowa");
                });
                if ui
                    .button("Przywróć domyślne dla tej średnicy")
                    .on_hover_text("Interpolacja między przykładami 22/40/70 mm (spec. D1)")
                    .clicked()
                {
                    input.motor.coeffs = EmpiricalCoeffs::defaults_for(input.motor.d_ext, *lubrication);
                    changed = true;
                }
                let c = &mut input.motor.coeffs;
                changed |= param(ui, "Ciśnienie startowe (tarcie)", "p_th",
                    "Tyle ciśnienia zjada samo tarcie łopatek — poniżej silnik stoi.",
                    |ui| pnum(ui, &mut cx, "motor.coeffs.p_th", &mut c.p_th, 1e-5, 0.0..=3.0, Zones::good(cr.p_th.0 * 1e-5, cr.p_th.1 * 1e-5), " bar", 2, |i, v| i.motor.coeffs.p_th = v));
                changed |= param(ui, "Sprawność mechaniczna", "η_m0",
                    "Jaka część teoretycznego momentu zostaje na wale po stratach.",
                    |ui| pnum(ui, &mut cx, "motor.coeffs.eta_m0", &mut c.eta_m0, 1.0, 0.3..=0.95, Zones::good(cr.eta_m0.0, cr.eta_m0.1), "", 3, |i, v| i.motor.coeffs.eta_m0 = v));
                changed |= param(ui, "Moment przy starcie", "k_start",
                    "Ile momentu jest w chwili ruszania w stosunku do momentu przy zablokowanym wale.",
                    |ui| pnum(ui, &mut cx, "motor.coeffs.k_start", &mut c.k_start, 1.0, 0.5..=0.95, Zones::good(cr.k_start.0, cr.k_start.1), "", 3, |i, v| i.motor.coeffs.k_start = v));
                changed |= param(ui, "Napełnienie komór", "ε_fill",
                    "Jak dobrze komory nadążają z napełnianiem przy obrotach (0,85 typowo).",
                    |ui| pnum(ui, &mut cx, "motor.coeffs.eps_fill", &mut c.eps_fill, 1.0, 0.5..=1.0, Zones::NONE, "", 3, |i, v| i.motor.coeffs.eps_fill = v));
                changed |= param(ui, "Przecieki", "k_leak",
                    "O ile więcej powietrza silnik zużywa przez nieszczelności (1,0 = idealnie szczelny).",
                    |ui| pnum(ui, &mut cx, "motor.coeffs.k_leak", &mut c.k_leak, 1.0, 1.0..=2.0, Zones::good(cr.k_leak.0, cr.k_leak.1), "", 3, |i, v| i.motor.coeffs.k_leak = v));
                changed |= param(ui, "Maks. prędkość końca łopatki", "v_tip,max",
                    "Powyżej łopatki za szybko się ścierają — to ogranicza obroty.",
                    |ui| pnum(ui, &mut cx, "motor.coeffs.v_tip_max", &mut c.v_tip_max, 1.0, 5.0..=30.0, Zones::NONE, " m/s", 1, |i, v| i.motor.coeffs.v_tip_max = v));
                changed |= param(ui, "Przepływ przez wlot", "C_d",
                    "Jak „gładko” powietrze przechodzi przez otwór wlotowy (0,65 = zwykły otwór wiercony).",
                    |ui| pnum(ui, &mut cx, "motor.coeffs.c_d", &mut c.c_d, 1.0, 0.3..=1.0, Zones::NONE, "", 3, |i, v| i.motor.coeffs.c_d = v));
            });

        // ------------------------------------------------------------ wał
        CollapsingHeader::new(RichText::new("Wał i uszczelnienia").strong())
            .default_open(false)
            .show(ui, |ui| {
                let has_gearbox = input.gearbox.is_some();
                let sh = &mut input.shaft;
                changed |= param(ui, "Stal wału", "", "Mocniejsza stal pozwala na cieńszy wał.", |ui| {
                    let before = sh.steel;
                    ComboBox::from_id_salt("steel")
                        .selected_text(sh.steel.name())
                        .show_ui(ui, |ui| {
                            for st in [ShaftSteel::A2, ShaftSteel::C45] {
                                ui.selectable_value(&mut sh.steel, st, st.name());
                            }
                        });
                    before != sh.steel
                });
                changed |= param(ui, "Odległość łożyska od rotora", "a_ram",
                    "Ramię, na którym siły z łopatek zginają wał. Mniejsze = wał może być cieńszy.",
                    |ui| pnum(ui, &mut cx, "shaft.a_ram", &mut sh.a_ram, 1e3, 0.5..=20.0, Zones::NONE, " mm", 2, |i, v| i.shaft.a_ram = v));
                changed |= param(ui, "Średnica wału", "d",
                    "„auto” = program dobiera z wytrzymałości; możesz też narzucić średnicę.",
                    |ui| {
                        let before = sh.d_override;
                        let text = sh.d_override.map_or("auto".to_string(), |d| format!("Ø{:.0} mm", d * 1e3));
                        ComboBox::from_id_salt("d_shaft").selected_text(text).show_ui(ui, |ui| {
                            ui.selectable_value(&mut sh.d_override, None, "auto");
                            for d in SHAFT_SERIES {
                                ui.selectable_value(&mut sh.d_override, Some(d), format!("Ø{:.0} mm", d * 1e3));
                            }
                        });
                        before != sh.d_override
                    });
                changed |= param(ui, "Łożyska wału silnika", "2 szt.",
                    "„auto” = dobór z katalogu (wzór 28). Wybrane ręcznie narzuca średnicę wału = otwór łożyska; \
                     niespełnione warunki doboru program zgłasza w diagnostyce. Wykonanie Z / ZZ / RS / 2RS o tych \
                     samych wymiarach pasuje tak samo.",
                    |ui| bearing_combo(ui, "bearing_motor", &mut sh.motor_bearing));
                if has_gearbox {
                    changed |= param(ui, "Łożyska wału wyjściowego", "2 szt.",
                        "Jak wyżej; średnica wału wyjściowego = otwór łożyska.",
                        |ui| bearing_combo(ui, "bearing_output", &mut sh.output_bearing));
                }
                changed |= param(ui, "Siła boczna na wyjściu", "F_r, ramię",
                    "Np. naciąg paska albo koło zębate na wale wyjściowym (siła i jej odległość od łożyska).",
                    |ui| {
                        ui.horizontal(|ui| {
                            let a = num(ui, &mut sh.out_radial_force, 1.0, 0.0..=5000.0, " N", 0);
                            let b = num(ui, &mut sh.out_arm, 1e3, 0.0..=100.0, " mm", 1);
                            a | b
                        })
                        .inner
                    });
                let cover = &mut input.sealing.cover_cs;
                changed |= param(ui, "Grubość O-ringów pokryw", "CS",
                    "„auto” = według klasy wielkości silnika.",
                    |ui| {
                        let before = *cover;
                        let text = cover.map_or("auto".to_string(), |c| format!("{:.1} mm", c * 1e3));
                        ComboBox::from_id_salt("cs").selected_text(text).show_ui(ui, |ui| {
                            ui.selectable_value(cover, None, "auto");
                            for c in COVER_CS_SERIES {
                                ui.selectable_value(cover, Some(c), format!("{:.1} mm", c * 1e3));
                            }
                        });
                        before != *cover
                    });
                changed |= param(ui, "Luz łożysk drukowanych", "pb_gap",
                    "Tylko łożyska z druku do próbnego montażu: łączny luz wałeczka do obu bieżni. Mniejszy = sztywniej, ale może się zespawać. Działa po „Przebuduj model”.",
                    |ui| {
                        let gap = &mut input.print.bearing_gap;
                        let mut v = *gap * 1e3;
                        let r = ui.add(egui::Slider::new(&mut v, 0.05..=0.6).step_by(0.01).suffix(" mm").fixed_decimals(2));
                        if r.changed() {
                            *gap = v * 1e-3;
                        }
                        r.changed()
                    });
            });
    });
    changed
}

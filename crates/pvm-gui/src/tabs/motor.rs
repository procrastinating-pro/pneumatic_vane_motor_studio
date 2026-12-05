//! Zakładka „Projekt silnika”: przekrój 2D, wyniki, wykresy.

use egui::{Grid, ScrollArea, Ui};
use pvm_core::physics::flow::{FlowRegime, SpeedLimit};
use pvm_core::physics::hose::FrictionModel;

use super::{State, kv, kv_state, section};
use crate::app::PvmApp;
use crate::fmt;
use crate::widgets::{cross_section, plots};

pub fn show(ui: &mut Ui, app: &mut PvmApp) {
    let Some(r) = app.shown_report().cloned() else {
        ui.label("Brak poprawnego projektu — popraw dane wejściowe.");
        return;
    };
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        if app.report.is_err() {
            ui.colored_label(
                crate::theme::ERR,
                "Bieżące dane są błędne — pokazuję ostatni poprawny projekt.",
            );
        }
        ui.columns(2, |cols| {
            let ui = &mut cols[0];
            cross_section::controls(ui, &mut app.view, r.input.motor.reversible);
            let size = ui.available_width().min(620.0);
            cross_section::draw(ui, &r, &mut app.view, size);

            let ui = &mut cols[1];
            let g = &r.geometry;
            section(ui, "Wymiary silnika (wzory 7–11)");
            Grid::new("res_geom").num_columns(2).striped(true).show(ui, |ui| {
                kv(ui, "Ścianka korpusu", format!("{}  (min {})", fmt::mm(g.t_wall), fmt::mm(g.t_barlow.max(g.t_min_tech))),
                    &format!("t_wall (wzór 7) — największa z: ciśnienie wg Barlowa {}, minimum druku {}, k_w·D_ext",
                        fmt::mm(g.t_barlow), fmt::mm(g.t_min_tech)));
                kv(ui, "Komora / rotor", format!("Ø{} / Ø{}", fmt::mm(g.d_s), fmt::mm(g.d_r)), "D_s / D_r — średnica otworu statora i rotora (wzór 8)");
                kv(ui, "Proporcje rotora i długości", format!("{:.3} / {:.3}", g.kappa_r, g.lambda_l), "κ_r = D_r/D_s, λ_L = L/D_s");
                kv(ui, "Mimośród / wysuw łopatki", format!("{} / {}", fmt::mm(g.e), fmt::mm(g.h_max)),
                    "e — przesunięcie osi rotora względem komory; h_max — o ile łopatka maksymalnie wychodzi z rowka (wzór 9)");
                kv(ui, "Głębokość rowka / długość", format!("{} / {}", fmt::mm(g.g_row), fmt::mm(g.length)), "g_row / L (wzory 10–11)");
                kv_state(
                    ui,
                    "Ścianka piasty rotora",
                    format!("{} (min {})", fmt::mm(r.rotor_hub.hub_wall), fmt::mm(r.rotor_hub.t_hub_min)),
                    if r.rotor_hub.collision { State::Bad } else if r.rotor_hub.hub_wall < 2.0e-3 && r.rotor_hub.t_hub_min > 1.2e-3 { State::Warn } else { State::Ok },
                    &format!("Ile materiału zostaje między dnem rowków łopatek (r = {}) a wałem (wzór 10). Za mało — rotor pęknie.", fmt::mm(g.r_dno)),
                );
                kv_state(
                    ui,
                    "Materiał między rowkami",
                    format!("{} (min {})", fmt::mm(r.rotor_hub.groove_web), fmt::mm(r.rotor_hub.t_hub_min)),
                    if r.rotor_hub.web_too_thin { State::Bad } else if r.rotor_hub.groove_web < 2.0e-3 && r.rotor_hub.t_hub_min > 1.2e-3 { State::Warn } else { State::Ok },
                    "Najcieńsze miejsce rotora między sąsiednimi rowkami łopatek. Ujemne = rowki (i łopatki) nachodzą na siebie.",
                );
                kv(ui, "Objętość na obrót", format!("{:.3} cm³  ({})", g.v_g * 1e6, fmt::mm3(g.v_g)), "V_g — ile powietrza silnik „połyka” na jeden obrót (wzór 11)");
                kv(ui, "Otwór wlotowy", format!("Ø{} ({:.2} mm²)", fmt::mm(g.d_in), g.a_in * 1e6), "d_in / A_in (spec. D10)");
            });

            let f = &r.supply.flow;
            section(ui, "Obroty (wzory 14–15)");
            Grid::new("res_flow").num_columns(2).striped(true).show(ui, |ui| {
                kv(
                    ui,
                    "Obroty bez obciążenia",
                    format!(
                        "{}  ({})",
                        fmt::rpm(f.n0_rpm),
                        match f.limit {
                            SpeedLimit::TipSpeed => "ogranicza prędkość końca łopatek",
                            SpeedLimit::InletFlow => "ogranicza otwór wlotowy",
                        }
                    ),
                    "n₀ = min(n₀,tip, n₀,flow) — mniejsza z granic: zużycie łopatek albo przepływ przez wlot",
                );
                kv(ui, "  granica: łopatki / wlot", format!("{} / {}", fmt::rpm(f.n0_tip_rpm), fmt::rpm(f.n0_flow_rpm)), "n₀,tip / n₀,flow");
                kv(ui, "Obroty największej mocy", fmt::rpm(f.n_opt_rpm), "n_opt = n₀/2 — tu silnik daje najwięcej mocy");
                kv(
                    ui,
                    "Przepływ przez wlot",
                    match f.regime {
                        FlowRegime::Choked => format!("dławiony (dźwiękowy), Φ = {:.4}", f.flow_factor),
                        FlowRegime::Subcritical { beta } => format!("swobodny, β = {beta:.3}, Ψ = {:.4}", f.flow_factor),
                    },
                    "Dławiony = powietrze osiąga prędkość dźwięku i wyższe ciśnienie niewiele już daje (Saint-Venant–Wantzel)",
                );
            });

            let s = &r.supply;
            let h = &s.hose;
            section(ui, "Zasilanie (wzory 6, 18–21)");
            Grid::new("res_supply").num_columns(2).striped(true).show(ui, |ui| {
                kv(ui, "Ciśnienie przy silniku", fmt::bar(s.p_rob), "p_rob — ciśnienie z reduktora minus straty w wężu");
                kv(ui, "Strata w wężu", fmt::bar(h.delta_p), "Δp_wąż — tarcie w wężu i opory złączek");
                kv(ui, "Zużycie powietrza", fmt::lpm(s.q_air), "Q_air — liczone jak wydajność sprężarki (FAD), wzór 6");
                kv_state(
                    ui,
                    "Prędkość powietrza w wężu",
                    fmt::ms(h.velocity),
                    if h.velocity > 20.0 { State::Warn } else { State::Ok },
                    "v_wąż ≤ 20 m/s — powyżej wąż jest za cienki i dławi silnik",
                );
                kv(
                    ui,
                    "Opór przepływu",
                    format!(
                        "Re {:.0}, λ {:.4} ({})",
                        h.re,
                        h.lambda_f,
                        match h.friction_model {
                            FrictionModel::Blasius => "Blasius",
                            FrictionModel::BlasiusExtrapolated => "Blasius poza zakresem",
                            FrictionModel::Laminar => "laminarny",
                            FrictionModel::NoFlow => "brak przepływu",
                        }
                    ),
                    "Liczba Reynoldsa i współczynnik tarcia w wężu",
                );
                kv(ui, "Obliczenia zbieżne po", format!("{} iteracjach{}", s.iterations, if s.converged { "" } else { " (BRAK zbieżności)" }), "spec. D11");
            });

            section(ui, "Moment i moc (wzory 12–13, 16)");
            Grid::new("res_perf").num_columns(2).striped(true).show(ui, |ui| match r.performance {
                Some(p) => {
                    kv(ui, "Moment przy zablokowanym wale", fmt::torque(p.m_stall), "M_stall — największy moment (wzór 12)");
                    kv(ui, "Moment przy ruszaniu", fmt::torque(p.m_start), "M_start — tyle trzeba, żeby ruszył spod obciążenia (wzór 13)");
                    kv(ui, "Moment roboczy", fmt::torque(p.m_rob), "M_rob — przy obrotach największej mocy (wzór 13)");
                    kv(ui, "Moc maksymalna", fmt::watt(p.p_max), "P_max przy n_opt (wzór 16)");
                    kv(ui, "Moment zjadany przez tarcie", fmt::torque(p.m_friction_static), "p_th·η·V_g/2π");
                }
                None => kv_state(ui, "Silnik", "nie ruszy: ciśnienie przy silniku ≤ ciśnienie startowe", State::Bad, "p_rob ≤ p_th (wzór 12)"),
            });
        });

        if let Some(perf) = r.performance {
            section(ui, "Moment i moc w funkcji obrotów");
            plots::characteristic(ui, &perf, 260.0);

            section(ui, "Co się dzieje przy innym ciśnieniu (wzory 22–24)");
            ui.horizontal(|ui| {
                ui.label("Zakres p_rob:");
                ui.add(egui::DragValue::new(&mut app.sweep_from_bar).range(0.0..=app.sweep_to_bar).speed(0.05).suffix(" bar"));
                ui.label("—");
                ui.add(egui::DragValue::new(&mut app.sweep_to_bar).range(app.sweep_from_bar..=12.0).speed(0.05).suffix(" bar"));
                ui.weak(format!("p_nom = p_rob = {} (spec. D13)", fmt::bar(r.supply.p_rob)));
            });
            match r.pressure_sweep(app.sweep_from_bar * 1e5, app.sweep_to_bar * 1e5, 81) {
                Ok(sweep) => {
                    plots::pressure_sweep(ui, &sweep, r.supply.p_rob, r.input.motor.coeffs.p_th, 240.0);
                    Grid::new("sweep_tab").num_columns(5).striped(true).show(ui, |ui| {
                        for h in ["p_rob", "M_stall", "M_rob", "n₀", "P_max"] {
                            ui.strong(h);
                        }
                        ui.end_row();
                        for p_bar in [2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0] {
                            let sp = pvm_core::physics::scaling::scale_point(&perf, r.supply.p_rob, r.input.motor.coeffs.p_th, p_bar * 1e5);
                            ui.monospace(format!("{p_bar:.0} bar"));
                            ui.monospace(fmt::torque(sp.m_stall));
                            ui.monospace(fmt::torque(sp.m_rob));
                            ui.monospace(fmt::rpm(sp.n0_rpm));
                            ui.monospace(if sp.runs { fmt::watt(sp.p_max) } else { "nie rusza".into() });
                            ui.end_row();
                        }
                    });
                }
                Err(e) => {
                    ui.label(format!("Brak krzywej: {e}"));
                }
            }
        }
    });
}

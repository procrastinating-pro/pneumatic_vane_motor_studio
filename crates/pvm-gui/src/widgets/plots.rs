//! Wykresy: charakterystyka M(n), P(n) i wrażliwość na ciśnienie.

use egui::{Color32, Ui};

use crate::theme;
use egui_plot::{Legend, Line, LineStyle, Plot, Points, VLine};
use pvm_core::SweepPoint;
use pvm_core::physics::performance::Performance;

const C_TORQUE: Color32 = theme::AMBER;
const C_POWER: Color32 = theme::CYAN;
const C_SPEED: Color32 = theme::OK;
const C_MARK: Color32 = theme::ERR;

pub fn characteristic(ui: &mut Ui, perf: &Performance, height: f32) {
    let curve = perf.curve(121);
    let m: Vec<[f64; 2]> = curve.iter().map(|p| [p.n_rpm, p.torque * 1e3]).collect();
    let pw: Vec<[f64; 2]> = curve.iter().map(|p| [p.n_rpm, p.power]).collect();
    ui.columns(2, |cols| {
        Plot::new("plot_mn")
            .height(height)
            .legend(Legend::default())
            .x_axis_label("n [obr/min]")
            .y_axis_label("M [mNm]")
            .include_y(0.0)
            .allow_scroll(false)
            .show(&mut cols[0], |pu| {
                pu.line(Line::new("M(n)", m).color(C_TORQUE).width(2.5));
                pu.vline(
                    VLine::new("n_opt = 0.5·n₀", perf.n_opt_rpm)
                        .color(C_MARK)
                        .style(LineStyle::dashed_dense()),
                );
                pu.points(
                    Points::new("M_rob", vec![[perf.n_opt_rpm, perf.m_rob * 1e3]])
                        .color(C_MARK)
                        .radius(5.0),
                );
                pu.points(
                    Points::new("M_start", vec![[0.0, perf.m_start * 1e3]])
                        .color(theme::STEEL)
                        .radius(4.0),
                );
            });
        Plot::new("plot_pn")
            .height(height)
            .legend(Legend::default())
            .x_axis_label("n [obr/min]")
            .y_axis_label("P [W]")
            .include_y(0.0)
            .allow_scroll(false)
            .show(&mut cols[1], |pu| {
                pu.line(Line::new("P(n)", pw).color(C_POWER).width(2.5));
                pu.vline(
                    VLine::new("n_opt = 0.5·n₀", perf.n_opt_rpm)
                        .color(C_MARK)
                        .style(LineStyle::dashed_dense()),
                );
                pu.points(
                    Points::new("P_max", vec![[perf.n_opt_rpm, perf.p_max]])
                        .color(C_MARK)
                        .radius(5.0),
                );
            });
    });
}

pub fn pressure_sweep(ui: &mut Ui, sweep: &[SweepPoint], p_design: f64, p_th: f64, height: f32) {
    let pts = |f: &dyn Fn(&SweepPoint) -> f64| -> Vec<[f64; 2]> {
        sweep.iter().map(|s| [s.p * 1e-5, f(s)]).collect()
    };
    ui.columns(2, |cols| {
        Plot::new("plot_sweep_abs")
            .height(height)
            .legend(Legend::default())
            .x_axis_label("p_rob [bar]")
            .y_axis_label("M_rob [mNm] / P_max [W]")
            .include_y(0.0)
            .allow_scroll(false)
            .show(&mut cols[0], |pu| {
                pu.line(Line::new("M_rob [mNm]", pts(&|s| s.m_rob * 1e3)).color(C_TORQUE).width(2.0));
                pu.line(Line::new("P_max [W]", pts(&|s| s.p_max)).color(C_POWER).width(2.0));
                pu.vline(VLine::new("punkt projektowy", p_design * 1e-5).color(C_MARK).style(LineStyle::dashed_dense()));
                pu.vline(VLine::new("p_th", p_th * 1e-5).color(theme::TEXT_DIM).style(LineStyle::dotted_dense()));
            });
        Plot::new("plot_sweep_k")
            .height(height)
            .legend(Legend::default())
            .x_axis_label("p_rob [bar]")
            .y_axis_label("współczynnik [-]")
            .include_y(0.0)
            .allow_scroll(false)
            .show(&mut cols[1], |pu| {
                pu.line(Line::new("k_M (moment)", pts(&|s| s.k_m)).color(C_TORQUE).width(2.0));
                pu.line(Line::new("k_n (obroty)", pts(&|s| s.k_n)).color(C_SPEED).width(2.0));
                pu.line(Line::new("k_P (moc)", pts(&|s| s.k_p)).color(C_POWER).width(2.0));
                pu.vline(VLine::new("punkt projektowy", p_design * 1e-5).color(C_MARK).style(LineStyle::dashed_dense()));
            });
    });
}

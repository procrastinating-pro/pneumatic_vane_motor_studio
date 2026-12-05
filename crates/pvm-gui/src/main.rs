//! Pneumatic Vane Motor Studio — aplikacja desktopowa.

mod app;
mod devshot;
mod export;
mod fmt;
mod model3d;
mod probe;
mod tabs;
mod theme;
mod widgets;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Pneumatic Vane Motor Studio")
            .with_inner_size([1560.0, 980.0])
            .with_min_inner_size([1100.0, 700.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Pneumatic Vane Motor Studio",
        options,
        Box::new(|cc| Ok(Box::new(app::PvmApp::new(cc)))),
    )
}

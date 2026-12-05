//! Diagnostyczny zrzut ekranu: `PVM_SCREENSHOT=plik.ppm [PVM_TAB=0..4] pvm-gui`
//! robi zrzut okna po ustabilizowaniu układu, zapisuje PPM i zamyka aplikację.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub struct DevShot {
    path: String,
    frame: u32,
    requested: bool,
    done: Arc<AtomicBool>,
}

impl DevShot {
    pub fn from_env() -> Option<Self> {
        let path = std::env::var("PVM_SCREENSHOT").ok()?;
        Some(Self { path, frame: 0, requested: false, done: Arc::new(AtomicBool::new(false)) })
    }

    pub fn tab_index() -> Option<usize> {
        std::env::var("PVM_TAB").ok()?.parse().ok()
    }

    pub fn tick(&mut self, ctx: &egui::Context) {
        self.frame += 1;
        if self.done.load(Ordering::Relaxed) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if self.frame > std::env::var("PVM_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(15) && !self.requested {
            self.requested = true;
            let path = self.path.clone();
            let done = Arc::clone(&self.done);
            ctx.request_screenshot(move |img| {
                let [w, h] = img.resolution();
                let mut data = format!("P6\n{w} {h}\n255\n").into_bytes();
                for px in img.pixels() {
                    data.extend_from_slice(&[px.r(), px.g(), px.b()]);
                }
                if let Err(e) = std::fs::write(&path, data) {
                    eprintln!("zrzut {path}: {e}");
                }
                done.store(true, Ordering::Relaxed);
            });
        }
        ctx.request_repaint();
    }
}

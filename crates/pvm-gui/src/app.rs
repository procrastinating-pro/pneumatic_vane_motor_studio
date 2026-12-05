//! Stan aplikacji, układ paneli, akcje plikowe i przeliczanie na żywo.

use std::path::PathBuf;
use std::time::Instant;

use egui::{Key, KeyboardShortcut, Modifiers, RichText};
use pvm_core::empirical::Lubrication;
use pvm_core::input::PlanetarySpec;
use pvm_core::{DesignInput, DesignReport, LoadInput, Preset, PvmError, Severity, design};

use crate::export::{self, JobPoll, ReportKind, StlJob};
use crate::theme::{self, State};
use crate::widgets::{cross_section::SectionView, diagnostics_panel, inputs_panel};
use crate::{fmt, tabs};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Motor,
    Gearbox,
    Parts,
    Dfm,
    Bench,
    View3d,
}

impl Tab {
    const ALL: [Tab; 6] = [Tab::Motor, Tab::Gearbox, Tab::View3d, Tab::Parts, Tab::Dfm, Tab::Bench];
    fn label(self) -> &'static str {
        match self {
            Tab::Motor => "Projekt silnika",
            Tab::Gearbox => "Przekładnia",
            Tab::Parts => "Części & BOM",
            Tab::Dfm => "DFM H2D / Saturn",
            Tab::Bench => "Stanowisko & eksport",
            Tab::View3d => "Podgląd 3D",
        }
    }
}

/// Stan zakładki stanowiska testowego.
pub struct BenchState {
    pub arm_length: f64,
    pub scale_mass_g: f64,
    pub brake_radius: f64,
    pub m1_g: f64,
    pub f2_n: f64,
    pub measured_rpm: f64,
}

impl Default for BenchState {
    fn default() -> Self {
        Self {
            arm_length: 0.100,
            scale_mass_g: 100.0,
            brake_radius: 0.020,
            m1_g: 1000.0,
            f2_n: 2.0,
            measured_rpm: 4000.0,
        }
    }
}

/// Akcja wywołana z menu, skrótu albo przycisku — wykonywana po narysowaniu klatki.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Open,
    Save,
    SaveAs,
    Export(ReportKind),
    ExportStl,
    OpenStlFolder,
}

pub struct StatusMsg {
    pub text: String,
    pub state: State,
    pub at: Instant,
}

pub struct PvmApp {
    pub input: DesignInput,
    pub report: Result<DesignReport, PvmError>,
    /// Ostatni poprawny raport — rysujemy go, gdy bieżące wejście jest błędne.
    pub last_ok: Option<DesignReport>,
    pub tab: Tab,
    pub lubrication: Lubrication,
    pub load: LoadInput,
    pub path_a_enabled: bool,
    pub gearbox_backup: PlanetarySpec,
    pub gearbox_next_backup: Vec<PlanetarySpec>,
    /// Zadane przełożenie całkowite (dobór stopni).
    pub gear_target: f64,
    /// Najmniejszy moduł i szerokość kół dopuszczone w doborze [m].
    pub gear_min_module: f64,
    pub gear_min_bw: f64,
    /// Dobór przy każdej zmianie celu.
    pub gear_auto: bool,
    pub gear_auto_once: bool,
    pub gear_synth_error: Option<String>,
    /// Stopień pokazany na schemacie.
    pub gear_stage_view: usize,
    pub sweep_from_bar: f64,
    pub sweep_to_bar: f64,
    pub view: SectionView,
    /// Przeliczenia do dynamicznych stref suwaków.
    pub probes: crate::probe::Probes,
    /// Wyszukiwanie wykonalnych wariantów.
    pub variants: crate::widgets::variants::VariantSearch,
    pub gear_view: crate::widgets::gear_schematic::GearView,
    pub bench: BenchState,
    /// Plik bieżącego projektu (po „Zapisz”/„Otwórz”).
    pub project_path: Option<PathBuf>,
    /// Wejście w chwili ostatniego zapisu — do wykrycia niezapisanych zmian.
    pub saved_input: Option<DesignInput>,
    pub status: Option<StatusMsg>,
    pub stl_job: Option<StlJob>,
    /// Podgląd 3D przebudowuje model sam, gdy parametry się zmienią.
    pub auto_model: bool,
    /// Dla jakich danych ostatnio uruchomiono auto-przebudowę (bez pętli przy błędzie).
    pub auto_built_for: Option<DesignInput>,
    /// Kiedy ostatnio zmieniono dane (auto-przebudowa czeka, aż przestaniesz przesuwać).
    pub input_changed_at: std::time::Instant,
    pub last_stl_dir: Option<PathBuf>,
    pub stl_log: String,
    pub viewer: crate::widgets::viewer3d::ViewerState,
    pub model: Option<crate::model3d::Model>,
    pub model_current: bool,
    pub model_error: Option<String>,
    /// Wejście, dla którego ostatnio szukano modelu (unikamy czytania dysku co klatkę).
    model_for: Option<DesignInput>,
    pending: Vec<Action>,
    title_cache: String,
    devshot: Option<crate::devshot::DevShot>,
}

impl PvmApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply(&cc.egui_ctx);
        let input = DesignInput::preset(Preset::Standard);
        let gearbox_backup = input.gearbox.clone().unwrap_or_else(default_gearbox);
        let mut app = Self {
            input,
            report: Err(PvmError::invalid("init", "")),
            last_ok: None,
            tab: Tab::Motor,
            lubrication: Lubrication::Dry,
            load: LoadInput::new(0.8, 1100.0),
            path_a_enabled: true,
            gearbox_next_backup: Vec::new(),
            gear_target: 4.0,
            gear_min_module: gearbox_backup.module,
            gear_min_bw: gearbox_backup.b_w,
            gear_auto: true,
            gear_auto_once: false,
            gear_synth_error: None,
            gear_stage_view: 0,
            gearbox_backup,
            sweep_from_bar: 2.0,
            sweep_to_bar: 8.0,
            view: SectionView::default(),
            probes: crate::probe::Probes::default(),
            variants: Default::default(),
            gear_view: Default::default(),
            bench: BenchState::default(),
            project_path: None,
            saved_input: None,
            status: None,
            stl_job: None,
            auto_model: true,
            auto_built_for: None,
            input_changed_at: std::time::Instant::now(),
            last_stl_dir: None,
            stl_log: String::new(),
            viewer: Default::default(),
            model: None,
            model_current: false,
            model_error: None,
            model_for: None,
            pending: Vec::new(),
            title_cache: String::new(),
            devshot: crate::devshot::DevShot::from_env(),
        };
        app.recompute();
        // `pvm-gui projekt.json` — otwiera projekt od razu
        if let Some(path) = std::env::args().nth(1).filter(|a| a.ends_with(".json")) {
            app.open_project(PathBuf::from(path));
        }
        if let Some(i) = std::env::var("PVM_GEAR_I").ok().and_then(|v| v.parse::<f64>().ok()) {
            app.gear_target = i;
            app.recompute();
            crate::tabs::gearbox::run_synthesis(&mut app);
            app.recompute();
        }
        if std::env::var("PVM_ANIM").is_ok() {
            app.gear_view.animate = true;
            app.view.animate = true;
        }
        if let Ok(v) = std::env::var("PVM_VIEW") {
            app.viewer.section = v.contains("section");
            app.viewer.ghost_housing = v.contains("ghost");
            if v.contains("explode") {
                app.viewer.explode = 0.8;
            }
        }
        if let Some(i) = crate::devshot::DevShot::tab_index() {
            app.tab = Tab::ALL.get(i).copied().unwrap_or(Tab::Motor);
        }
        app.recompute();
        app
    }

    /// Ustawienia auto-doboru przekładni (None = wyłączony albo brak przekładni).
    pub fn auto_gear(&self) -> crate::tabs::gearbox::AutoGear {
        crate::tabs::gearbox::AutoGear { target: self.gear_target, min_module: self.gear_min_module, min_bw: self.gear_min_bw }
    }

    pub fn recompute(&mut self) {
        self.input_changed_at = std::time::Instant::now();
        self.report = design(&self.input);
        if let Ok(r) = &self.report {
            self.last_ok = Some(r.clone());
        }
    }

    pub fn set_input(&mut self, input: DesignInput) {
        if let Some(g) = &input.gearbox {
            self.gearbox_backup = g.clone();
            self.gearbox_next_backup = input.gearbox_next.clone();
            self.gear_min_module = g.module;
            self.gear_min_bw = g.b_w;
            self.gear_target = input.gear_stages().iter().map(|s| 1.0 + f64::from(s.z_r) / f64::from(s.z_s)).product();
        }
        self.gear_synth_error = None;
        self.gear_stage_view = 0;
        self.input = input;
        self.recompute();
        if let Ok(r) = &self.report {
            if let Some(g) = &r.gearbox {
                self.load = LoadInput::new(g.m_out_rob.unwrap_or(0.5), g.n_out_rpm.round());
            } else if let Some(perf) = r.performance {
                self.load = LoadInput::new(perf.m_rob, perf.n_opt_rpm.round());
            }
        }
    }

    pub fn load_preset(&mut self, p: Preset) {
        self.set_input(DesignInput::preset(p));
        self.project_path = None;
        self.saved_input = None;
    }

    /// Raport do rysowania: bieżący albo ostatni poprawny.
    pub fn shown_report(&self) -> Option<&DesignReport> {
        self.report.as_ref().ok().or(self.last_ok.as_ref())
    }

    /// Wynik ścieżki A dla bieżącego obciążenia (jeśli włączona i projekt poprawny).
    pub fn path_a_report(&self) -> Option<pvm_core::LoadReport> {
        if !self.path_a_enabled {
            return None;
        }
        let r = self.report.as_ref().ok()?;
        pvm_core::requirements_from_load(r, &self.load).ok()
    }

    /// Odszukuje i wczytuje model 3D pasujący do bieżącego projektu (po zmianie wejścia).
    pub fn refresh_model(&mut self) {
        if self.model_for.as_ref() == Some(&self.input) {
            return;
        }
        self.model_for = Some(self.input.clone());
        self.model_error = None;
        let Some(root) = export::project_root() else {
            self.model = None;
            return;
        };
        match crate::model3d::find_build_dir(&root, &self.input) {
            Some((dir, current)) => {
                self.model_current = current;
                match crate::model3d::load_model(&dir) {
                    Ok(m) => self.model = Some(m),
                    Err(e) => {
                        self.model = None;
                        self.model_error = Some(format!("Nie można wczytać modelu: {e}"));
                    }
                }
            }
            None => {
                self.model = None;
                self.model_current = false;
            }
        }
    }

    pub fn request(&mut self, a: Action) {
        self.pending.push(a);
    }

    pub fn is_dirty(&self) -> bool {
        self.saved_input.as_ref() != Some(&self.input)
    }

    fn notify(&mut self, text: impl Into<String>, state: State) {
        self.status = Some(StatusMsg { text: text.into(), state, at: Instant::now() });
    }

    /// Wczytuje projekt JSON (menu PLIK albo argument wiersza poleceń).
    pub fn open_project(&mut self, path: PathBuf) {
        match export::load_project(&path) {
            Ok(input) => {
                self.set_input(input.clone());
                self.saved_input = Some(input);
                self.notify(format!("Wczytano {}", path.display()), State::Ok);
                self.project_path = Some(path);
            }
            Err(e) => self.notify(format!("Błąd odczytu: {e}"), State::Bad),
        }
    }

    // ------------------------------------------------------------ akcje
    fn run_action(&mut self, a: Action) {
        match a {
            Action::Open => {
                if let Some(path) = export::ask_open_project() {
                    self.open_project(path);
                }
            }
            Action::Save | Action::SaveAs => {
                let path = match (&self.project_path, a) {
                    (Some(p), Action::Save) => Some(p.clone()),
                    _ => export::ask_save(
                        "Zapisz projekt PVM",
                        &format!("{}.json", export::slug(&self.input.name)),
                        ("Projekt PVM (JSON)", "json"),
                    ),
                };
                if let Some(path) = path {
                    match export::save_project(&path, &self.input) {
                        Ok(()) => {
                            self.saved_input = Some(self.input.clone());
                            self.notify(format!("Zapisano {}", path.display()), State::Ok);
                            self.project_path = Some(path);
                        }
                        Err(e) => self.notify(format!("Błąd zapisu: {e}"), State::Bad),
                    }
                }
            }
            Action::Export(kind) => {
                let Some(r) = self.report.as_ref().ok() else {
                    self.notify("Eksport niemożliwy — dane wejściowe są błędne", State::Bad);
                    return;
                };
                if let Some(path) = export::ask_save(kind.label(), &kind.suggested(&self.input.name), kind.filter()) {
                    let res = export::save_report(&path, kind, r);
                    match res {
                        Ok(()) => self.notify(format!("{} → {}", kind.label(), path.display()), State::Ok),
                        Err(e) => self.notify(format!("Błąd eksportu: {e}"), State::Bad),
                    }
                }
            }
            Action::ExportStl => {
                if self.stl_job.is_some() {
                    return;
                }
                if self.report.is_err() {
                    self.notify("Eksport STL niemożliwy — dane wejściowe są błędne", State::Bad);
                    return;
                }
                match StlJob::start(&self.input) {
                    Ok(job) => {
                        self.notify(format!("Generuję model 3D „{}”…", job.name), State::Warn);
                        self.stl_log.clear();
                        self.stl_job = Some(job);
                    }
                    Err(e) => self.notify(format!("Eksport STL: {e}"), State::Bad),
                }
            }
            Action::OpenStlFolder => {
                if let Some(dir) = self.last_stl_dir.clone() {
                    if let Err(e) = export::open_folder(&dir.join("stl")) {
                        self.notify(format!("Nie można otworzyć folderu: {e}"), State::Bad);
                    }
                }
            }
        }
    }

    fn poll_stl(&mut self, ctx: &egui::Context) {
        let Some(job) = &self.stl_job else { return };
        match job.poll() {
            JobPoll::Running => ctx.request_repaint_after(std::time::Duration::from_millis(250)),
            JobPoll::Done(res) => {
                let secs = job.started.elapsed().as_secs();
                let dir = job.out_dir.clone();
                self.stl_job = None;
                match res {
                    Ok(log) => {
                        self.stl_log = log;
                        self.notify(format!("Model 3D gotowy ({secs} s) → {}", dir.join("stl").display()), State::Ok);
                        self.last_stl_dir = Some(dir);
                        self.model_for = None; // wymuś ponowne wczytanie podglądu 3D
                    }
                    Err(e) => {
                        self.stl_log = e;
                        self.notify("Eksport STL nie powiódł się — szczegóły w zakładce Stanowisko & eksport", State::Bad);
                    }
                }
            }
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let cmd = Modifiers::COMMAND;
        let sc = |m: Modifiers, k: Key| KeyboardShortcut::new(m, k);
        let (save_as, save, open, export) = ctx.input_mut(|i| {
            (
                i.consume_shortcut(&sc(cmd | Modifiers::SHIFT, Key::S)),
                i.consume_shortcut(&sc(cmd, Key::S)),
                i.consume_shortcut(&sc(cmd, Key::O)),
                i.consume_shortcut(&sc(cmd, Key::E)),
            )
        });
        if save_as {
            self.request(Action::SaveAs);
        } else if save {
            self.request(Action::Save);
        }
        if open {
            self.request(Action::Open);
        }
        if export {
            self.request(Action::Export(ReportKind::Markdown));
        }
    }

    fn update_title(&mut self, ctx: &egui::Context) {
        let file = self
            .project_path
            .as_ref()
            .and_then(|p| p.file_name())
            .map_or_else(|| self.input.name.clone(), |f| f.to_string_lossy().into_owned());
        let title = format!("{}{} — Pneumatic Vane Motor Studio", if self.is_dirty() { "● " } else { "" }, file);
        if title != self.title_cache {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title_cache = title;
        }
    }

    // ------------------------------------------------------------ górny pasek
    fn top_bar(&mut self, ui: &mut egui::Ui, changed: &mut bool) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("PVM").monospace().size(20.0).strong().color(theme::AMBER));
            ui.label(RichText::new("STUDIO").monospace().size(20.0).color(theme::STEEL));
            ui.separator();

            ui.menu_button(RichText::new("PLIK").strong(), |ui| {
                if ui.button("Otwórz projekt…   Ctrl+O").clicked() {
                    self.request(Action::Open);
                    ui.close();
                }
                if ui.button("Zapisz            Ctrl+S").clicked() {
                    self.request(Action::Save);
                    ui.close();
                }
                if ui.button("Zapisz jako…      Ctrl+Shift+S").clicked() {
                    self.request(Action::SaveAs);
                    ui.close();
                }
                ui.separator();
                for k in [ReportKind::Markdown, ReportKind::BomCsv, ReportKind::DfmCsv] {
                    let hint = if k == ReportKind::Markdown { "   Ctrl+E" } else { "" };
                    if ui.button(format!("Eksport: {}…{hint}", k.label())).clicked() {
                        self.request(Action::Export(k));
                        ui.close();
                    }
                }
                if ui.add_enabled(self.stl_job.is_none(), egui::Button::new("Eksport: model 3D (STL)")).clicked() {
                    self.request(Action::ExportStl);
                    ui.close();
                }
            });
            ui.menu_button(RichText::new("PRESET").strong(), |ui| {
                for p in Preset::ALL {
                    if ui.button(p.label()).clicked() {
                        self.load_preset(p);
                        ui.close();
                    }
                }
                ui.separator();
                if ui
                    .button("Parametryczny (proporcje dla bieżącej D_ext)")
                    .on_hover_text("Proporcje i współczynniki domyślne dla bieżącej D_ext (spec. D1)")
                    .clicked()
                {
                    let keep_gear = self.input.gearbox.clone();
                    let keep_next = std::mem::take(&mut self.input.gearbox_next);
                    self.input = DesignInput::parametric(self.input.motor.d_ext, self.input.supply.p_komp, self.lubrication);
                    self.input.gearbox = keep_gear;
                    self.input.gearbox_next = keep_next;
                    *changed = true;
                    ui.close();
                }
            });
            ui.separator();
            ui.label(RichText::new(&self.input.name).color(theme::TEXT_DIM));
            if self.is_dirty() && self.saved_input.is_some() {
                ui.label(RichText::new("● niezapisane").small().color(theme::WARN));
            }
        });
        ui.add_space(4.0);

        // Odczyty KPI
        ui.horizontal_wrapped(|ui| {
            match &self.report {
                Ok(r) => {
                    let (c, w, _) = severity_counts(r);
                    let (txt, col) = match (c, w) {
                        (0, 0) => ("WYKONALNY".to_string(), theme::OK),
                        (0, w) => (format!("WYKONALNY · {w} UWAG"), theme::OK),
                        (c, _) => (format!("{c} BŁ. KRYT."), theme::ERR),
                    };
                    theme::readout(ui, "STATUS", &txt, col);
                    match r.performance {
                        Some(p) => {
                            theme::readout(ui, "M_STALL", &fmt::torque(p.m_stall), theme::AMBER);
                            theme::readout(ui, "M_ROB", &fmt::torque(p.m_rob), theme::AMBER);
                            theme::readout(ui, "n₀", &fmt::rpm(p.n0_rpm), theme::TEXT);
                            theme::readout(ui, "P_MAX", &fmt::watt(p.p_max), theme::CYAN);
                        }
                        None => theme::readout(ui, "SILNIK", "NIE RUSZY", theme::ERR),
                    }
                    theme::readout(ui, "p_ROB", &fmt::bar(r.supply.p_rob), theme::TEXT);
                    theme::readout(ui, "Q_AIR", &fmt::lpm(r.supply.q_air), theme::TEXT);
                    if let Some(g) = &r.gearbox {
                        theme::readout(ui, "i / n_OUT", &format!("{:.2} / {:.0}", g.ratio, g.n_out_rpm), theme::TEXT);
                    }
                }
                Err(e) => theme::readout(ui, "BŁĄD WEJŚCIA", &e.to_string(), theme::ERR),
            }
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            for t in Tab::ALL {
                let sel = self.tab == t;
                if ui.selectable_label(sel, theme::tab_text(t.label(), sel)).clicked() {
                    self.tab = t;
                }
            }
        });
    }

    fn status_bar(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if let Ok(r) = &self.report {
                let (c, w, i) = severity_counts(r);
                theme::led(ui, if c > 0 { theme::ERR } else { theme::TEXT_DIM }, format!("BŁĘDY {c}"));
                theme::led(ui, if w > 0 { theme::WARN } else { theme::TEXT_DIM }, format!("UWAGI {w}"));
                theme::led(ui, theme::INFO, format!("INFO {i}"));
            }
            ui.separator();
            if let Some(job) = &self.stl_job {
                ui.spinner();
                ui.label(
                    RichText::new(format!("OpenSCAD: model „{}” … {} s", job.name, job.started.elapsed().as_secs()))
                        .color(theme::WARN),
                );
            } else if let Some(s) = &self.status {
                let fade = s.at.elapsed().as_secs_f32() > 12.0;
                let col = if fade { theme::TEXT_DIM } else { s.state.color() };
                ui.label(RichText::new(&s.text).color(col));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("pvm-core {} · źródło: zwiad.pdf", env!("CARGO_PKG_VERSION")))
                        .small()
                        .color(theme::TEXT_DIM),
                );
            });
        });
    }
}

pub fn default_gearbox() -> PlanetarySpec {
    PlanetarySpec {
        module: 0.7e-3,
        z_s: 15,
        z_p: 15,
        z_r: 45,
        n_p: 3,
        b_w: 10e-3,
        material: pvm_core::materials::GearMaterial::Pa12Cf,
        eta_g: 0.88,
    }
}

fn severity_counts(r: &DesignReport) -> (usize, usize, usize) {
    let count = |s: Severity| r.diagnostics.iter().filter(|d| d.severity == s).count();
    (count(Severity::CriticalError), count(Severity::Warning), count(Severity::Info))
}

impl eframe::App for PvmApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let mut changed = false;
        let mut motor_changed = false;
        self.shortcuts(&ctx);
        self.poll_stl(&ctx);

        egui::Panel::top("top_bar")
            .frame(theme::bar_frame().inner_margin(egui::Margin { left: 0, right: 0, top: 0, bottom: 6 }))
            .show(ui, |ui| {
                theme::hazard_stripe(ui, 5.0);
                egui::Frame::new().inner_margin(egui::Margin::symmetric(10, 0)).show(ui, |ui| {
                    self.top_bar(ui, &mut changed);
                });
            });

        egui::Panel::bottom("status_bar")
            .frame(theme::bar_frame())
            .exact_size(32.0)
            .show(ui, |ui| self.status_bar(ui));

        egui::Panel::bottom("diagnostics")
            .frame(theme::side_frame())
            .resizable(true)
            .default_size(160.0)
            .min_size(60.0)
            .show(ui, |ui| {
                diagnostics_panel::show(ui, &self.report, self.path_a_report().as_ref());
            });

        egui::Panel::left("inputs")
            .frame(theme::side_frame())
            .resizable(true)
            .default_size(410.0)
            .min_size(330.0)
            .show(ui, |ui| {
                // przy auto-doborze sondy też dobierają przekładnię w każdym punkcie
                self.probes.poll(ui.ctx());
                let auto = (self.gear_auto && self.input.gearbox.is_some()).then(|| self.auto_gear());
                self.probes.set_auto(auto);
                motor_changed = inputs_panel::show(
                    ui,
                    &mut self.input,
                    &mut self.lubrication,
                    self.last_ok.as_ref(),
                    &mut self.probes,
                    &mut self.variants,
                    auto,
                );
            });
        // Zmiana silnika przy auto-doborze: przekładnia nadąża za nowym korpusem/momentem.
        if motor_changed && self.gear_auto && self.input.gearbox.is_some() {
            self.recompute();
            crate::tabs::gearbox::run_synthesis(self);
        }
        changed |= motor_changed;

        egui::CentralPanel::default().frame(theme::central_frame()).show(ui, |ui| match self.tab {
            Tab::Motor => tabs::motor::show(ui, self),
            Tab::Gearbox => changed |= tabs::gearbox::show(ui, self),
            Tab::Parts => tabs::parts::show(ui, self),
            Tab::Dfm => tabs::dfm::show(ui, self),
            Tab::Bench => tabs::bench::show(ui, self),
            Tab::View3d => tabs::view3d::show(ui, self),
        });

        if changed {
            self.recompute();
        }
        for a in std::mem::take(&mut self.pending) {
            self.run_action(a);
        }
        self.update_title(&ctx);
        if let Some(d) = &mut self.devshot {
            d.tick(&ctx);
        }
    }
}

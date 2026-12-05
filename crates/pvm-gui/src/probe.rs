//! Dynamiczne strefy suwaków: dla każdego parametru projekt jest przeliczany w kilkudziesięciu
//! punktach zakresu (reszta ustawień bez zmian), a kolor paska w danym miejscu to wynik
//! diagnostyki w tym punkcie. Dzięki temu pasek pokazuje, jak ustawić parametr przy
//! *obecnym* projekcie (np. dopuszczalna ścianka zależy od średnicy i ciśnienia).
//!
//! Przy włączonym auto-doborze przekładni w każdym punkcie dobierana jest też przekładnia —
//! tak samo jak robi to aplikacja po zmianie silnika.
//!
//! Pomijane są problemy obecne w całym zakresie suwaka — tego parametru nie da się nimi
//! naprawić ani zepsuć, więc tylko zaciemniałyby obraz.
//!
//! Liczenie idzie w wątku w tle (równolegle na wszystkich rdzeniach), dopiero gdy projekt
//! przez chwilę się nie zmienia; do tego czasu suwak pokazuje poprzedni wynik.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use pvm_core::diagnostics::{DiagCode, Severity};
use pvm_core::{DesignInput, Dim, design};

use crate::tabs::gearbox::{AutoGear, apply_auto};
use crate::theme::State;

/// Liczba punktów próbkowania na suwak.
pub const SAMPLES: usize = 64;
/// Ile projekt musi „odpocząć”, zanim ruszą przeliczenia (żeby nie liczyć w trakcie przeciągania).
const SETTLE: Duration = Duration::from_millis(150);

#[derive(Debug, Clone)]
pub struct Sample {
    pub x: f64,
    pub state: State,
    /// Co się psuje w tym punkcie (najpoważniejsze komunikaty).
    pub why: Vec<String>,
    /// Moc maksymalna [W] i moment utyku [N·m] (gdy silnik rusza).
    pub p_max: Option<f64>,
    pub m_stall: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct Probe {
    pub samples: Vec<Sample>,
    /// Największa moc w zakresie — do skalowania linii mocy.
    pub p_peak: f64,
    /// Wynik dla wcześniejszego stanu projektu (nowy jeszcze się liczy).
    pub stale: bool,
}

impl Probe {
    /// Próbka najbliższa wartości `x`.
    pub fn at(&self, x: f64) -> Option<&Sample> {
        self.samples.iter().min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs()))
    }
}

/// Jak ustawić parametr w kopii projektu. Wartość suwaka (jednostki wyświetlane) dzieli się
/// przez skalę, żeby dostać SI. Wskaźniki na funkcje — da się je wysłać do wątku.
#[derive(Clone, Copy)]
pub enum Setter {
    Num(fn(&mut DesignInput, f64), f64),
    Ratio(fn(&mut DesignInput, Dim)),
    Explicit(fn(&mut DesignInput, Dim), f64),
}

impl Setter {
    fn apply(&self, input: &mut DesignInput, x: f64) {
        match *self {
            Setter::Num(f, scale) => f(input, x / scale),
            Setter::Ratio(f) => f(input, Dim::Ratio(x)),
            Setter::Explicit(f, scale) => f(input, Dim::Explicit(x / scale)),
        }
    }
}

/// Tożsamość problemu: kod, waga i treść komunikatu bez liczb (np. nazwa łożyska „HK0408”
/// zmienia się z wymiarem — to wciąż ten sam problem).
type Key = (DiagCode, Severity, String);

fn key(code: DiagCode, sev: Severity, msg: &str) -> Key {
    let template: String = msg.chars().filter(|c| !c.is_ascii_digit() && *c != '.' && *c != '-').collect();
    (code, sev, template)
}

fn worst(a: State, b: State) -> State {
    let rank = |s: State| match s {
        State::Ok => 0,
        State::Warn => 1,
        State::Bad => 2,
    };
    if rank(b) > rank(a) { b } else { a }
}

/// Przelicza projekt w `SAMPLES` punktach `[lo, hi]`. `cancel` = przerwij (projekt się zmienił).
pub fn compute(
    base: &DesignInput,
    auto: Option<&AutoGear>,
    lo: f64,
    hi: f64,
    set: Setter,
    cancel: &dyn Fn() -> bool,
) -> Option<Probe> {
    let n = SAMPLES;
    let mut runs: Vec<(f64, Result<pvm_core::DesignReport, String>)> = Vec::with_capacity(n);
    for i in 0..n {
        if cancel() {
            return None;
        }
        let x = lo + (hi - lo) * i as f64 / (n - 1) as f64;
        let mut input = base.clone();
        set.apply(&mut input, x);
        if let Some(ag) = auto {
            apply_auto(&mut input, ag);
        }
        runs.push((x, design(&input).map_err(|e| e.to_string())));
    }

    // problemy obecne we wszystkich poprawnych przebiegach
    let mut invariant: Option<HashSet<Key>> = None;
    for (_, r) in &runs {
        if let Ok(r) = r {
            let keys: HashSet<Key> = r.diagnostics.iter().map(|d| key(d.code, d.severity, &d.message)).collect();
            invariant = Some(match invariant {
                None => keys,
                Some(acc) => acc.intersection(&keys).cloned().collect(),
            });
        }
    }
    let invariant = invariant.unwrap_or_default();

    let samples: Vec<Sample> = runs
        .into_iter()
        .map(|(x, r)| match r {
            Err(e) => Sample { x, state: State::Bad, why: vec![e], p_max: None, m_stall: None },
            Ok(r) => {
                let mut state = State::Ok;
                let mut by_sev: Vec<(Severity, String)> = r
                    .diagnostics
                    .iter()
                    .filter(|d| d.severity != Severity::Info)
                    .filter(|d| !invariant.contains(&key(d.code, d.severity, &d.message)))
                    .map(|d| (d.severity, d.message.clone()))
                    .collect();
                for (s, _) in &by_sev {
                    state = worst(state, if *s == Severity::CriticalError { State::Bad } else { State::Warn });
                }
                by_sev.sort_by_key(|e| std::cmp::Reverse(e.0));
                let why = by_sev.into_iter().take(3).map(|(_, m)| m).collect();
                let p = r.performance;
                Sample { x, state, why, p_max: p.map(|p| p.p_max), m_stall: p.map(|p| p.m_stall) }
            }
        })
        .collect();
    let p_peak = samples.iter().filter_map(|s| s.p_max).fold(0.0, f64::max);
    Some(Probe { samples, p_peak, stale: false })
}

struct Request {
    key: String,
    lo: f64,
    hi: f64,
    set: Setter,
}

type Batch = (u64, Vec<(String, Probe)>);

/// Sondy dla bieżącego projektu, liczone w tle.
pub struct Probes {
    input: Option<DesignInput>,
    auto: Option<AutoGear>,
    changed_at: Instant,
    /// Ostatnie wyniki (mogą być nieaktualne — wtedy `stale`).
    results: HashMap<String, Probe>,
    /// Klucze policzone dla bieżącego stanu.
    fresh: HashSet<String>,
    /// Zamówione w tej klatce, jeszcze niepoliczone.
    wanted: HashMap<String, Request>,
    /// Numer stanu projektu — wątek przerywa pracę, gdy się zmieni.
    generation: Arc<AtomicU64>,
    running: bool,
    tx: Sender<Batch>,
    rx: Receiver<Batch>,
}

impl Default for Probes {
    fn default() -> Self {
        let (tx, rx) = channel();
        Self {
            input: None,
            auto: None,
            changed_at: Instant::now(),
            results: HashMap::new(),
            fresh: HashSet::new(),
            wanted: HashMap::new(),
            generation: Arc::new(AtomicU64::new(0)),
            running: false,
            tx,
            rx,
        }
    }
}

impl Probes {
    /// Auto-dobór przekładni stosowany w każdym punkcie sondy (jak w aplikacji).
    pub fn set_auto(&mut self, auto: Option<AutoGear>) {
        if self.auto != auto {
            self.auto = auto;
            self.invalidate();
        }
    }

    fn invalidate(&mut self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.fresh.clear();
        self.running = false;
        self.changed_at = Instant::now();
        for p in self.results.values_mut() {
            p.stale = true;
        }
    }

    /// Wynik sondy (może być nieaktualny), zamawiając przeliczenie, gdy trzeba.
    pub fn get(&mut self, base: &DesignInput, id: &str, lo: f64, hi: f64, set: Setter) -> Option<&Probe> {
        if self.input.as_ref() != Some(base) {
            self.input = Some(base.clone());
            self.invalidate();
        }
        let key = format!("{id}|{lo}|{hi}");
        if !self.fresh.contains(&key) {
            self.wanted.insert(key.clone(), Request { key: key.clone(), lo, hi, set });
        }
        self.results.get(&key)
    }

    /// Raz na klatkę: odbiera wyniki i uruchamia nowe przeliczenia.
    pub fn poll(&mut self, ctx: &egui::Context) {
        let gen_now = self.generation.load(Ordering::SeqCst);
        while let Ok((g, batch)) = self.rx.try_recv() {
            if g == gen_now {
                for (k, p) in batch {
                    self.fresh.insert(k.clone());
                    self.results.insert(k, p);
                }
                self.running = false;
            }
        }
        let wanted: Vec<Request> = self.wanted.drain().map(|(_, r)| r).filter(|r| !self.fresh.contains(&r.key)).collect();
        if wanted.is_empty() {
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(60));
        if self.running || self.changed_at.elapsed() < SETTLE {
            return;
        }
        let Some(input) = self.input.clone() else { return };
        self.running = true;
        let (auto, tx, generation) = (self.auto, self.tx.clone(), Arc::clone(&self.generation));
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let cancel = || generation.load(Ordering::SeqCst) != gen_now;
            let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(wanted.len()).max(1);
            let chunk = wanted.len().div_ceil(threads);
            let results: Vec<(String, Probe)> = std::thread::scope(|sc| {
                let handles: Vec<_> = wanted
                    .chunks(chunk)
                    .map(|part| {
                        let (input, cancel) = (&input, &cancel);
                        sc.spawn(move || {
                            part.iter()
                                .filter_map(|r| compute(input, auto.as_ref(), r.lo, r.hi, r.set, cancel).map(|p| (r.key.clone(), p)))
                                .collect::<Vec<_>>()
                        })
                    })
                    .collect();
                handles.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
            });
            if !cancel() {
                let _ = tx.send((gen_now, results));
                ctx.request_repaint();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pvm_core::Preset;

    type R = Result<(), String>;

    fn run(base: &DesignInput, lo: f64, hi: f64, set: Setter) -> Result<Probe, String> {
        compute(base, None, lo, hi, set, &|| false).ok_or_else(|| "przerwano".to_string())
    }

    #[test]
    fn thin_wall_is_red_and_sensible_wall_is_not() -> R {
        let base = DesignInput::preset(Preset::Standard);
        let p = run(&base, 0.3, 8.0, Setter::Explicit(|i, d| i.motor.wall = d, 1e3))?;
        assert_eq!(p.samples.len(), SAMPLES);
        assert_eq!(p.at(0.3).map(|s| s.state), Some(State::Bad), "{:?}", p.at(0.3));
        assert_ne!(p.at(5.0).map(|s| s.state), Some(State::Bad), "{:?}", p.at(5.0));
        Ok(())
    }

    #[test]
    fn invariant_problems_are_ignored() -> R {
        // STANDARD ma ostrzeżenie o satelitach, którego luz δ_top nie zmienia — nie może
        // pojawiać się na pasku. Ścianka piasty zależy od δ_top, więc zostaje.
        let base = DesignInput::preset(Preset::Standard);
        let p = run(&base, 0.02, 0.40, Setter::Num(|i, v| i.motor.delta_top = v, 1e3))?;
        let s = p.at(0.15).ok_or("brak próbki")?;
        assert!(s.why.iter().all(|w| !w.contains("Satelita")), "{:?}", s.why);
        assert_ne!(s.state, State::Bad);
        assert_eq!(p.at(0.02).map(|s| s.state), Some(State::Bad), "kolizja przy zbyt małym luzie");
        Ok(())
    }

    #[test]
    fn gearbox_follows_body_with_auto() -> R {
        // Z auto-doborem przekładnia nadąża za korpusem — przy Ø50 nie ma problemów z zębami.
        let base = DesignInput::preset(Preset::Standard);
        let ag = AutoGear { target: 4.0, min_module: 0.7e-3, min_bw: 10e-3 };
        let p = compute(&base, Some(&ag), 12.0, 90.0, Setter::Num(|i, v| i.motor.d_ext = v, 1e3), &|| false).ok_or("przerwano")?;
        let s = p.at(50.0).ok_or("brak próbki")?;
        assert!(s.why.iter().all(|w| !w.contains("zęba") && !w.contains("wieńc")), "{:?}", s.why);
        Ok(())
    }

    #[test]
    fn cancel_stops_work() {
        let base = DesignInput::preset(Preset::Standard);
        assert!(compute(&base, None, 0.5, 4.0, Setter::Num(|i, v| i.motor.b_v = v, 1e3), &|| true).is_none());
    }
}

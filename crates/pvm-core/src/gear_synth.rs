//! Dobór przekładni planetarnej (1…N stopni) do zadanego przełożenia całkowitego.
//!
//! Reguły z zwiad.pdf: jeden stopień planetarny ma sensowny zakres i = 3–6 (powyżej —
//! kolejny stopień), Y Lewisa tablicowane dla z = 12–20 (więc z_s ∈ 12…20), N_p ∈ {3, 4},
//! t_rim ≥ 2.2·m, warunki współosiowości, montażu i sąsiedztwa, naprężenie Lewisa
//! przy utyku ≤ σ_dop (wzór 17). Moduł dobierany z szeregu, najmniejszy wystarczający.
//!
//! Szerokość kół b_w: co najmniej jak we wzorze (projekcie); jeśli Lewis wymaga więcej,
//! b_w rośnie (σ ∝ 1/b_w) do granicy B_W_MAX_FACTOR·D_ext. Gdy i to nie wystarcza, dobór
//! zachowuje zadane przełożenie, a przeciążenie zgłasza weryfikacja (ToothShear). Spośród kół o tym samym
//! przełożeniu wybierane jest to o najmniejszym b_w (krótsza przekładnia), potem mniejszy moduł.
//!
//! [ZAŁ.] Zęby satelity z_p ≥ 12 (praktyczne minimum dla druku, poniżej silne podcięcie).
//! [ZAŁ.] b_w ≤ 0.6·D_ext, zaokrąglenie w górę do 0.5 mm.

use std::f64::consts::PI;

use crate::error::PvmError;
use crate::gearbox::{K_F, RIM_FACTOR, SUN_HUB_CRITICAL, SUN_HUB_WARN, k_gamma, lewis_y};
use crate::input::PlanetarySpec;
use crate::path_a::SINGLE_STAGE_RANGE;

/// Szereg modułów [m] (DIN 780, zakres sensowny dla druku).
pub const MODULES: [f64; 8] = [0.5e-3, 0.6e-3, 0.7e-3, 0.8e-3, 1.0e-3, 1.25e-3, 1.5e-3, 2.0e-3];
/// Najwięcej stopni, jakie dobiera program.
pub const MAX_STAGES: usize = 4;
/// Zakres zębów koła słonecznego = zakres tablicy Y Lewisa.
const Z_SUN: (u16, u16) = (12, 20);
/// [ZAŁ.] Najmniej zębów satelity.
const Z_PLANET_MIN: u16 = 12;
const Z_PLANET_MAX: u16 = 80;
/// Dopuszczalny błąd przełożenia całkowitego, przy którym nie szukamy dalej (1 %).
const RATIO_TOL: f64 = 0.01;
/// [ZAŁ.] Najszersze koło względem średnicy korpusu.
const B_W_MAX_FACTOR: f64 = 0.6;
/// Krok szerokości kół [m].
const B_W_STEP: f64 = 0.5e-3;

/// Wymagania i ograniczenia doboru.
#[derive(Debug, Clone)]
pub struct SynthInput<'a> {
    /// Zadane przełożenie całkowite (n_silnika / n_wyjścia).
    pub target: f64,
    pub d_ext: f64,
    /// Wał silnika i podcięcie pod słonecznym (ścięcie / wpust) — tylko 1. stopień.
    pub d_shaft: f64,
    pub sun_hub_cut: f64,
    /// Moment utyku silnika [N·m] (`None` → bez kontroli wytrzymałości).
    pub m_stall: Option<f64>,
    /// Wzór: materiał, b_w, η_g, preferowane N_p, moduł minimalny.
    pub template: &'a PlanetarySpec,
}

/// Liczba stopni potrzebna dla przełożenia: i ≤ 6 na stopień.
pub fn stage_count(target: f64) -> usize {
    let max = SINGLE_STAGE_RANGE.1;
    if target <= max {
        1
    } else {
        ((target.ln() / max.ln()).ceil() as usize).clamp(1, MAX_STAGES)
    }
}

#[derive(Debug, Clone, Copy)]
struct Candidate {
    spec_m: f64,
    z_s: u16,
    z_p: u16,
    n_p: u8,
    ratio: f64,
    /// Szerokość kół [m].
    b_w: f64,
    /// σ_stall / σ_dop przy `b_w` (0, gdy brak momentu).
    load: f64,
}

/// Wszystkie wykonalne stopnie (po jednym na każde osiągalne przełożenie): najwęższe koła,
/// które przenoszą moment `m_in`; gdy żadne nie przenoszą — najmniej przeciążone.
fn stage_options(si: &SynthInput, first: bool, m_in: Option<f64>) -> Vec<Candidate> {
    let t = si.template;
    let sigma_dop = t.material.sigma_f_dop();
    let mut modules: Vec<f64> = MODULES.iter().copied().filter(|m| *m >= t.module - 1e-9).collect();
    if modules.first().is_none_or(|m| (m - t.module).abs() > 1e-9) {
        modules.insert(0, t.module);
    }
    let n_ps: [u8; 2] = if t.n_p == 4 { [4, 3] } else { [3, 4] };
    // klucz: przełożenie (z dokładnością 1e-9) → (kara preferencji, kandydat)
    let mut by_ratio: Vec<(f64, Candidate)> = Vec::new();
    let mut put = |c: Candidate, pref: f64| {
        match by_ratio.iter_mut().find(|(_, o)| (o.ratio - c.ratio).abs() < 1e-9) {
            Some(slot) => {
                let better = match (slot.1.load > 1.0, c.load > 1.0) {
                    (true, false) => true,
                    (false, true) => false,
                    (true, true) => c.load < slot.1.load,
                    (false, false) => {
                        c.b_w < slot.1.b_w - 1e-12
                            || ((c.b_w - slot.1.b_w).abs() < 1e-12 && (c.spec_m < slot.1.spec_m - 1e-12
                                || ((c.spec_m - slot.1.spec_m).abs() < 1e-12 && pref < slot.0)))
                    }
                };
                if better {
                    *slot = (pref, c);
                }
            }
            None => by_ratio.push((pref, c)),
        }
    };
    for m in modules {
        for z_s in Z_SUN.0..=Z_SUN.1 {
            let zs = f64::from(z_s);
            // piasta słonecznego (tylko 1. stopień ma otwór na wał)
            let hub = m * (zs - 2.5) / 2.0 - (si.d_shaft / 2.0 + si.sun_hub_cut);
            if first && hub < SUN_HUB_CRITICAL {
                continue;
            }
            for z_p in Z_PLANET_MIN..=Z_PLANET_MAX {
                let z_r = z_s + 2 * z_p;
                let zr = f64::from(z_r);
                if (si.d_ext - m * (zr + 2.5)) / 2.0 < RIM_FACTOR * m {
                    break; // dalej tylko większe wieńce
                }
                for n_p in n_ps {
                    let np = f64::from(n_p);
                    if (u32::from(z_s) + u32::from(z_r)) % u32::from(n_p) != 0 {
                        continue;
                    }
                    if f64::from(z_p) + 2.0 >= (zs + f64::from(z_p)) * (PI / np).sin() {
                        continue;
                    }
                    let (Some(y), Some(kg)) = (lewis_y(z_s), k_gamma(n_p)) else { continue };
                    // Lewis przy b_w = 1 m → wymagana szerokość
                    let unit = m_in.map_or(0.0, |mi| {
                        let f_t = 2.0 * mi / (m * zs * np) * kg;
                        f_t * K_F / (m * y) / sigma_dop
                    });
                    let b_max = B_W_MAX_FACTOR * si.d_ext;
                    let need = ((unit / B_W_STEP).ceil() * B_W_STEP).max(t.b_w);
                    let b_w = need.min(b_max.max(t.b_w));
                    let load = unit / b_w;
                    // preferencje: N_p ze wzoru, mniejszy wieniec, gruba piasta
                    let mut pref = zr * 1e-6;
                    if n_p != t.n_p {
                        pref += 1e-4;
                    }
                    if first && hub < SUN_HUB_WARN {
                        pref += 2e-3;
                    }
                    put(Candidate { spec_m: m, z_s, z_p, n_p, ratio: 1.0 + zr / zs, b_w, load }, pref);
                }
            }
        }
    }
    by_ratio.into_iter().map(|(_, c)| c).collect()
}

/// Kara kandydata: przeciążenie zębów i przekroczenie zakresu 3–6 jednego stopnia.
/// Przeciążenie kosztuje mniej niż chybione przełożenie — zadane i jest celem użytkownika,
/// a przeciążenie i tak zgłasza diagnostyka (ToothShear, wzór 17).
fn penalty(c: &Candidate) -> f64 {
    let mut p = 0.0;
    if c.load > 1.0 {
        p += 0.01 + 0.02 * (c.load - 1.0);
    }
    if c.ratio > SINGLE_STAGE_RANGE.1 + 1e-9 {
        p += 0.02;
    }
    p
}

/// Szerokość wiązki przeszukiwania (przełożeń sprawdzanych na stopień pośredni).
const BEAM: usize = 10;

/// Najlepszy ciąg stopni k..n (wiązka najbliższych przełożeń na każdym stopniu pośrednim).
fn search(si: &SynthInput, k: usize, n: usize, achieved: f64, m_in: Option<f64>) -> Option<(f64, Vec<Candidate>)> {
    let opts = stage_options(si, k == 0, m_in);
    let want = (si.target / achieved).powf(1.0 / (n - k) as f64);
    let score_last = |c: &Candidate| (achieved * c.ratio / si.target).ln().abs() + penalty(c);
    if k + 1 == n {
        return opts
            .iter()
            .map(|c| (score_last(c), *c))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(s, c)| (s, vec![c]));
    }
    let mut near: Vec<&Candidate> = opts.iter().collect();
    near.sort_by(|a, b| ((a.ratio / want).ln().abs() + penalty(a)).total_cmp(&((b.ratio / want).ln().abs() + penalty(b))));
    near.truncate(BEAM);
    let mut best: Option<(f64, Vec<Candidate>)> = None;
    for c in near {
        let next_m = m_in.map(|mi| mi * c.ratio * si.template.eta_g);
        if let Some((s, mut rest)) = search(si, k + 1, n, achieved * c.ratio, next_m) {
            let s = s + penalty(c);
            if best.as_ref().is_none_or(|(b, _)| s < *b) {
                rest.insert(0, *c);
                best = Some((s, rest));
            }
        }
    }
    best
}

fn to_spec(c: Candidate, t: &PlanetarySpec) -> PlanetarySpec {
    PlanetarySpec {
        module: c.spec_m,
        z_s: c.z_s,
        z_p: c.z_p,
        z_r: c.z_s + 2 * c.z_p,
        n_p: c.n_p,
        b_w: c.b_w,
        ..t.clone()
    }
}

/// Dobiera stopnie przekładni dla przełożenia `si.target`. Kolejne stopnie korygują
/// błąd poprzednich (przełożenie celowane w pozostały iloraz).
pub fn synthesize(si: &SynthInput) -> Result<Vec<PlanetarySpec>, PvmError> {
    if !(si.target > 1.0 && si.target.is_finite()) {
        return Err(PvmError::invalid("i", "przełożenie musi być > 1"));
    }
    let t = si.template;
    let n0 = stage_count(si.target);
    let mut best: Option<(f64, Vec<Candidate>)> = None;
    // n0 − 1 też: gdy korpus pozwala, jeden stopień > 6 bywa trafniejszy niż dwa po ≥ 3.2
    for n in n0.saturating_sub(1).max(1)..=MAX_STAGES {
        if let Some((s, c)) = search(si, 0, n, 1.0, si.m_stall) {
            // każdy kolejny stopień kosztuje sprawność — lekka kara za liczbę stopni
            let s = s + 1e-3 * n as f64;
            if best.as_ref().is_none_or(|(b, _)| s < *b) {
                best = Some((s, c));
            }
            if s <= RATIO_TOL && n >= n0 {
                break;
            }
        }
    }
    let best = best.map(|(e, c)| (e, c.into_iter().map(|c| to_spec(c, t)).collect::<Vec<_>>()));
    best.map(|(_, s)| s).ok_or_else(|| {
        PvmError::invalid(
            "gearbox",
            format!(
                "nie da się dobrać kół: przy z_s 12–20 (tablica Lewisa), z_p ≥ 12 i ściance piasty ≥ 1.2 mm \
                 wieniec nie mieści się w korpusie Ø{:.0} mm (t_rim ≥ 2.2·m)",
                si.d_ext * 1e3
            ),
        )
    })
}

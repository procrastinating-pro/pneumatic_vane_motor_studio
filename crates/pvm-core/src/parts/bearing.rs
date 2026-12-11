//! Dobór łożysk — 4 warunki z zwiad.pdf rozdz. 3 + reguła -ZZ / -2RS (spec. D22–D24).

use serde::{Deserialize, Serialize};

use super::catalog::{BEARINGS, BearingKind, BearingShield, BearingSpec, bearing_by_designation};
use crate::diagnostics::{DiagCode, Diagnostic, Diagnostics, Severity};
use crate::units::to_mm;

/// D ≤ 0.58·D_ext.
pub const OUTER_D_RATIO: f64 = 0.58;
/// n_max ≥ 1.3·n_0.
pub const SPEED_MARGIN: f64 = 1.3;
/// Wymagana trwałość L10h [h].
pub const L10H_MIN: f64 = 2000.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BearingSelection {
    pub designation: String,
    pub kind: BearingKind,
    pub shield: BearingShield,
    pub d: f64,
    pub outer_d: f64,
    pub width: f64,
    pub c_dyn: f64,
    pub n_max_rpm: f64,
    pub qty: u32,
    /// Obciążenie zastępcze P [N] (jeśli znane).
    pub load: Option<f64>,
    /// Trwałość L10h [h] (jeśli znane obciążenie).
    pub l10h: Option<f64>,
}

impl BearingSelection {
    fn from_spec(s: &BearingSpec, qty: u32, load: Option<f64>, l10h: Option<f64>) -> Self {
        Self {
            designation: s.designation.into(),
            kind: s.kind,
            shield: s.shield,
            d: s.d,
            outer_d: s.outer_d,
            width: s.width,
            c_dyn: s.c_dyn,
            n_max_rpm: s.n_max_rpm,
            qty,
            load,
            l10h,
        }
    }
}

/// L10h = 10⁶/(60·n)·(C/P)^p — wzór 28.
pub fn l10h(c: f64, p: f64, n_rpm: f64, kind: BearingKind) -> f64 {
    if p <= 0.0 || n_rpm <= 0.0 {
        return f64::INFINITY;
    }
    let exp = match kind {
        BearingKind::Ball => 3.0,
        BearingKind::Needle => 10.0 / 3.0,
    };
    1e6 / (60.0 * n_rpm) * (c / p).powf(exp)
}

fn same_d(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

/// Sortowanie: najmniejsze D, potem najmniejsze B (spec. D22).
fn compact_first(a: &&BearingSpec, b: &&BearingSpec) -> std::cmp::Ordering {
    a.outer_d
        .total_cmp(&b.outer_d)
        .then(a.width.total_cmp(&b.width))
}

/// Łożyska wału silnika: kulkowe -ZZ, 4 warunki, P = F_r/2 przy n_opt.
pub fn select_motor_bearings(
    d: f64,
    d_ext: f64,
    n0_rpm: f64,
    n_opt_rpm: f64,
    radial_force: f64,
    diags: &mut Diagnostics,
) -> Option<BearingSelection> {
    let load = radial_force / 2.0;
    let mut candidates: Vec<&BearingSpec> = BEARINGS
        .iter()
        .filter(|b| b.kind == BearingKind::Ball && b.shield == BearingShield::Zz)
        .filter(|b| same_d(b.d, d))
        .collect();
    candidates.sort_by(compact_first);

    let mut rejected = Vec::new();
    for b in candidates {
        let life = l10h(b.c_dyn, load, n_opt_rpm, b.kind);
        let mut reasons = Vec::new();
        if b.outer_d > OUTER_D_RATIO * d_ext + 1e-9 {
            reasons.push(format!(
                "D = {:.0} mm > {:.2} mm",
                to_mm(b.outer_d),
                to_mm(OUTER_D_RATIO * d_ext)
            ));
        }
        if b.n_max_rpm < SPEED_MARGIN * n0_rpm {
            reasons.push(format!("n_max {:.0} < 1.3·n₀ = {:.0}", b.n_max_rpm, SPEED_MARGIN * n0_rpm));
        }
        if life < L10H_MIN {
            reasons.push(format!("L10h = {life:.0} h < 2000 h"));
        }
        if reasons.is_empty() {
            return Some(BearingSelection::from_spec(b, 2, Some(load), Some(life)));
        }
        rejected.push(format!("{} ({})", b.designation, reasons.join(", ")));
    }

    diags.push(Diagnostic::new(
        DiagCode::BearingNotFound,
        Severity::CriticalError,
        format!(
            "Brak łożyska -ZZ dla wału Ø{:.0} mm spełniającego warunki doboru{}",
            to_mm(d),
            if rejected.is_empty() {
                String::new()
            } else {
                format!(" — odrzucone: {}", rejected.join("; "))
            }
        ),
        "zwiad.pdf wzór 28 i reguły doboru łożysk",
    ));
    None
}

/// Łożyska wału wyjściowego: preferowane -2RS (spec. D23).
pub fn select_output_bearings(
    d: f64,
    d_ext: f64,
    n_out_rpm: f64,
    radial_force: f64,
    diags: &mut Diagnostics,
) -> Option<BearingSelection> {
    let load = (radial_force > 0.0).then_some(radial_force / 2.0);
    let fits = |b: &&BearingSpec| {
        b.kind == BearingKind::Ball
            && same_d(b.d, d)
            && b.outer_d <= OUTER_D_RATIO * d_ext + 1e-9
            && load.is_none_or(|p| l10h(b.c_dyn, p, n_out_rpm, b.kind) >= L10H_MIN)
    };
    let pick = |shield: BearingShield| {
        let mut v: Vec<&BearingSpec> = BEARINGS
            .iter()
            .filter(|b| b.shield == shield)
            .filter(fits)
            .collect();
        v.sort_by(compact_first);
        v.first().copied()
    };
    let make = |b: &BearingSpec| {
        let life = load.map(|p| l10h(b.c_dyn, p, n_out_rpm, b.kind));
        BearingSelection::from_spec(b, 2, load, life)
    };

    if let Some(b) = pick(BearingShield::Rs2) {
        return Some(make(b));
    }
    if let Some(b) = pick(BearingShield::Zz) {
        diags.push(Diagnostic::new(
            DiagCode::BearingSealFallback,
            Severity::Warning,
            format!(
                "Brak łożyska -2RS dla wału wyjściowego Ø{:.0} mm — dobrano {} (dodaj osłonę przed zanieczyszczeniami)",
                to_mm(d),
                b.designation
            ),
            "spec. D23",
        ));
        return Some(make(b));
    }
    diags.push(Diagnostic::new(
        DiagCode::BearingNotFound,
        Severity::CriticalError,
        format!("Brak łożyska dla wału wyjściowego Ø{:.0} mm", to_mm(d)),
        "zwiad.pdf reguły doboru łożysk",
    ));
    None
}

/// Gdzie pracuje łożysko wybrane ręcznie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BearingRole {
    Motor,
    Output,
}

impl BearingRole {
    fn label(self) -> &'static str {
        match self {
            Self::Motor => "wału silnika",
            Self::Output => "wału wyjściowego",
        }
    }
}

/// Łożyska wybrane ręcznie: te same warunki co dobór automatyczny, ale ich niespełnienie
/// to ostrzeżenie, nie odrzucenie — decyduje użytkownik. Średnica wału = otwór łożyska.
/// `n_check_rpm` — obroty do warunku n_max ≥ 1.3·n (wał silnika: n₀; wyjście: brak warunku).
pub fn manual_bearings(
    designation: &str,
    role: BearingRole,
    d_ext: f64,
    n_check_rpm: Option<f64>,
    n_life_rpm: f64,
    load: Option<f64>,
    diags: &mut Diagnostics,
) -> Option<BearingSelection> {
    let Some(b) = bearing_by_designation(designation).filter(|b| b.kind == BearingKind::Ball) else {
        diags.push(Diagnostic::new(
            DiagCode::BearingNotFound,
            Severity::CriticalError,
            format!("Łożysko {} „{designation}” nie ma w katalogu łożysk kulkowych", role.label()),
            "katalog łożysk",
        ));
        return None;
    };
    let life = load.map(|p| l10h(b.c_dyn, p, n_life_rpm, b.kind));
    let mut issues = Vec::new();
    if b.outer_d > OUTER_D_RATIO * d_ext + 1e-9 {
        issues.push(format!("D = {:.0} mm > 0.58·D_ext = {:.2} mm", to_mm(b.outer_d), to_mm(OUTER_D_RATIO * d_ext)));
    }
    if let Some(n) = n_check_rpm.filter(|&n| b.n_max_rpm < SPEED_MARGIN * n) {
        issues.push(format!("n_max {:.0} < 1.3·n₀ = {:.0} obr/min", b.n_max_rpm, SPEED_MARGIN * n));
    }
    if let Some(l) = life.filter(|&l| l < L10H_MIN) {
        issues.push(format!("L10h = {l:.0} h < 2000 h"));
    }
    if issues.is_empty() {
        let shield_note = match (role, b.shield) {
            (BearingRole::Motor, BearingShield::Rs2) => " (uszczelnienie stykowe na wale silnika — większe tarcie przy wysokich obrotach)",
            (BearingRole::Output, BearingShield::Zz) => " (blaszki bezstykowe na wyjściu — dodaj osłonę przed zanieczyszczeniami)",
            _ => "",
        };
        diags.push(Diagnostic::new(
            DiagCode::BearingManual,
            Severity::Info,
            format!("Łożyska {} wybrane ręcznie: {} spełnia warunki doboru{shield_note}", role.label(), b.designation),
            "zwiad.pdf wzór 28 i reguły doboru łożysk",
        ));
    } else {
        diags.push(Diagnostic::new(
            DiagCode::BearingManualOutOfSpec,
            Severity::Warning,
            format!("Łożyska {} wybrane ręcznie: {} — {}", role.label(), b.designation, issues.join(", ")),
            "zwiad.pdf wzór 28 i reguły doboru łożysk",
        ));
    }
    Some(BearingSelection::from_spec(b, 2, load, life))
}

/// Minimalna ścianka satelity nad łożyskiem igiełkowym [m] (spec. D24).
pub const PLANET_WALL_MIN: f64 = 1.2e-3;

/// Łożysko igiełkowe HK satelity: największe mieszczące się w średnicy stóp satelity (spec. D24).
pub fn select_planet_bearing(
    planet_root_d: f64,
    n_p: u8,
    diags: &mut Diagnostics,
) -> Option<BearingSelection> {
    let best = BEARINGS
        .iter()
        .filter(|b| b.kind == BearingKind::Needle && b.outer_d < planet_root_d)
        .max_by(|a, b| a.outer_d.total_cmp(&b.outer_d))?;
    let wall = (planet_root_d - best.outer_d) / 2.0;
    if wall < PLANET_WALL_MIN {
        diags.push(
            Diagnostic::new(
                DiagCode::PlanetBearingWallThin,
                Severity::Warning,
                format!(
                    "Satelita z {}: ścianka pod zębami tylko {:.2} mm (< {:.1} mm) — rozważ sworzeń bez łożyska",
                    best.designation,
                    to_mm(wall),
                    to_mm(PLANET_WALL_MIN)
                ),
                "spec. D24",
            )
            .with_values(wall, PLANET_WALL_MIN),
        );
    }
    Some(BearingSelection::from_spec(best, u32::from(n_p), None, None))
}

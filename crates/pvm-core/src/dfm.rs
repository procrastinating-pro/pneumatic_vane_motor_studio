//! DFM — BBL H2D (FDM) vs Saturn 4 Ultra 16K (mSLA), zwiad.pdf rozdz. 5 (spec. rozdz. 12).

use serde::{Deserialize, Serialize};

use crate::empirical::SizeClass;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Printer {
    BambuH2D,
    Saturn4Ultra16K,
}

impl Printer {
    pub fn label(self) -> &'static str {
        match self {
            Self::BambuH2D => "Bambu Lab H2D (FDM)",
            Self::Saturn4Ultra16K => "Elegoo Saturn 4 Ultra 16K (mSLA)",
        }
    }
}

/// Opisowy wiersz tabeli DFM.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DfmRow {
    pub element: String,
    pub printer: String,
    pub material_primary: String,
    pub material_alternative: String,
    pub orientation: String,
    pub fits: String,
}

/// Liczbowe wymiary CAD po korektach [m].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DfmDimensions {
    /// Otwór tulei statora w CAD (D_s + korekta skurczu).
    pub stator_bore_cad: f64,
    /// Gniazdo łożyska w korpusie FDM (D + korekta), jeśli dobrano łożysko.
    pub bearing_seat_cad: Option<f64>,
    /// Luz osiowy rotora (min, max).
    pub axial_clearance: (f64, f64),
    /// Szerokość rowka łopatki w CAD (b_v + luz).
    pub vane_slot_width_cad: f64,
    /// Długość łopatki (L − 0.06 mm).
    pub vane_length: f64,
    /// Offset zarysu zęba na bok (ujemny).
    pub gear_flank_offset: f64,
    /// Czop pokrywy — H2D i Saturn (spec. D29, wartości tymczasowe).
    pub cover_spigot_h2d: f64,
    pub cover_spigot_saturn: f64,
    /// Głębokość rowka O-ringu pokrywy w CAD — H2D (h_row − 0.05 mm) i Saturn (nominalna).
    pub cover_groove_depth_h2d: f64,
    pub cover_groove_depth_saturn: f64,
    /// Wystawanie ścieżki TPU ponad czoło pokrywy.
    pub tpu_protrusion: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DfmSheet {
    pub size_class: SizeClass,
    pub dimensions: DfmDimensions,
    pub rows: Vec<DfmRow>,
    pub checklist: Vec<String>,
}

/// Korekty d_czop (spec. D29 — wartości ucięte w PDF, tymczasowe).
pub const SPIGOT_CORR_H2D: f64 = 0.10e-3;
pub const SPIGOT_CORR_SATURN: f64 = 0.05e-3;

pub struct DfmInputs {
    pub size_class: SizeClass,
    pub d_s: f64,
    pub b_v: f64,
    pub length: f64,
    pub bearing_outer_d: Option<f64>,
    pub cover_groove_depth: f64,
}

pub fn build(i: &DfmInputs) -> DfmSheet {
    let micro = matches!(i.size_class, SizeClass::Micro);
    let pick = |std: f64, mic: f64| if micro { mic } else { std };

    let dimensions = DfmDimensions {
        stator_bore_cad: i.d_s + pick(0.05e-3, 0.04e-3),
        bearing_seat_cad: i.bearing_outer_d.map(|d| d + pick(0.08e-3, 0.06e-3)),
        axial_clearance: if micro { (0.06e-3, 0.08e-3) } else { (0.10e-3, 0.12e-3) },
        vane_slot_width_cad: i.b_v + pick(0.08e-3, 0.05e-3),
        vane_length: i.length - 0.06e-3,
        gear_flank_offset: -pick(0.04e-3, 0.025e-3),
        cover_spigot_h2d: i.d_s - SPIGOT_CORR_H2D,
        cover_spigot_saturn: i.d_s - SPIGOT_CORR_SATURN,
        cover_groove_depth_h2d: i.cover_groove_depth - 0.05e-3,
        cover_groove_depth_saturn: i.cover_groove_depth,
        tpu_protrusion: 0.15e-3,
    };

    let row = |e: &str, p: &str, m1: &str, m2: &str, o: &str, f: &str| DfmRow {
        element: e.into(),
        printer: p.into(),
        material_primary: m1.into(),
        material_alternative: m2.into(),
        orientation: o.into(),
        fits: f.into(),
    };
    let rows = vec![
        row(
            "Tuleja statora (gładź cylindra)",
            Printer::Saturn4Ultra16K.label(),
            "żywica High-Temp / Engineering Rigid",
            "Tough 2.0 (wygrzewana termicznie)",
            "oś cylindra prostopadła do stołu (Z ‖ oś), brak podpór na gładzi",
            "otwór D_s +0.05 mm (Ø40) / +0.04 mm (MICRO) na skurcz; szlif mokry P1000–P2000 (Ra < 0.8 µm)",
        ),
        row(
            "Korpus i pokrywy",
            "Bambu Lab H2D (komora 60 °C, dysza 0.4 mm)",
            "PA12-CF",
            "PET-CF lub PC",
            "płasko na stole (Z ‖ oś), 5–6 obrysów, wypełnienie 45 % gyroid",
            "gniazdo łożyska +0.08 mm (Ø40) / +0.06 mm (MICRO) — kalibrować pierścieniem testowym",
        ),
        row(
            "Rotor",
            if micro { Printer::Saturn4Ultra16K.label() } else { Printer::BambuH2D.label() },
            "PA12-CF",
            "żywica Tough-ABS (mSLA dla MICRO)",
            "oś pionowo (Z ‖ oś), szew ukryty na dnie rowka",
            "luz osiowy całkowity 0.10–0.12 mm (Ø40) / 0.06–0.08 mm (MICRO)",
        ),
        row(
            "Łopatki",
            "Bambu Lab H2D (lub arkusz G10/FR4)",
            "PA12-CF / PET-CF (alt. cięty laminat G10)",
            "żywica High-Temp / Tough (tylko MICRO)",
            "płasko na stole, X–Y wzdłuż osi L (włókna pracują na zginanie)",
            "luz na grubość w rowku +0.08 mm (Ø40) / +0.05 mm (MICRO); długość L − 0.06 mm",
        ),
        row(
            "Koła zębate przekładni",
            "Bambu Lab H2D (dysza 0.2 mm dla m ≤ 0.7; 0.4 mm dla m ≥ 1.0)",
            "PA12-CF",
            "PA6-CF (wymaga kondycjonowania) lub PET-CF",
            "płasko na stole (Z ‖ oś), warstwa 0.08–0.12 mm, 100 % ścianek na zębach",
            "offset zarysu −0.04 mm na bok zęba (m ≥ 0.7) / −0.025 mm (MICRO)",
        ),
        row(
            "Uszczelki statyczne TPU",
            "Bambu Lab H2D (druga dysza)",
            "TPU 85A/90A (tylko z zamkiem mechanicznym)",
            "znormalizowane O-ringi NBR/FKM (zalecane)",
            "nadruk w rowku na jaskółczy ogon (TPU nie klei się do PA12-CF)",
            "wystawanie +0.15 mm ponad czoło pokrywy (tylko statyczne, niskociśnieniowe)",
        ),
    ];

    let checklist = vec![
        "Nie używaj PA6 na rotor/łopatki (pęcznieje 0.3–0.6 %); PA12-CF lub PET-CF, wygrzewanie 80 °C przez 2–4 h przed pasowaniem.".into(),
        "Pod każdą łopatką 2 sprężynki (drut nierdzewny Ø0.25–0.30 mm, D_spr 1.5–2.0 mm) + podcięcie zasilające w czole rotora.".into(),
        "Splanuj czoła rotora i tulei na P800 na szkle; luz osiowy ustaw podkładkami DIN 988.".into(),
        "Praca na sucho ogranicza v_tip do ~16 m/s i podnosi p_th; naolejarka ISO VG 22/32 (1–2 krople/min) obniża tarcie o 25–35 %.".into(),
    ];

    DfmSheet {
        size_class: i.size_class,
        dimensions,
        rows,
        checklist,
    }
}

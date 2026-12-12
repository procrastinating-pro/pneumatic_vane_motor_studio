//! Dane wejściowe projektu i presety MICRO / STANDARD / HEAVY (zwiad.pdf rozdz. 4).

use serde::{Deserialize, Serialize};

use crate::constants::C_D_DEFAULT;
use crate::empirical::{self, EmpiricalCoeffs, Lubrication};
use crate::materials::{GearMaterial, HousingMaterial, ShaftSteel};
use crate::units::{bar, litre, lpm, mm};

/// Wymiar podany proporcją albo jawnie (spec. D7).
///
/// Znaczenie `Ratio` zależy od pola: k_w·D_ext, κ_r·D_s, λ_L·D_s, współczynnik·h_max, ułamek D_s.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Dim {
    Ratio(f64),
    /// Wartość jawna [m].
    Explicit(f64),
}

/// Geometria i współczynniki silnika.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MotorInput {
    /// Średnica zewnętrzna korpusu D_ext [m].
    pub d_ext: f64,
    /// Materiał korpusu / tulei (Barlow, t_min,tech).
    pub housing_material: HousingMaterial,
    /// Współczynnik bezpieczeństwa ścianki S_F (≥ 3.5).
    pub wall_safety: f64,
    /// Ścianka: `Ratio(k_w)` → wzór 7 z max(...); `Explicit(t)` → wartość narzucona.
    pub wall: Dim,
    /// Głębokość wycięć (kanały, rowki) w ściance [m] (spec. D5).
    pub cut_depth: f64,
    /// Rotor: `Ratio(κ_r)` albo `Explicit(D_r)`.
    pub rotor: Dim,
    /// Luz wierzchołkowy δ_top [m].
    pub delta_top: f64,
    /// Długość komory: `Ratio(λ_L)` albo `Explicit(L)`.
    pub length: Dim,
    /// Liczba łopatek z ∈ {4, 6, 8}.
    pub z: u8,
    /// Grubość łopatki b_v [m].
    pub b_v: f64,
    /// Pochylenie rowka α_v [°].
    pub alpha_v_deg: f64,
    /// Silnik dwukierunkowy: rowki promieniowe (α_v = 0), dwa porty A/B symetryczne
    /// względem linii uszczelnienia + wydech pomocniczy w strefie największej szczeliny.
    #[serde(default)]
    pub reversible: bool,
    /// Głębokość rowka: `Ratio(1.75)`·h_max (w górę do 0.1 mm, spec. D8) albo `Explicit`.
    pub groove_depth: Dim,
    /// Otwór dolotowy: `Ratio(0.117)`·D_s (do 0.5 mm, spec. D10) albo `Explicit(d_in)`.
    pub inlet_diameter: Dim,
    pub coeffs: EmpiricalCoeffs,
}

/// Wał i obciążenia wału wyjściowego.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShaftInput {
    pub steel: ShaftSteel,
    /// Ramię a_ram od środka łożyska do czoła rotora [m].
    pub a_ram: f64,
    /// Narzucona średnica wału silnika [m] (pomija automatyczny dobór).
    pub d_override: Option<f64>,
    /// Długość ścięcia D-shaft l_D [m]; `None` → L − 2 mm (spec. D21).
    pub l_d: Option<f64>,
    /// Zewnętrzna siła promieniowa na wale wyjściowym [N] (spec. D19a, domyślnie 0).
    pub out_radial_force: f64,
    /// Ramię tej siły [m].
    pub out_arm: f64,
    /// Łożyska wału silnika wybrane ręcznie (oznaczenie z katalogu); `None` = dobór automatyczny.
    /// Średnica wału silnika = otwór łożyska.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motor_bearing: Option<String>,
    /// Łożyska wału wyjściowego wybrane ręcznie; `None` = dobór automatyczny.
    /// Średnica wału wyjściowego = otwór łożyska.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_bearing: Option<String>,
}

/// Przewód zasilający.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Hose {
    /// Średnica wewnętrzna d_wąż [m].
    pub d: f64,
    /// Długość L_wąż [m].
    pub length: f64,
    /// Suma oporów miejscowych Σζ.
    pub zeta_sum: f64,
}

/// Opory miejscowe (zwiad.pdf, Kierunek C pkt 22).
pub mod zeta {
    pub const QUICK_COUPLING: f64 = 2.0;
    pub const ELBOW_90: f64 = 1.1;
    pub const REDUCER_TEE: f64 = 1.5;
}

/// Szereg średnic wewnętrznych węży d_wąż [m].
pub const HOSE_SERIES: [f64; 5] = [4e-3, 6e-3, 8e-3, 10e-3, 12e-3];

/// Zbiornik sprężarki (praca przerywana).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Tank {
    /// Pojemność [m³].
    pub volume: f64,
    /// Nadciśnienie napełnienia p_zb [Pa].
    pub p_charge: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SupplyInput {
    /// Nadciśnienie za reduktorem p_komp [Pa].
    pub p_komp: f64,
    pub hose: Hose,
    /// Wydajność sprężarki FAD [m³/s] (opcjonalnie).
    pub q_komp_fad: Option<f64>,
    pub tank: Option<Tank>,
}

/// Przekładnia planetarna 1-stopniowa (wieniec nieruchomy, wyjście z jarzma).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlanetarySpec {
    /// Moduł m [m].
    pub module: f64,
    pub z_s: u16,
    pub z_p: u16,
    pub z_r: u16,
    /// Liczba satelitów N_p ∈ {3, 4}.
    pub n_p: u8,
    /// Szerokość wieńca b_w [m].
    pub b_w: f64,
    pub material: GearMaterial,
    /// Sprawność η_g.
    pub eta_g: f64,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SealingInput {
    /// Narzucona grubość sznura O-ringów pokryw CS [m]; `None` → wg klasy (spec. D25).
    pub cover_cs: Option<f64>,
}

/// Domyślny łączny luz łożysk drukowanych (oba boki wałeczka razem) [m].
pub const PRINT_BEARING_GAP_DEFAULT: f64 = 0.2e-3;

/// Ustawienia części drukowanych do próbnego montażu (tylko CAD, nie wpływają na obliczenia).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrintInput {
    /// Łączny luz wałeczek–bieżnie w łożysku drukowanym (wewnętrzna + zewnętrzna) [m].
    pub bearing_gap: f64,
}

impl Default for PrintInput {
    fn default() -> Self {
        Self { bearing_gap: PRINT_BEARING_GAP_DEFAULT }
    }
}

/// [ZAŁ.] Rozmiar gniazda szybkozłączki zaworu: AUTO albo wymuszony.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PortSize {
    #[default]
    Auto,
    M5,
    G1_8,
    G1_4,
    G3_8,
    G1_2,
}

/// [ZAŁ.] Kierunek gwintu gniazda szybkozłączki (typowe złączki: prawy).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ThreadHand {
    #[default]
    Right,
    Left,
}

impl ThreadHand {
    pub fn label(self) -> &'static str {
        match self {
            Self::Right => "prawy (RH)",
            Self::Left => "lewy (LH)",
        }
    }
}

/// Domyślny luz promieniowy gwintu drukowanego [m].
pub const THREAD_CLEARANCE_DEFAULT: f64 = 0.25e-3;

/// [ZAŁ.] Zintegrowany zawór obrotowy LEWO–STOP–PRAWO w tylnej pokrywie (tylko silnik dwukierunkowy).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ValveInput {
    pub enabled: bool,
    pub port: PortSize,
    /// Luz promieniowy gwintu drukowanego pod szybkozłączkę [m].
    pub thread_clearance: f64,
    /// Kierunek gwintu gniazda; starsze pliki projektu → prawy.
    #[serde(default)]
    pub thread_hand: ThreadHand,
}

impl Default for ValveInput {
    fn default() -> Self {
        Self { enabled: false, port: PortSize::Auto, thread_clearance: THREAD_CLEARANCE_DEFAULT, thread_hand: ThreadHand::Right }
    }
}

/// Kompletne wejście projektu (serializowane do JSON).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DesignInput {
    pub name: String,
    pub motor: MotorInput,
    pub shaft: ShaftInput,
    pub supply: SupplyInput,
    /// 1. stopień przekładni (przy silniku); `None` = napęd bezpośredni.
    pub gearbox: Option<PlanetarySpec>,
    /// Kolejne stopnie (2., 3., …) — wejście każdego to jarzmo poprzedniego.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gearbox_next: Vec<PlanetarySpec>,
    pub sealing: SealingInput,
    /// Części drukowane do próbnego montażu; starsze pliki projektu → wartości domyślne.
    #[serde(default)]
    pub print: PrintInput,
    /// Zawór rewersyjny z gniazdem szybkozłączki; starsze pliki projektu → wyłączony.
    #[serde(default)]
    pub valve: ValveInput,
}

/// Presety startowe = warianty liczbowe z rozdz. 4 zwiad.pdf.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Preset {
    Micro,
    Standard,
    Heavy,
}

impl Preset {
    pub const ALL: [Preset; 3] = [Preset::Micro, Preset::Standard, Preset::Heavy];

    pub fn label(self) -> &'static str {
        match self {
            Self::Micro => "MICRO Ø22",
            Self::Standard => "STANDARD Ø40",
            Self::Heavy => "HEAVY Ø70",
        }
    }
}

impl DesignInput {
    /// Wszystkie stopnie przekładni od silnika do wyjścia (pusto = napęd bezpośredni).
    pub fn gear_stages(&self) -> Vec<&PlanetarySpec> {
        match &self.gearbox {
            Some(first) => std::iter::once(first).chain(&self.gearbox_next).collect(),
            None => Vec::new(),
        }
    }

    /// Wejście dokładnie wg przykładu z rozdz. 4 zwiad.pdf.
    pub fn preset(preset: Preset) -> Self {
        match preset {
            Preset::Micro => micro(),
            Preset::Standard => standard(),
            Preset::Heavy => heavy(),
        }
    }

    /// Projekt parametryczny dla dowolnej średnicy: proporcje i współczynniki domyślne (D1).
    pub fn parametric(d_ext: f64, p_komp: f64, lubrication: Lubrication) -> Self {
        let class = crate::empirical::SizeClass::from_d_ext(d_ext);
        let (z, b_v, kappa, lambda, delta, alpha, steel, hose_d) = match class {
            crate::empirical::SizeClass::Micro => {
                (4, mm(1.0), 0.824, 0.88, mm(0.10), 32.0, ShaftSteel::A2, mm(4.0))
            }
            crate::empirical::SizeClass::Standard => {
                (6, mm(1.5), 0.84, 0.73, mm(0.15), 18.0, ShaftSteel::C45, mm(8.0))
            }
            crate::empirical::SizeClass::Heavy => {
                (6, mm(2.5), 0.85, 0.64, mm(0.20), 0.0, ShaftSteel::C45, mm(12.0))
            }
        };
        let housing = if matches!(class, crate::empirical::SizeClass::Micro) {
            HousingMaterial::HighTempResin
        } else {
            HousingMaterial::Pa12Cf
        };
        Self {
            name: format!("Projekt Ø{:.0} mm", d_ext * 1e3),
            motor: MotorInput {
                d_ext,
                housing_material: housing,
                wall_safety: 3.5,
                wall: Dim::Ratio(empirical::default_k_w(d_ext)),
                cut_depth: 0.0,
                rotor: Dim::Ratio(kappa),
                delta_top: delta,
                length: Dim::Ratio(lambda),
                z,
                b_v,
                alpha_v_deg: alpha,
                reversible: false,
                groove_depth: Dim::Ratio(1.75),
                inlet_diameter: Dim::Ratio(DEFAULT_INLET_RATIO),
                coeffs: EmpiricalCoeffs::defaults_for(d_ext, lubrication),
            },
            shaft: ShaftInput {
                steel,
                a_ram: empirical::default_a_ram(d_ext),
                d_override: None,
                l_d: None,
                out_radial_force: 0.0,
                out_arm: 0.0,
                motor_bearing: None,
                output_bearing: None,
            },
            supply: SupplyInput {
                p_komp,
                hose: Hose {
                    d: hose_d,
                    length: 5.0,
                    zeta_sum: 2.0 * zeta::QUICK_COUPLING,
                },
                q_komp_fad: None,
                tank: None,
            },
            gearbox: None,
            gearbox_next: Vec::new(),
        sealing: SealingInput::default(),
        print: PrintInput::default(),
        valve: ValveInput::default(),
        }
    }
}

/// Domyślny stosunek d_in / D_s (spec. D10).
pub const DEFAULT_INLET_RATIO: f64 = 0.117;

fn micro() -> DesignInput {
    DesignInput {
        name: "MICRO Ø22 (zwiad.pdf, wariant 1)".into(),
        motor: MotorInput {
            d_ext: mm(22.0),
            housing_material: HousingMaterial::HighTempResin,
            wall_safety: 3.5,
            wall: Dim::Explicit(mm(2.5)),
            cut_depth: 0.0,
            rotor: Dim::Explicit(mm(14.0)),
            delta_top: mm(0.10),
            length: Dim::Explicit(mm(15.0)),
            z: 4,
            b_v: mm(1.0),
            alpha_v_deg: 32.0,
            reversible: false,
            groove_depth: Dim::Ratio(1.75),
            inlet_diameter: Dim::Explicit(mm(2.0)),
            coeffs: EmpiricalCoeffs {
                eta_m0: 0.52,
                p_th: bar(1.85),
                k_start: 0.72,
                eps_fill: 0.85,
                k_leak: 1.45,
                v_tip_max: 16.0,
                c_d: C_D_DEFAULT,
            },
        },
        shaft: ShaftInput {
            steel: ShaftSteel::A2,
            a_ram: mm(3.0),
            d_override: None,
            l_d: None,
            out_radial_force: 0.0,
            out_arm: 0.0,
            motor_bearing: None,
            output_bearing: None,
        },
        supply: SupplyInput {
            p_komp: bar(6.0),
            hose: Hose {
                d: mm(4.0),
                length: 3.0,
                zeta_sum: 4.0,
            },
            q_komp_fad: None,
            tank: None,
        },
        gearbox: None,
        gearbox_next: Vec::new(),
        sealing: SealingInput::default(),
        print: PrintInput::default(),
        valve: ValveInput::default(),
    }
}

fn standard() -> DesignInput {
    DesignInput {
        name: "STANDARD Ø40 (zwiad.pdf, wariant 2)".into(),
        motor: MotorInput {
            d_ext: mm(40.0),
            housing_material: HousingMaterial::Pa12Cf,
            wall_safety: 3.5,
            wall: Dim::Ratio(0.125),
            cut_depth: 0.0,
            rotor: Dim::Ratio(0.84),
            delta_top: mm(0.15),
            length: Dim::Explicit(mm(22.0)),
            z: 6,
            b_v: mm(1.5),
            alpha_v_deg: 18.0,
            reversible: false,
            groove_depth: Dim::Ratio(1.75),
            inlet_diameter: Dim::Explicit(mm(3.5)),
            coeffs: EmpiricalCoeffs {
                eta_m0: 0.72,
                p_th: bar(0.55),
                k_start: 0.78,
                eps_fill: 0.85,
                k_leak: 1.18,
                v_tip_max: 17.5,
                c_d: C_D_DEFAULT,
            },
        },
        shaft: ShaftInput {
            steel: ShaftSteel::C45,
            a_ram: mm(4.5),
            d_override: None,
            l_d: None,
            out_radial_force: 0.0,
            out_arm: 0.0,
            motor_bearing: None,
            output_bearing: None,
        },
        supply: SupplyInput {
            p_komp: bar(6.0),
            hose: Hose {
                d: mm(8.0),
                length: 5.0,
                zeta_sum: 4.0,
            },
            q_komp_fad: None,
            tank: None,
        },
        gearbox: Some(PlanetarySpec {
            module: mm(0.7),
            z_s: 15,
            z_p: 15,
            z_r: 45,
            n_p: 3,
            b_w: mm(10.0),
            material: GearMaterial::Pa12Cf,
            eta_g: 0.88,
        }),
        gearbox_next: Vec::new(),
        sealing: SealingInput::default(),
        print: PrintInput::default(),
        valve: ValveInput::default(),
    }
}

fn heavy() -> DesignInput {
    DesignInput {
        name: "HEAVY Ø70 (zwiad.pdf, wariant 3)".into(),
        motor: MotorInput {
            d_ext: mm(70.0),
            housing_material: HousingMaterial::Pa12Cf,
            wall_safety: 3.5,
            wall: Dim::Ratio(0.10),
            cut_depth: 0.0,
            rotor: Dim::Ratio(0.85),
            delta_top: mm(0.20),
            length: Dim::Explicit(mm(36.0)),
            z: 6,
            b_v: mm(2.5),
            alpha_v_deg: 0.0,
            reversible: false,
            groove_depth: Dim::Ratio(1.75),
            inlet_diameter: Dim::Explicit(mm(6.5)),
            coeffs: EmpiricalCoeffs {
                eta_m0: 0.78,
                p_th: bar(0.40),
                k_start: 0.80,
                eps_fill: 0.85,
                k_leak: 1.12,
                v_tip_max: 18.0,
                c_d: C_D_DEFAULT,
            },
        },
        shaft: ShaftInput {
            steel: ShaftSteel::C45,
            a_ram: mm(5.5),
            d_override: None,
            l_d: None,
            out_radial_force: 0.0,
            out_arm: 0.0,
            motor_bearing: None,
            output_bearing: None,
        },
        supply: SupplyInput {
            p_komp: bar(6.5),
            hose: Hose {
                d: mm(12.0),
                length: 5.0,
                zeta_sum: 4.0,
            },
            q_komp_fad: Some(lpm(350.0)),
            tank: Some(Tank {
                volume: litre(200.0),
                p_charge: bar(8.0),
            }),
        },
        gearbox: Some(PlanetarySpec {
            module: mm(1.25),
            z_s: 16,
            z_p: 16,
            z_r: 48,
            n_p: 4,
            b_w: mm(18.0),
            material: GearMaterial::Pa12Cf,
            eta_g: 0.89,
        }),
        gearbox_next: Vec::new(),
        sealing: SealingInput::default(),
        print: PrintInput::default(),
        valve: ValveInput::default(),
    }
}

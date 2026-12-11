# Pneumatic Vane Motor Studio

[![Sponsor](https://img.shields.io/badge/Sponsor-%E2%9D%A4-ea4aaa?logo=githubsponsors&logoColor=white)](https://github.com/sponsors/procrastinating-pro)

Desktopowa aplikacja inżynierska w Rust do projektowania **pneumatycznych silników łopatkowych drukowanych w 3D** (FDM + mSLA): od średnicy korpusu albo wymaganego obciążenia do pełnej geometrii, osiągów, przekładni planetarnej, doboru części znormalizowanych i zaleceń DFM.

> ⚠️ **Bezpieczeństwo.** Silnik pracuje pod ciśnieniem do 8 bar i z prędkością nawet ponad 10 000 obr/min.
> Wydruki 3D mogą pęknąć bez ostrzeżenia. Testuj za osłoną, w okularach ochronnych, zaczynając od niskiego
> ciśnienia. Wyniki programu są szacunkowe (źródło wygenerowane przez AI, zob. „Data/Dane.md”) i nie zastępują
> obliczeń ani badań. Używasz na własną odpowiedzialność (zob. sekcje 7–8 [licencji](LICENSE)).

> **Status projektu:** Etap 7 zakończony — obliczenia (82 testy w workspace), GUI w stylu
> „Industrial Dark Mode”, eksport projektu (JSON), raportów (Markdown/CSV) i modelu 3D (STL)
> razem z przekładnią planetarną i zaworem LEWO–STOP–PRAWO oraz podgląd 3D całego złożenia w aplikacji.
> Wartości oznaczone ❓ (lista niżej, „Otwarte kwestie”) są tymczasowe.

![Projekt silnika — przekrój, wyniki i diagnostyka](zrzuty/projekt_silnika.png)

---

## Co program liczy

| Ścieżka | Wejście | Wynik |
|---|---|---|
| **B** — od średnicy | D_ext i proporcje (κ_r, λ_L, z, b_v, α_v…) | geometria statora/rotora, V_g, n₀, M_stall, P_max, kontrola kolizji rowków z wałem |
| **A** — od obciążenia | M_out, n_out + geometria | przełożenie i, wymagane ciśnienie p_req, zużycie powietrza Q_air, czas pracy ze zbiornika |
| **C** — zasilanie | p_komp, wąż (d, L, Σζ) | iteracyjny spadek ciśnienia na wężu, p_rob, skalowanie charakterystyki dla 2–8 bar |

Dodatkowo:

- **Dobór części znormalizowanych** — wał (HMH, docisk D-shaft, wpust DIN 6885), łożyska kulkowe/igiełkowe (L10h ≥ 2000 h, reguła -ZZ / -2RS), O-ringi pokryw, uszczelnienie wału (O-ring / X-ring / simmering) z wymiarami rowków.
  Łożyska wału silnika i wału wyjściowego można też wybrać ręcznie z katalogu (np. posiadane 626 i 607).
- **Weryfikator przekładni planetarnej** — warunki montażu i sąsiedztwa, grubość wieńca, piasta koła słonecznego, naprężenia Lewisa przy utyku.
- **Mocowanie satelitów** — łożysko igiełkowe HK, jeśli ścianka satelity pod nim ma ≥ 1.2 mm; wtedy sworzeń
  ma średnicę bieżni łożyska. W przeciwnym razie satelita obraca się bezpośrednio na sworzniu Ø3 mm
  (otwór +0.15 mm). Ta sama decyzja trafia do BOM, modelu 3D i drukowanych zamienników.
- **DFM** — korekty CAD i materiały dla Bambu Lab H2D (FDM) oraz Elegoo Saturn 4 Ultra 16K (mSLA).
- **Diagnostyka** — ustrukturyzowane komunikaty `Info` / `Warning` / `CriticalError` dla każdego warunku granicznego.
- **Eksport** — projekt i wyniki do JSON, raport BOM + DFM do Markdown / CSV.
- **Zawór LEWO–STOP–PRAWO** (silnik dwukierunkowy) — obrotowy suwak w tylnej pokrywie zasilany jednym wężem,
  gniazdo szybkozłączki M5…G1/2 dobierane z prędkości w przelocie (≤ 25 m/s), drukowany gwint walcowy
  z luzem i fazą, pokrętło z zatrzaskiem i ogranicznikiem (szczegóły: `cad/README.md`, założenie 19).

Presety startowe: **MICRO Ø22 mm**, **STANDARD Ø40 mm**, **HEAVY Ø70 mm**.

---

## Zrzuty ekranu

Zrzuty pokazują preset STANDARD Ø40 mm z przekładnią i = 4 (zrzut zaworu: jego wariant dwukierunkowy).

**Projekt silnika z wykonalnymi wariantami.** Lewy panel zawiera kierunek obrotów, listę wariantów
z przyciskiem „Zastosuj” i suwaki z kolorowymi strefami. Na środku jest przekrój z łopatkami
i portami, po prawej wymiary, obroty i zasilanie. Na dole diagnostyka z odnośnikami do wzorów.

![Wykonalne warianty](zrzuty/warianty.png)

**Przekładnia planetarna.** Cel na wyjściu i auto-dobór stopni, koła każdego stopnia oraz schemat
zazębienia ewolwentowego.

![Przekładnia](zrzuty/przekladnia.png)

**Podgląd 3D złożenia** z modelu OpenSCAD: całość i przekrój połówkowy.

![Podgląd 3D](zrzuty/podglad_3d.png)

![Podgląd 3D — przekrój](zrzuty/podglad_3d_przekroj.png)

**Zawór LEWO–STOP–PRAWO.** Silnik dwukierunkowy STANDARD z zaworem (κ_r = 0.86). Po lewej sekcja zaworu
z doborem gniazda AUTO: G1/4, przelot Ø6 mm, 22 m/s, suwak Ø23.4 mm. W przekroju tylnej pokrywy widać drukowany
gwint gniazda szybkozłączki, kanał zasilania i obrotowy suwak z pokrętłem.

![Zawór LEWO–STOP–PRAWO](zrzuty/zawor.png)

**Części i BOM.** Wał silnika i wał wyjściowy, łożyska z trwałością L10h, uszczelnienia i lista części.

![Części i BOM](zrzuty/czesci_bom.png)

**DFM H2D / Saturn.** Wymiary CAD po korektach dla klasy wielkości i tabela drukarek oraz materiałów.

![DFM](zrzuty/dfm.png)

**Stanowisko i eksport.** Zapis projektu, raporty, generowanie STL i arkusz porównania pomiarów
z modelem.

![Stanowisko i eksport](zrzuty/stanowisko.png)

---

## Źródła

Fizyka, wzory, katalogi części, reguły DFM i trzy przykłady liczbowe pochodzą z opracowania
`zwiad.pdf`. Jego treść jest w repozytorium jako [`data/Dane.md`](data/Dane.md), razem z opisem,
jak program rozstrzyga luki i sprzeczności w PDF. Każdy wzór i każda liczba w kodzie
ma odnośnik do niego (np. „wzór 12”, „rozdz. 4”) albo do rozstrzygnięcia D1–D31 opisanego
w komentarzu przy implementacji. Założenia konstrukcyjne modelu 3D są w `cad/README.md` ([ZAŁ.]).

> **Uwaga:** opracowanie `zwiad.pdf` zostało wygenerowane przez AI; wzory i dane katalogowe wymagają
> weryfikacji w literaturze i katalogach producentów przed użyciem w praktyce.

---

## Struktura (Cargo Workspace)

```
pneumatyczny_silnik_lopatkowy/
├─ Cargo.toml              # [workspace]
├─ run.sh                  # GUI | stl | raport | przekladnia | test
├─ kopiuj.sh               # kopia projektu bez plików z .gitignore (opcjonalnie .zip)
├─ data/Dane.md            # treść zwiad.pdf + rozstrzygnięcia luk i sprzeczności
├─ zrzuty/                 # zrzuty ekranu GUI użyte w README
├─ cad/                    # model OpenSCAD: pvm_motor.scad, build.sh, README (założenia [ZAŁ.])
│  └─ build/<wariant>/     # params.scad, stl/, asm/ (podgląd 3D), raport.txt, projekt.json
└─ crates/
   ├─ pvm-core/            # czysta biblioteka obliczeniowa, zero zależności UI
   │  ├─ src/
   │  │  ├─ physics/       # geometria, V_g, przepływ, wąż, osiągi, skalowanie
   │  │  ├─ parts/         # katalogi + dobór wału, łożysk, uszczelnień, zaworu (valve.rs)
   │  │  ├─ design.rs      # ścieżki B i C → DesignReport
   │  │  ├─ gearbox.rs     # przekładnia planetarna, Lewis
   │  │  ├─ gear_profile.rs# zarysy ewolwentowe, fazy zazębienia
   │  │  ├─ report.rs      # BOM / DFM → Markdown, CSV
   │  │  └─ dfm.rs, diagnostics.rs, units.rs, error.rs …
   │  ├─ examples/         # raport, przekladnia (wywoływane przez run.sh)
   │  └─ tests/            # regresja MICRO / STANDARD / HEAVY, zazębienie, przekładnia wielostopniowa,
   │                       # rowki rotora, zawór, raporty, przypadki brzegowe
   ├─ pvm-gui/             # eframe / egui / egui_plot
   │  └─ src/
   │     ├─ tabs/          # Projekt silnika | Przekładnia | Podgląd 3D | Części & BOM | DFM | Stanowisko & eksport
   │     ├─ widgets/       # przekrój 2D, schemat przekładni, podgląd 3D, wykresy, panel diagnostyki
   │     ├─ model3d.rs     # wczytywanie STL + złożenie z asm/place.txt
   │     └─ theme.rs       # Industrial Dark Mode
   └─ pvm-cad/             # pvm-core → params.scad / projekt.json
```

### Zasady inżynierskie

- Wewnątrz `pvm-core` wyłącznie **układ SI** (m, Pa, N·m, m³/s); mm, bar, mNm, obr/min i l/min tylko na granicy wejścia/wyjścia.
- Ciśnienia `p_komp`, `p_rob`, `p_th`, `p_req` to **nadciśnienia**.
- Brak `unwrap()` / `expect()` w `pvm-core`; błędy przez `thiserror`.
- Błąd wejścia → `Result::Err(PvmError)`; przekroczenie granicy inżynierskiej → diagnostyka (obliczenie liczy dalej, ile się da).
- **TDD**: trzy przykłady z rozdz. 4 `zwiad.pdf` jako testy regresyjne (tolerancje: 0.5 % dla wzorów bezpośrednich, 1.5 % dla łańcucha p_rob → Q_air → Δp, dobory katalogowe dokładnie).

---

## Budowanie i uruchamianie

Wymagania: stabilny Rust (edition 2024, rustup).

```bash
cargo test -p pvm-core          # testy regresyjne i brzegowe
cargo clippy --all-targets       # lint (unwrap/expect zabronione)
cargo run  -p pvm-gui --release # aplikacja desktopowa
cargo run -p pvm-core --example raport -- standard   # raport Markdown presetu na stdout
cad/build.sh standard            # model 3D + STL (openscad-nightly albo openscad), szczegóły: cad/README.md
```

To samo krócej przez `run.sh` (`./run.sh help` pokazuje listę):

```bash
./run.sh                         # GUI (release)
./run.sh projekt.json            # GUI od razu z projektem
./run.sh stl standard            # model 3D + STL: micro | standard | heavy | projekt.json
./run.sh raport heavy            # raport Markdown na ekran
./run.sh przekladnia standard 20 cad/projects/i20.json   # dobór stopni dla i = 20, zapis projektu
./run.sh test                    # cargo test --workspace
```

Kopia projektu bez `target/`, `cad/build/`, `eksport/` i innych plików z `.gitignore`
(nowe, niezacommitowane pliki też są kopiowane):

```bash
./kopiuj.sh ~/kopia_pvm          # kopia do folderu
./kopiuj.sh ~/kopia_pvm --zip    # kopia + archiwum ~/kopia_pvm.zip
```

---

## Obsługa GUI

| Akcja | Gdzie | Skrót |
|---|---|---|
| Otwórz / zapisz projekt (JSON) | menu PLIK, zakładka Stanowisko & eksport | Ctrl+O / Ctrl+S / Ctrl+Shift+S |
| Raport Markdown | menu PLIK, zakładka Części | Ctrl+E |
| BOM CSV, tabela DFM CSV | menu PLIK, zakładki Części i DFM | — |
| Model 3D (STL) | menu PLIK, zakładka Stanowisko & eksport → „Generuj STL” | — |

Pliki CSV mają separator `;` i BOM UTF-8, więc otwierają się poprawnie w polskim Excelu.
Eksport STL zapisuje projekt w `cad/projects/<nazwa>.json` i uruchamia `cad/build.sh` w tle (ok. 1 min).
Wynik trafia do `cad/build/<nazwa>/stl/`.
Satelity są tam jako komplet na jednym stole (`planets_k.stl`). W `stl/zamienniki/` są drukowane
zamienniki części kupnych do próbnego montażu z samego druku: kołki zatrzaskowe zamiast śrub,
łożyska wałeczkowe print-in-place i sworznie satelitów. Sworzeń ma średnicę bieżni łożyska HK
z BOM i drukowaną tuleję w miejsce łożyska. Gdy łożysko się nie mieści, sworzeń ma Ø3 mm i tuleja nie powstaje.
Drukowany sworzeń jest schodkowy: grubsza część wbija się na wcisk w jarzmo, a część pod satelitą
jest cieńsza o 0.3 mm, żeby satelita się nie zacinał. Służą do sprawdzenia
pasowań, a nie do pracy pod ciśnieniem (szczegóły: `cad/README.md`, założenie 18).

**Podgląd 3D** (zakładka „Podgląd 3D”) pokazuje całe złożenie z ostatniego eksportu: silnik,
przekładnię, łożyska i śruby. Obraz rysuje procesor, więc karta graficzna nie jest potrzebna.
Obsługa: LPM obrót, PPM przesunięcie, kółko zoom. Do dyspozycji są przekrój połówkowy, rozstrzelenie,
półprzezroczysty korpus i widoczność grup części. Po zmianie parametrów pojawia się
„MODEL NIEAKTUALNY” i model przebudowuje się sam po 1,5 s bez zmian (opcja „przebudowuj
automatycznie”; z openscad-nightly trwa to kilka sekund, ze starym openscad ok. 1–2 min). Do tego czasu widać poprzednią wersję.

**Przekładnia wielostopniowa** (zakładka „Przekładnia”) działa tak:
- Wpisujesz przełożenie i albo obroty wyjścia n_out, a program dobiera liczbę stopni i koła.
- Jeden stopień ma i = 3–6, powyżej program dodaje kolejne, najwyżej 4 stopnie.
- Każdy stopień sprawdzany jest osobno wzorem Lewisa, z momentem z wyjścia poprzedniego stopnia.
- Koła dobranych stopni można potem poprawiać ręcznie, a stopnie dodawać i usuwać.
- Bez GUI: `./run.sh przekladnia standard 20 cad/projects/i20.json`, potem `./run.sh stl cad/projects/i20.json`.
- Projekt JSON można otworzyć od razu poleceniem `./run.sh projekt.json`.

**Suwaki parametrów** mają kolorowy pasek liczony na bieżąco. Program przelicza cały projekt w 64
punktach zakresu suwaka, a pozostałe ustawienia zostawia bez zmian. Zielone oznacza OK, żółte
ostrzeżenie albo wyjście poza zakres z zwiad.pdf, czerwone błąd. Po najechaniu na pasek widać, co się
psuje w danym miejscu. Liczenie idzie w tle, a przy włączonym auto-doborze przekładnia jest dobierana
w każdym punkcie.

**Rowki łopatek:** program sprawdza najcieńsze miejsce rotora między sąsiednimi rowkami, z tym samym
minimum wydruku co piasta (spec. D6). Rowki, które nachodzą na siebie, to błąd krytyczny.

**Silnik dwukierunkowy** (na samej górze lewego panelu: „Kierunek obrotów” → „⇄ w obie strony”) ma rowki promieniowe, porty A/B
i wydech dolny. Na przekroju przełącza się kierunek zasilania. Rowki promieniowe sięgają bliżej wału,
więc zwykle trzeba zwiększyć κ_r (STANDARD: κ_r ≥ 0.86).

**Zawór LEWO–STOP–PRAWO** (lewy panel, sekcja „Zawór LEWO–STOP–PRAWO i szybkozłączka”):
- Włączenie zaworu przełącza silnik na dwukierunkowy.
- Rozmiar gniazda: AUTO albo wymuszony M5, G1/8, G1/4, G3/8, G1/2.
- Luz gwintu drukowanego ustawia się suwakiem 0–0.6 mm (domyślnie 0.25 mm).
- Linia stanu pod suwakiem pokazuje dobrany gwint i prędkość w przelocie.
- Wymiary zaworu są w zakładce „Części & BOM”. BOM zawiera szybkozłączkę, 2 O-ringi suwaka,
  2 O-ringi czołowe kanałów A/B i kołek ustalający.
- Model 3D dostaje część `valve_spool` (suwak z pokrętłem), a `cover_rear` staje się korpusem zaworu.
- Wyniki AUTO dla presetów: MICRO G1/8 (16 m/s), STANDARD G1/4 (22 m/s), HEAVY G1/2 (27 m/s, tylko informacja).
- Projekty JSON zapisane przed dodaniem zaworu wczytują się z wyłączonym zaworem.

**Łożyska wybrane ręcznie** (lewy panel, „Wał i uszczelnienia” → „Łożyska wału silnika” / „Łożyska wału wyjściowego”):
- „auto” to dobór z katalogu jak dotąd. Można też wybrać konkretne łożysko kulkowe, np. gdy masz je już w szufladzie.
- Średnica wału staje się równa otworowi łożyska (np. 607 → wał wyjściowy Ø7 mm). BOM, model 3D, gniazda i drukowane zamienniki dostają wymiary wybranego łożyska.
- Warunki doboru (D ≤ 0.58·D_ext, n_max ≥ 1.3·n₀, L10h ≥ 2000 h) nie odrzucają wyboru, tylko dają ostrzeżenie w diagnostyce.
- Błąd krytyczny pojawia się, gdy otwór łożyska jest mniejszy niż d_min wału z wytrzymałości albo gdy narzucona średnica wału nie pasuje do łożyska.
- Wykonanie Z / ZZ / RS / 2RS o tych samych wymiarach pasuje tak samo (np. 626Z jak 626-ZZ, 607RS jak 607-2RS).
- 607-2RS (7×19×6) dodano do katalogu poza zwiad.pdf [ZAŁ.]: nośność przyjęta jak dla 626 (te same wymiary zewnętrzne).
- Projekty JSON zapisane wcześniej wczytują się z doborem automatycznym.

**Wykonalne warianty** (lewy panel, pod kierunkiem obrotów) przeszukują siatkę z, κ_r, α_v, λ_L,
b_v i średnicy wlotu, czyli kilka tysięcy przeliczeń. Korpus, materiał, zasilanie i wał zostają bez
zmian. Na liście są tylko warianty bez błędów krytycznych, z przekładnią dobraną na nowo, jeśli jest
auto-dobór. Kolejność wyznacza wybrany cel (moc, moment albo najmniej powietrza na wat), a liczba uwag
jest podana obok. Lista zawsze zawiera obecny projekt do porównania i najlepszy wariant bez uwag, jeśli
taki istnieje. Kod: `pvm_core::optimize`, bez nowych wzorów, bo każdy kandydat to zwykłe `design()`.

## Plan prac

| Etap | Zakres | Status |
|---|---|---|
| 1 | Analiza `zwiad.pdf`, specyfikacja danych, architektura | ✅ gotowe (specyfikacja wchłonięta w kod i testy) |
| 2 | `pvm-core` + testy z przykładów MICRO / STANDARD / HEAVY | ✅ gotowe |
| 3 | `pvm-gui`: presety, suwaki, przekrój 2D z podświetleniem kolizji, wykresy | ✅ gotowe |
| 3b | Model 3D silnika (OpenSCAD → STL), `pvm-cad` | ✅ gotowe |
| 4 | Eksport BOM / DFM (Markdown, CSV), projekt JSON, STL z GUI, motyw Industrial Dark | ✅ gotowe (36 testów) |
| 5 | Zazębienie ewolwentowe (schemat + 3D), przekładnia w STL, zakładka „Podgląd 3D” | ✅ gotowe (42 testy) |
| 6 | Przekładnia wielostopniowa: dobór do zadanego przełożenia, weryfikacja per stopień, 3D | ✅ gotowe (52 testy) |
| 7 | Mocowanie satelitów (łożysko albo sworzeń) w BOM i CAD; zawór LEWO–STOP–PRAWO z gniazdem szybkozłączki; ręczny wybór łożysk; openscad-nightly | ✅ gotowe (82 testy); pierwszy wydruk w całości z FDM składa się, po lekkim szlifowaniu działa |

### Weryfikacja w trakcie prac

Ile razy kod i model sprawdzano podczas powstawania projektu (etapy 1–7, policzone z zapisów sesji):

| Rodzaj sprawdzenia | Liczba uruchomień |
|---|---|
| Testy automatyczne (`cargo test`) | 63 |
| Lint (`cargo clippy`) | 39 |
| Budowa modelu 3D w OpenSCAD (pełne budowy i przekroje kontrolne) | 86 |
| Zrzuty ekranu GUI do oceny wyglądu | 35 |

Liczone są uruchomienia, nie tylko udane przebiegi: wliczone są też te, które wykryły błąd do poprawy.
Stan końcowy: 82 testy przechodzą, clippy bez ostrzeżeń, wszystkie presety budują się w OpenSCAD.
**Pierwszy wydruk fizyczny:** silnik wydrukowany w całości z FDM składa się w całości.
Prosto z drukarki rotor się zacina, ale po lekkim szlifowaniu działa. Luzy w programie (osiowy
0.10–0.12 mm, rowek łopatki +0.08 mm, otwór statora +0.05 mm) zakładają tuleję statora z mSLA
i splanowane czoła. Przy druku w całości z FDM trzeba to nadrobić szlifowaniem: czoła rotora
i pokryw na P800 na szkle, łopatki na grubość. Program celowo nie ma osobnego trybu luzów pod FDM.
Wydruku z tuleją statora z mSLA i próby pod ciśnieniem jeszcze nie było.

### Otwarte kwestie (wartości tymczasowe w kodzie)

Wymagają danych od autora projektu (w kodzie przy każdej z nich jest komentarz z kodem D…):

- **D19a** — źródło zginania ≈ 6 Nm na wale wyjściowym w przykładzie HEAVY,
- **D29** — pełne korekty średnicy czopa pokrywy (komórka tabeli ucięta w PDF),
- **D30** — R_m dla PA12-CF i żywicy Tough 2.0,
- **D5, D12, D15, D24, D26** — głębokość wycięć w ściance, tarcie poza zakresem Blasiusa, próg piasty słonecznego, łożyska satelitów, katalog O-ringów.

---

## Drukarki i materiały docelowe

- **Bambu Lab H2D** (FDM): korpus, pokrywy, rotor (Ø40+), łopatki, koła zębate — PA12-CF (alternatywy: PET-CF, PC, PA6-CF), uszczelki TPU.
- **Elegoo Saturn 4 Ultra 16K** (mSLA): tuleja statora (gładź cylindra), elementy MICRO — żywica High-Temp / Engineering Rigid, Tough 2.0.

---

## Wsparcie

Projekt jest darmowy i otwarty. Jeśli Ci się przydał, możesz wesprzeć dalszą pracę, filament
i sprzęt do testów przez **[GitHub Sponsors](https://github.com/sponsors/procrastinating-pro)**.
Dziękuję! ❤️

---

## Licencja

Copyright 2026 procrastinating-pro, whatever-man

Projekt jest udostępniany na licencji **Apache 2.0**, pełny tekst jest w pliku [`LICENSE`](LICENSE), a informacja o autorach w [`NOTICE`](NOTICE).
Wolno go używać, zmieniać i rozpowszechniać, także komercyjnie, pod warunkiem zachowania informacji
o licencji i autorze oraz oznaczenia zmienionych plików. Licencja obejmuje też patenty
autorów wkładu (sekcja 3), ale nie daje prawa do nazwy projektu (sekcja 6).

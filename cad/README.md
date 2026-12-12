# Model 3D silnika (OpenSCAD)

Model jest parametryczny. Każdy wymiar obliczeniowy pochodzi z `pvm-core` (ścieżka B, dobory wału,
łożysk i uszczelnień, korekty DFM). Plik `pvm_motor.scad` dodaje wyłącznie **konstrukcję**, czyli
sposób połączenia części.

## Szybki start

```bash
cad/build.sh standard        # albo: micro | heavy
```

Skrypt używa `openscad-nightly` (backend Manifold, cały wariant w kilka sekund), a gdy go nie ma, zwykłego
`openscad` 2021 (CGAL). Z zaworem CGAL renderuje gwint pokrywy kilka minut. Inny program wskazuje
zmienna `OPENSCAD=…`.

Skrypt:
1. uruchamia `pvm-cad`, który liczy projekt i zapisuje `cad/build/<wariant>/params.scad`;
2. tworzy `cad/build/<wariant>/motor.scad` (params + model);
3. eksportuje `stl/stator.stl, rotor.stl, vane.stl, cover_front.stl, cover_rear.stl, shaft.stl`,
   a przy wariancie z przekładnią także `sun_gear`, dla każdego stopnia k `ring_gear_k, carrier_k, planets_k`
   (komplet N_p satelitów na jednym stole) oraz `gear_cover, output_shaft`, a z zaworem
   (założenie 19) `valve_spool` (suwak z pokrętłem; `cover_rear` jest wtedy korpusem zaworu);
4. eksportuje do `stl/zamienniki/` drukowane zamienniki części kupnych do próbnego montażu
   (założenie 18): `snap_pins` (kołki zatrzaskowe zamiast śrub), `print_bearings_motor` i
   `print_bearings_output` (po 2 łożyska wałeczkowe print-in-place), `print_seals` (uszczelki z TPU 85A), `planet_pins_k` (sworznie
   satelitów), `planet_bushings_k` (tuleje w miejsce HK, tylko gdy satelita ma gniazdo HK);
5. eksportuje do `asm/` części w położeniu montażowym (łopatki, satelity, części kupne) oraz
   `place.txt` (transformacje „montaż → druk”). Z tego katalogu korzysta zakładka **Podgląd 3D** w GUI;
6. zapisuje `raport.txt`: grubości pokryw, długość śrub, kontrole ścianek, dane przekładni;
7. zapisuje `projekt.json`, czyli wejście, z którego powstał model. GUI porównuje je z bieżącym projektem.

Pojedyncza część lub podgląd:

```bash
openscad-nightly cad/build/standard/motor.scad                 # GUI: F5 podgląd, F6 render
openscad-nightly -D 'part="rotor"' -o rotor.stl cad/build/standard/motor.scad
openscad-nightly -D 'part="section_mid"' --camera=0,0,120,0,0,0 --projection=o -o przekroj.png cad/build/standard/motor.scad
```

`part` = `assembly` | `assembly_cut` | `section_mid` | `section_gear` | `stator` | `rotor` | `vane` | `cover_front` |
`cover_rear` | `shaft` | `sun_gear` | `planet_gear_k` | `planets_k` | `ring_gear_k` | `carrier_k` | `gear_cover` |
`output_shaft` | `valve_spool` | `snap_pins` | `print_bearings_motor` | `print_bearings_output` | `print_seals` | `planet_pins_k` | `planet_bushings_k`
(k = 1…liczba stopni; `-D gear_stage=k` wybiera stopień dla `section_gear`).
Części eksportowane są w orientacji do druku (oś Z ‖ oś silnika, łopatka płasko).

## Skąd biorą się wymiary

| Element | Źródło |
|---|---|
| D_ext, D_s, D_r, e, z, b_v, α_v, g_row, L, d_in | ścieżka B, wzory 7–11 (D8, D9) |
| Otwór statora | D_s + korekta skurczu mSLA (DFM) |
| Rotor | L − Δ_ax (środek zakresu DFM) |
| Rowek łopatki / łopatka | b_v + luz DFM; łopatka L − 0.06 mm, wysokość = g_row |
| Wał, ścięcie D / wpust | wzory 25–27, D18, D20, DIN 6885 |
| Gniazda łożysk | wzór 28; D + korekta H2D |
| Czop pokrywy, rowek O-ringu | wzór 29; korekty H2D (D29 — wartości tymczasowe ❓) |
| Uszczelnienie wału | D27 (simmering → gniazdo D×B; O-ring/X-ring → rowek w otworze) |
| Koła zębate | m, z_s/z_p/z_r, N_p, b_w (wzory 16–24); zarys ewolwentowy 20°, d_f = m(z−2.5) |
| Liczba stopni i ich koła | `pvm_core::gear_synth` — zadane przełożenie, i = 3–6 na stopień (zwiad.pdf), Lewis per stopień |
| Fazy zazębienia satelitów i wieńca | `pvm_core::gear_profile::mesh_phases` (testy bez kolizji) |
| Luz na bokach zębów | offset boku z DFM (H2D / Saturn) |
| Wał wyjściowy, łożyska wyjścia, łożysko satelity | dobory pvm-core (wzory 25–28) |

## Założenia konstrukcyjne [ZAŁ.] — nie ma ich w zwiad.pdf

1. **Mocowanie:** kołnierze z 4 śrubami (decyzja użytkownika): M2 dla MICRO, M3 dla STANDARD,
   M4 dla HEAVY. Otwory przelotowe ISO 273 (średnie), łeb DIN 912. Oś śruby leży tuż za D_ext;
   śruby są pod 0/90/180/270°, żeby ominąć porty.
2. **Czop pokrywy:** szerokość rowka O-ringu + 2 × max(1 mm, 0.5·CS), zaokrąglone w górę do 0.5 mm.
3. **Pokrywa przednia:** od zewnątrz gniazdo łożyska, pod nim uszczelnienie ciśnieniowe
   („przed łożyskiem”, rozdz. 4), a do komory ścianka t_min,tech. Otwór wału ma Ø d + 0.2 mm.
4. **Pokrywa tylna:** ślepe gniazdo łożyska od strony komory, łożysko cofnięte o 0.3 mm od czoła
   rotora. Tył jest zamknięty, więc drugie uszczelnienie nie jest potrzebne (BOM: 1 uszczelnienie wału).
5. **Porty:** promieniowe Ø d_in w połowie długości komory, WLOT pod 133°, WYLOT pod 313°.
   Wylot ma tę samą średnicę co wlot. Gwint i złączka nie są modelowane.
6. **D-shaft:** ścięcie biegnie od rotora do **tylnego końca wału**. Rotor nasuwa się od tyłu
   i opiera o koniec ścięcia (ustalenie osiowe). Wada: tylne łożysko siedzi na ścięciu. Zamkniętego
   ścięcia o długości l_D nie da się zmontować z jednoczęściowym rotorem.
7. **Czop wyjściowy wału:** bez przekładni 3·d, bez ścięcia, do sprzęgła. Z przekładnią wał kończy
   się na dolnym czole koła słonecznego, a pod kołem ma podwójne ścięcie (albo wpust, jeśli silnik ma wpust).
8. **Znacznik orientacji:** wgłębienie Ø1 mm przy śrubie na 90° (strona mimośrodu) na kołnierzu
   statora i na pokrywach. Pokrywy trzeba złożyć znacznikami do siebie, inaczej gniazda łożysk nie
   trafią w oś rotora.

9. **Oś przekładni = oś WAŁU**, nie osi korpusu. Wał leży w mimośrodzie e, a pvm-core liczy t_rim
   względem osi wału. Obudowa wieńca jest więc kołem D_ext wokół osi wału, połączonym z kołnierzem
   na osi korpusu. Śruby są te same, wydłużone o pakiet przekładni.
10. **Układ osiowy przekładni** (od czoła pokrywy przedniej): dno t_min,tech, które dociska łożysko
    przednie silnika → dla każdego stopnia: luz 0.3 → koła b_w → luz 0.3 → jarzmo
    max(2·t_min, 1.5·d_sworznia) → luz 0.3 → na końcu pokrywa wyjścia z 2 łożyskami wału wyjściowego
    i przegrodą t_min,tech.
11. **Satelity:** łożysko igiełkowe tylko wtedy, gdy ścianka pod zębami ma ≥ 1.2 mm (D24). W przeciwnym
    razie satelita obraca się bezpośrednio na sworzniu z luzem 0.15 mm (STANDARD: HK0408 → sworzeń Ø4).
    Sworzeń jest wciśnięty w jarzmo (otwór −0.05 mm).
12. **Jarzmo** ma średnicę m(z_r − 2) − 1, więc mieści się w głowach zębów wieńca. Jarzmo ostatniego
    stopnia jest osadzone na wale wyjściowym ze ścięciem lub wpustem; piasta opiera się o bieżnię
    wewnętrzną łożyska.
13. **Przekładnia wielostopniowa:** koło słoneczne stopnia k+1 jest jednolite z jarzmem stopnia k
    (jedna część `carrier_k`, drukowana słonecznym do góry). Jarzma pośrednie nie mają łożysk:
    są „pływające”, centrują je satelity następnego stopnia.
14. **Obudowa wieńca** to osobny segment z kołnierzami dla każdego stopnia (`ring_gear_k`), więc
    stopnie o różnych wieńcach da się złożyć po kolei. Wszystkie segmenty skręcają te same 4 śruby.
15. **Dobór kół** (`gear_synth`): z_s 12–20 (zakres tablicy Lewisa), z_p ≥ 12, moduł z szeregu
    0.5–2.0 mm, b_w poszerzane do wymogu Lewisa, ale najwyżej do 0.6·D_ext. Jeśli korpus jest
    za mały na koła, które przeniosą moment, dobór i tak trzyma zadane przełożenie, a przeciążenie
    zgłasza diagnostyka (ToothShear).
16. **Silnik dwukierunkowy** (`reversible = 1`): rowki promieniowe (α_v = 0), port A pod 133°,
    port B pod 47° (symetrycznie względem linii uszczelnienia na 90°), wydech pomocniczy pod 270°
    (największa szczelina), wszystkie o średnicy d_in. Śruby przeniesione na 20°/160°/225°/315°, żeby
    nie zasłaniały złączek. Do zmiany kierunku potrzebny rozdzielacz 5/3 albo 4/3.
17. **Wierzchołek łopatki** od strony statora jest zaokrąglony półkolem R = b_v/2 (`vane_tip_r`).
    Łuk ślizga się po statorze przy każdym pochyleniu rowka i w obu kierunkach obrotu. W złożeniu
    środek łuku leży w odległości R_s − R od osi statora, więc łopatka styka się ze statorem bez
    wcinania się w niego. Całkowita wysokość łopatki nadal wynosi g_row. Obliczenia pvm-core
    zaokrąglenia nie uwzględniają, bo zwiad.pdf go nie opisuje.
18. **Zamienniki drukowane do próbnego montażu** (`stl/zamienniki/`). Pozwalają złożyć cały model
    z samego druku i wyłapać kolizje, ale **nie zastępują części kupnych w pracy**:
    - **Kołki zatrzaskowe** zamiast śrub: Ø = otwór − 0.3 mm, łeb jak DIN 912, długość = chwyt + 0.2 mm,
      na końcu rozcięty zatrzask (szczelina 0.35·Ø, zaczep 0.45·szczeliny na stronę). Drukowane leżąco,
      spód i wierzch ścięte do 0.8·Ø, żeby warstwy biegły wzdłuż kołka. Wkłada się je od strony
      przekładni (jak łby śrub), zatrzask wychodzi za pokrywą tylną. Nie trzymają ciśnienia komory.
    - **Łożyska wałeczkowe print-in-place** o wymiarach d × D × B łożyska stalowego: pierścienie z rowkiem V
      (głębokość min(0.8, B/5)), wałeczki w kształcie podwójnego stożka (same trzymają się osiowo),
      bez koszyka, ścianka pod rowkiem 0.8 mm, łączny luz wałeczka do obu bieżni `pb_gap`
      = 0.2 mm (suwak „Luz łożysk drukowanych” w panelu „Wał i uszczelnienia”, zapisywany w projekcie;
      za mały — zrośnie się, za duży — luźne, a od ½ głębokości rowka wałeczki wypadają — build to zgłasza). Otwór + 0.08 mm jak gniazda H2D. Gdy na wałeczki brakuje miejsca (promień < 0.9 mm,
      np. 684-ZZ w MICRO), powstaje tuleja ślizgowa. Tylko do obracania ręką i krótkich prób na niskim
      ciśnieniu: przy obrotach roboczych (kilka tysięcy obr/min) szybko się zużyją.
    - **Łożyska HK satelitów**: drukowana tuleja (wałeczki nie mieszczą się w ściance ≈ 2 mm).
    - **Sworznie satelitów**: schodkowe. Część wbijana w jarzmo (długość grubości jarzma) ma pełną
      średnicę sworznia i trzyma się na wcisk. Część, na której obraca się satelita (albo drukowana
      tuleja), jest cieńsza o `pp_relief` = 0.3 mm, bo z luzem samego otworu (+0.15 mm) drukowany
      sworzeń się zacina. Drukowane leżąco, ze ścięciem 10 % cieńszej średnicy od spodu.
    - **Uszczelki z TPU 85A** (`print_seals`): komplet w jednym pliku — 2 O-ringi pokryw, pierścień wału
      (albo simmering), z zaworem 2 O-ringi suwaka i 2 czołowe A/B. O-ring drukuje się jako pierścień
      o przekroju CS × CS ze ściętymi narożami 0.2·CS, o tym samym ID: zacisk w rowku taki jak
      O-ringu (22 % statycznie, 10 % na wale), wypełnienie rowka ≈ 87 %. Simmering → tuleja z wargą
      45° skierowaną ku komorze (spód z druku do łożyska, otwarta strona wargi do komory), wcisk
      w gniazdo +0.2 mm, warga z wciskiem 0.5 mm na średnicy wału.
      Druk: 100 % wypełnienia, warstwa 0.1–0.15 mm, wolno (15–25 mm/s), bez retrakcji albo krótka,
      przy CS < 1.2 mm dysza 0.2 mm (build to zgłasza). Uszczelki statyczne trzymają niskie ciśnienie
      prób; na wale TPU ma duże tarcie i szybko się wyciera — przed pracą przy obrotach roboczych
      wymień na NBR/FKM. Rowki posmaruj smarem silikonowym.
    Zalecenia druku: H2D, PA12-CF albo PETG do prób, dysza 0.4 mm (łożyska lepiej 0.2 mm), bez podpór.
19. **Zawór LEWO–STOP–PRAWO w tylnej pokrywie** (tylko silnik dwukierunkowy, panel „Zawór
    LEWO–STOP–PRAWO i szybkozłączka”). Dobór liczy pvm-core (`parts::valve`), model tylko go buduje.
    - **Gniazdo szybkozłączki.** AUTO wybiera najmniejszy gwint walcowy, przy którym prędkość
      w przelocie szybkozłączki v = Q_rzecz / (π·d²/4) ≤ 25 m/s. Q_rzecz = Q_air/Π = V_g·(n_opt/60)·ε_fill·k_leak
      (wzory 6 i 18) w punkcie mocy maksymalnej. Powyżej 30 m/s pojawia się ostrzeżenie o dławieniu.
      Na biegu jałowym n₀ silnik bez obciążenia dławi się na własnym dolocie d_in, więc V_g·n₀ zawyżałoby pobór dwukrotnie.
      Tablica w kodzie:

      | Gwint | Zarys | D × P [mm] | D₁ [mm] | Długość gwintu | Ścianka bossu | Przelot = kanały | Wąż |
      |---|---|---|---|---|---|---|---|
      | M5 | ISO 261, 60° | 5.000 × 0.800 | 4.134 | 5 | 4.0 | Ø2.5 | Ø4 |
      | G1/8 | ISO 228-1, 55° | 9.728 × 0.907 | 8.566 | 8 | 4.0 | Ø4.0 | Ø6 |
      | G1/4 | ISO 228-1, 55° | 13.157 × 1.337 | 11.445 | 11 | 5.0 | Ø6.0 | Ø8 |
      | G3/8 | ISO 228-1, 55° | 16.662 × 1.337 | 14.950 | 12 | 6.0 | Ø8.0 | Ø10 |
      | G1/2 | ISO 228-1, 55° | 20.955 × 1.814 | 18.632 | 14 | 7.5 | Ø10.0 | Ø12 |

      Ścianka bossu = max(tablica, 0.35·D). Przeloty i obrysy to typowe wartości szybkozłączek wtykowych.
    - **Gwint drukowany**: prawdziwa helisa (zarys trapezowy, wierzchołek P/8 albo 0.1·P), luz promieniowy
      `th_clear` = 0.25 mm (suwak w GUI), fazowanie 45° na wejściu, podcięcie 1 mm za gwintem. Oś gwintu
      jest prostopadła do stołu, więc warstwy nie rozwarstwiają się pod naciskiem. Szybkozłączka uszczelnia się
      czołowo na płaskiej przylgi o średnicy obrysu złączki.
    - **Suwak** ma oś w osi statora. Porty P/A/B leżą na jednym poziomie, P = 0°, A = +90°, B = −90°.
      Obrót wynosi ±45°. Kieszeń na obwodzie łączy P z A albo z B. Ma kąty ±(45° + w), wysokość 1.5·d,
      strop sfazowany 45°, a jej pole jest ≥ π·d²/4. Cztery otwory ±90°, ±135° prowadzą do kanału wydechu
      w osi. Wylot jest przez środek pokrętła. Port mieści się w półkącie w ≤ 15°, więc między kieszenią a
      otworami zostaje ≥ 15° przylgi. Średnica suwaka wynika z ID O-ringu (naciąg 4 % na dnie rowka dynamicznego 0.9·CS).
      Otwór korpusu ma +0.1 mm, a suwak −0.2 mm. Suwak trzyma osiowo stalowy kołek styczny do rowka (otwór ślepy ‖ Y).
    - **Pokrętło** jest jedną częścią z suwakiem. Tarcza i dźwignia są nad nakrętkami śrub. Zatrzask ma
      języczek 1.6 mm wzdłuż dźwigni i wypust 45° wchodzący we wgłębienia na pokrywie (napięcie wstępne 0.4 mm).
      Ogranicznik ±45° to kołek pod tarczą w łukowym rowku pokrywy. Litery P / 0 / L na tarczy
      ustawiają się pod trójkątnym znacznikiem przy szybkozłączce. Widok od tyłu: dźwignia w dół to STOP,
      w prawo PRAWO (P→A), w lewo LEWO (P→B).
    - **Kanały A/B**: okno w komorze (Ø d_in, łezka) → kanał osiowy Ø d w żeberku statora →
      O-ring czołowy (rowek statyczny w pokrywie, ≥ 0.8 mm do otworów śrub) → kanał łezkowy wokół
      suwaka, między suwakiem a śrubami albo, gdy się nie mieści, na zewnątrz nich (MICRO, wtedy obrys pokrywy rośnie).
      Wydech dolny statora (270°) zostaje otwarty jak dotąd.
    - **Druk bez podpór**: pokrywa leży tyłem na stole. Kanały poziome mają strop łezkowy 45°, ślepe dna
      (otwór suwaka, wydech) są stożkami 45°, a wszystkie elementy na tylnej ścianie są wgłębieniami.
      Stożkowe dno otworu suwaka nad łożyskiem kosztuje ok. R_v grubości pokrywy. Pokrywa ma T_r ≈ 36 / 48 / 68 mm
      (MICRO / STANDARD / HEAVY). Suwak leży pokrętłem na stole. Rowki O-ringów mają krótki zwis
      0.9·CS (do 2.25 mm), co FDM mostkuje.
    - **Szczelność**: między portami uszczelnia tylko pasowanie suwaka (luz 0.15 mm). Przy ciągłej pracy
      trzeba nasmarować suwak smarem do pneumatyki. O-ringi odcinają tylko atmosferę z przodu i z tyłu.

## Czego model jeszcze nie ma

- Gniazd na sprężynki pod łopatkami i podcięcia zasilającego w czole rotora (rozdz. 5 pkt 2):
  PDF nie podaje ich wymiarów.
- Ustalenia osiowego wału (pierścienie Segera / podkładki DIN 988 do regulacji Δ_ax).
- Ustalenia osiowego jarzma i satelitów (podkładki); luzy osiowe 0.3 mm są założeniem.
- Podziału statora na tuleję mSLA i korpus FDM. Teraz to jedna część, z otworem korygowanym jak dla Saturna.

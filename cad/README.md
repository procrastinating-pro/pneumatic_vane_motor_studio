# Model 3D silnika (OpenSCAD)

Model jest parametryczny. Każdy wymiar obliczeniowy pochodzi z `pvm-core` (ścieżka B, dobory wału,
łożysk i uszczelnień, korekty DFM). Plik `pvm_motor.scad` dodaje wyłącznie **konstrukcję**, czyli
sposób połączenia części.

## Szybki start

```bash
cad/build.sh standard        # albo: micro | heavy
```

Skrypt:
1. uruchamia `pvm-cad`, który liczy projekt i zapisuje `cad/build/<wariant>/params.scad`;
2. tworzy `cad/build/<wariant>/motor.scad` (params + model);
3. eksportuje `stl/stator.stl, rotor.stl, vane.stl, cover_front.stl, cover_rear.stl, shaft.stl`,
   a przy wariancie z przekładnią także `sun_gear`, dla każdego stopnia k `ring_gear_k, carrier_k, planet_gear_k`
   oraz `gear_cover, output_shaft`;
4. eksportuje do `asm/` części w położeniu montażowym (łopatki, satelity, części kupne) oraz
   `place.txt` (transformacje „montaż → druk”). Z tego katalogu korzysta zakładka **Podgląd 3D** w GUI;
5. zapisuje `raport.txt`: grubości pokryw, długość śrub, kontrole ścianek, dane przekładni;
6. zapisuje `projekt.json`, czyli wejście, z którego powstał model. GUI porównuje je z bieżącym projektem.

Pojedyncza część lub podgląd:

```bash
openscad cad/build/standard/motor.scad                         # GUI: F5 podgląd, F6 render
openscad -D 'part="rotor"' -o rotor.stl cad/build/standard/motor.scad
openscad -D 'part="section_mid"' --camera=0,0,120,0,0,0 --projection=o -o przekroj.png cad/build/standard/motor.scad
```

`part` = `assembly` | `assembly_cut` | `section_mid` | `section_gear` | `stator` | `rotor` | `vane` | `cover_front` |
`cover_rear` | `shaft` | `sun_gear` | `planet_gear_k` | `ring_gear_k` | `carrier_k` | `gear_cover` | `output_shaft`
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

## Czego model jeszcze nie ma

- Gniazd na sprężynki pod łopatkami i podcięcia zasilającego w czole rotora (rozdz. 5 pkt 2):
  PDF nie podaje ich wymiarów.
- Ustalenia osiowego wału (pierścienie Segera / podkładki DIN 988 do regulacji Δ_ax).
- Ustalenia osiowego jarzma i satelitów (podkładki); luzy osiowe 0.3 mm są założeniem.
- Podziału statora na tuleję mSLA i korpus FDM. Teraz to jedna część, z otworem korygowanym jak dla Saturna.

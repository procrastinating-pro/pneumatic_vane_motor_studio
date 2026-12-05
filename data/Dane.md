# Dane — pneumatyczny silnik łopatkowy drukowany 3D

> Przepisane z `Dane.pdf` (26 stron, eksport z Dokumentów Google). Treść, wzory i liczby jak
> w oryginale; poprawiony jedynie zapis (LaTeX, tabele Markdown). Numeracja wzorów (1)–(29)
> zgodna z PDF — do niej odwołuje się kod (`wzory 7–11`, `wzór 17` itd.).
>
> Dokument uzupełniono o to, co zostało już zaimplementowane w `pvm-core` (rozstrzygnięcia
> D1–D31 zaakceptowane przy budowie programu). Treść PDF została bez zmian, a dopiski są oznaczone:
>
> | Znak | Znaczenie |
> |---|---|
> | 🔧 | Uzupełnienie lub poprawka według implementacji (`pvm-core`), z numerem rozstrzygnięcia **Dn** |
> | 📚 | Dana spoza PDF (katalog producenta, norma) — przyjęta w programie, do potwierdzenia u dostawcy |
> | ❓ | Wartość tymczasowa w programie — PDF jej nie podaje (ucięta albo brak) |
>
> Fragmenty ucięte w samym PDF (tekst wychodzi poza komórkę i nie ma go w warstwie tekstowej)
> uzupełniono z wzorów PDF, z przykładów rozdz. 4 albo z wartości używanych w programie — za każdym
> razem z oznaczeniem źródła.

## Spis treści

1. [Fizyka, ciśnienie i efekt skali (STANDARD ⌀40 mm vs MICRO)](#1-fizyka-ciśnienie-i-efekt-skali-standard-40-mm-vs-micro)
2. [Kompletny model matematyczny](#2-kompletny-model-matematyczny)
3. [Reguły i tabele doboru: wał, łożyska, uszczelnienia](#3-reguły-i-tabele-doboru-wał-łożyska-uszczelnienia)
4. [Przykłady liczbowe (do ręcznej weryfikacji obliczeń)](#4-przykłady-liczbowe-do-ręcznej-weryfikacji-obliczeń)
5. [Podział na drukarki (BBL H2D vs Saturn 4 Ultra 16K) i realia warsztatowe](#5-podział-na-drukarki-bbl-h2d-vs-saturn-4-ultra-16k-i-realia-warsztatowe)
6. [🔧 Jak program stosuje te dane (rozstrzygnięcia D1–D31)](#6--jak-program-stosuje-te-dane-rozstrzygnięcia-d1d31)
7. [🔧 Rozszerzenia w programie spoza PDF](#7--rozszerzenia-w-programie-spoza-pdf)

---

## 1. Fizyka, ciśnienie i efekt skali (STANDARD ⌀40 mm vs MICRO)

### Mechanizm powstawania momentu w silniku łopatkowym

W silniku łopatkowym cylindryczny wirnik (rotor) o promieniu $R_r = D_r/2$ jest osadzony
mimośrodowo o wartość $e$ względem wewnętrznej gładzi cylindra (statora) o promieniu
$R_s = D_s/2$. W punkcie najmniejszego zbliżenia ($\varphi = 0$) rotor dzieli od statora jedynie
szczelina uszczelniająca $\delta_{top}$. Po przeciwnej stronie ($\varphi = \pi$) tworzy się
maksymalna przestrzeń robocza o wysokości $h_{\max} = 2e + \delta_{top}$.

W dowolnym położeniu kątowym $\varphi$ wysunięcie łopatki poza obrys rotora wynosi w przybliżeniu:

$$h(\varphi) \approx e(1 - \cos\varphi) + \delta_{top}$$

Sprężone powietrze doprowadzane do strefy rozszerzającej się między dwiema sąsiednimi łopatkami
wywiera ciśnienie na obie ich powierzchnie. Ponieważ łopatka prowadząca (bliżej $\varphi = \pi$)
jest wysunięta głębiej niż łopatka tylna, powstaje niezrównoważone pole czynne
$A_{czyn}(\varphi) = L \cdot \Delta h(\varphi)$. Siła parcia $F_p = \Delta p \cdot A_{czyn}$ działa
na ramieniu $r_{śr}(\varphi) = R_r + \frac{h(\varphi)}{2}$, wymuszając obrót wirnika. W bilansie
pełnego obrotu o geometrycznej objętości skokowej $V_g$ (przy pełnym napełnianiu) moment
teoretyczny wynosi:

$$M_{teor} = \frac{\Delta p \cdot V_g}{2\pi}$$

### Rola siły odśrodkowej vs sprężynek dociskowych przy rozruchu

Szczelność komór wymaga ciągłego przylegania krawędzi wierzchołkowych łopatek do gładzi statora:

- **Praca ustalona ($\omega > 0$):** łopatkę o masie $m_v$ dociska siła odśrodkowa
  $F_{odś} = m_v \omega^2 r_{śr,v}$, wspomagana ciśnieniem zasilającym doprowadzanym kanałami
  bocznymi pod podstawę rowków ($F_{p,pod} = p_{pod}\, b_v L$).
- **Rozruch ($\omega = 0$):** siła odśrodkowa jest równa zeru. Jeśli łopatki opadną w głąb
  rowków (pod własnym ciężarem lub wskutek tarcia o ścianki rowka), sprężone powietrze przepłynie
  bezpośrednio nad ich wierzchołkami do wydechu i silnik nie wytworzy momentu. Niezbędne są
  **sprężynki dociskowe** pod łopatkami (lub pierścienie rozprężne), zapewniające wstępny docisk
  mechaniczny aż do rozpędzenia wirnika.

### Dlaczego moc maksymalna wypada przy ~50 % obrotów biegu jałowego?

Charakterystyka mechaniczna silnika łopatkowego jest w przybliżeniu liniowo opadająca — od
momentu utyku $M_{stall}$ (przy $n = 0$) do obrotów biegu jałowego $n_0$ (przy $M = 0$, gdzie
cała energia strumienia powietrza zużywana jest na tarcie wewnętrzne i dławienie przepływu):

$$M(n) = M_{stall}\left(1 - \frac{n}{n_0}\right)$$

Moc mechaniczna na wale to iloczyn momentu i prędkości kątowej:

$$P(n) = M(n) \cdot \frac{2\pi n}{60} = \frac{2\pi M_{stall}}{60}\left(n - \frac{n^2}{n_0}\right)$$

Warunek ekstremum ($\frac{dP}{dn} = 0$) daje jednoznacznie:

$$1 - \frac{2n}{n_0} = 0 \implies n_{\text{opt}} = 0.5\,n_0, \qquad M_{\text{rob}} = 0.5\,M_{\text{stall}}$$

**Moment rozruchowy** $M_{start}$ (zdolność do ruszenia obciążenia z postoju) jest niższy od
momentu utyku $M_{stall}$ wskutek tarcia statycznego uszczelnień i łopatek (*stick-slip*) oraz
niekorzystnego położenia kątowego łopatek względem okna dolotowego:
$M_{start} = k_{start} M_{stall}$, gdzie $k_{start} \in [0.70,\ 0.82]$.

### Ciśnienie progowe ($p_{th}$) i efekt skali (STANDARD ⌀40 mm vs MICRO)

Każdy silnik posiada niezerowy moment oporów wewnętrznych $M_{tarcia}$ (tarcie uszczelnienia
wału, opory łożysk i tarcie łopatek o stator). **Ciśnienie progowe** $p_{th}$ to nadciśnienie
pochłaniane wyłącznie na pokonanie tarcia statycznego nieobciążonego silnika:

$$p_{th} = \frac{2\pi \cdot M_{tarcia,stat}}{\eta_{m0} \cdot V_g}$$

Skalując konstrukcję liniowo w dół o współczynnik $k < 1$ (np. z $D_{ext} = 40\,mm$ do MICRO
$D_{ext} = 20\,mm$, czyli $k = 0.5$), napotykamy trzy niekorzystne prawa skalowania:

1. **Moment maleje sześciennie ($k^3$):** pole czynne łopatki skaluje się jak $k^2$, a ramię siły
   jak $k$. Objętość skokowa $V_g$ i moment maleją 8-krotnie ($0.5^3 = 0.125$).
2. **Tarcie maleje tylko liniowo ($k^1$):** obwód uszczelnienia wału i długość krawędzi trących
   maleją zaledwie 2-krotnie. Udział tarcia w bilansie momentu rośnie 4-krotnie ($\propto 1/k^2$).
3. **Stały luz technologiczny druku 3D ($\Delta_{luz}$):** minimalny osiągalny luz osiowy rotora
   ($\Delta_{ax} \approx 0.06\text{–}0.12\,mm$) i wierzchołkowy ($\delta_{top} \approx 0.10\,mm$)
   wynikają z dokładności drukarki i nie skalują się w dół. Stosunek przekroju szczelin
   przeciekowych do pola czynnego rośnie jak $\frac{\Delta_{luz}}{k}$.

| Parametr fizyczny | MICRO (⌀15–25 mm) | STANDARD (⌀40 mm) | HEAVY (⌀60–80 mm) |
|---|---|---|---|
| Ciśnienie progowe $p_{th}$ | 1.50 ÷ 2.30 bar | 0.45 ÷ 0.70 bar | 0.30 ÷ 0.45 bar |
| Sprawność mechaniczno-indykatorowa $\eta_{m0}$ | 0.46 ÷ 0.55 | 0.68 ÷ 0.75 | 0.75 ÷ 0.80 |
| Współczynnik przecieków $k_{leak}$ | 1.35 ÷ 1.60 | 1.15 ÷ 1.22 | 1.10 ÷ 1.15 |
| Współczynnik rozruchu $k_{start}$ | 0.70 ÷ 0.75 | 0.76 ÷ 0.80 | 0.78 ÷ 0.82 |

> 🔧 **D1, D2:** granice klas w programie: MICRO $D_{ext} \le 25$ mm, STANDARD $25 < D_{ext} \le 55$ mm,
> HEAVY $D_{ext} > 55$ mm (jak w regule doboru CS, rozdz. 3). Wartości domyślne to punkty z przykładów
> rozdz. 4 ($D_{ext}$ = 22 / 40 / 70 mm):
>
> | Parametr | 22 mm | 40 mm | 70 mm |
> |---|---|---|---|
> | $\eta_{m0}$ | 0.52 | 0.72 | 0.78 |
> | $p_{th}$ | 1.85 bar | 0.55 bar | 0.40 bar |
> | $k_{start}$ | 0.72 | 0.78 | 0.80 |
> | $k_{leak}$ | 1.45 | 1.18 | 1.12 |
> | $\varepsilon_{fill}$ | 0.85 | 0.85 | 0.85 |
> | $v_{tip,\max}$ (na sucho) | 16.0 m/s | 17.5 m/s | 18.0 m/s |
>
> Między punktami — interpolacja liniowa po $D_{ext}$, poza nimi wartość skrajna (bez ekstrapolacji),
> wynik przycięty do zakresu klasy z tabeli powyżej. Każdy parametr można nadpisać.

---

## 2. Kompletny model matematyczny

### Słownik zmiennych i stałych fizycznych

| Symbol | Znaczenie | Jednostka SI | Zakres typowy / stała |
|---|---|---|---|
| $p_{atm}$ | Ciśnienie atmosferyczne bezwzględne | Pa | 101325 Pa (1.01325 bar) |
| $R_{air}, T$ | Stała gazowa powietrza i temperatura zasilania | J/(kg·K), K | 287.05 J/(kg·K), 293.15 K (20 °C) |
| $D_{ext}$ | Średnica zewnętrzna korpusu silnika | m | 0.015 ÷ 0.080 m |
| $t_{wall}$ | Grubość ścianki korpusu (tuleja + osłona) | m | $(0.10 \div 0.125)\,D_{ext}$ |
| $D_s, R_s$ | Średnica wewnętrzna i promień statora | m | $D_s = D_{ext} - 2t_{wall}$ |
| $D_r, R_r$ | Średnica zewnętrzna i promień rotora | m | $D_r = \kappa_r D_s$, $\kappa_r \in [0.80, 0.85]$ |
| $\delta_{top}$ | Luz wierzchołkowy w punkcie zbliżenia ($\varphi = 0$) | m | 0.00010 ÷ 0.00020 m (0.10 ÷ 0.20 mm) |
| $e$ | Mimośród osadzenia rotora względem statora | m | $e = \frac{D_s - D_r}{2} - \delta_{top}$ |
| $h_{\max}$ | Maksymalne wysunięcie łopatki poza rotor | m | $h_{\max} = (D_s - D_r) - \delta_{top}$ 🔧 (koniec ucięty w PDF, pełna postać we wzorze 9) |
| $L, \lambda_L$ | Długość czynna komory i smukłość $\lambda_L = L/D_s$ | m, – | $\lambda_L \in [0.60, 1.15]$ |
| $z, b_v$ | Liczba łopatek i grubość pojedynczej łopatki | –, m | $z \in \{4, 6, 8\}$, $b_v \in [0.0010, 0.0025]$ 🔧 (1.0 ÷ 2.5 mm) |
| $g_{row}, \alpha_v$ | Głębokość i kąt pochylenia rowka łopatki | m, ° | $g_{row} \ge 1.75\,h_{\max}$, $\alpha_v \in [0°, 35°]$ |
| $V_g$ | Objętość skokowa silnika na 1 pełny obrót | m³/obr | $1\,cm^3/obr = 10^{-6}\,m^3/obr$ 🔧 |
| $\varepsilon_{fill}$ | Współczynnik napełnienia (odcięcia dolotu) | – | 0.80 ÷ 0.90 (z rozprężaniem), 1.00 (pełne napełnienie); 🔧 domyślnie 0.85 |
| $p_{komp}$ | Nadciśnienie na wyjściu ze sprężarki/reduktora | Pa | $2 \cdot 10^5 \div 8 \cdot 10^5$ Pa (2 ÷ 8 bar) |
| $p_{rob}$ | Efektywne nadciśnienie na wlocie silnika | Pa | $p_{rob} = p_{komp} - \Delta p_{wąż}$ |
| $p_{th}, p_{req}$ | Ciśnienie progowe tarcia i minimalne wymagane | Pa | $p_{req} > p_{th}$ |
| $\Delta p_{wąż}$ | Spadek ciśnienia w przewodzie i szybkozłączkach | Pa | Wymagane $\Delta p_{wąż} \le 0.15\,p_{komp}$ |
| $M_{stall}, M_{start}, M_{rob}$ | Moment utyku, rozruchowy i roboczy silnika | Nm | $M_{rob} = 0.5\,M_{stall}$ przy $n_{opt}$ |
| $M_{out}, n_{out}$ | Moment i obroty na wyjściu przekładni | Nm, obr/min | Parametry obciążenia roboczego |
| $i, \eta_g$ | Przełożenie i sprawność przekładni | – | $i \ge 1$; 1-stopniowa PA-CF: $\eta_g \approx 0.88\text{–}0.90$ |
| $n_0, n_{opt}$ | Obroty biegu jałowego i obroty mocy maksymalnej | obr/min | $n_{opt} = 0.5\,n_0$ |
| $P_{\max}, P_{out}$ | Moc maksymalna silnika i moc na wyjściu | W | $P_{out} = P_{sil} \cdot \eta_g$ |
| $Q_{air}$ | Zapotrzebowanie na powietrze swobodne (FAD) | l/min | W warunkach normalnych ($p_{atm}$, 20 °C) |
| $A_{in}, C_d$ | Przekrój otworu dolotowego i wsp. wypływu | m², – | $C_d \approx 0.65$ (otwór z ostrymi krawędziami) |
| $d_{wąż}, L_{wąż}$ | Średnica wewnętrzna i długość węża zasilającego | m | $d_{wąż} \in \{4, 6, 8, 10, 12\}$ mm 🔧 (węże PU 6/4, 8/6, 10/8, 16/12) |

### Kierunek (A): Od obciążenia ($M_{out}, n_{out}$) do wymaganego ciśnienia ($p_{req}$) i $Q_{air}$

**Wymagana moc mechaniczna na wyjściu:**

$$P_{\text{out}} = \frac{2\pi \cdot M_{\text{out}} \cdot n_{\text{out}}}{60} \quad [\text{W}] \tag{1}$$

**Dobór przełożenia przekładni ($i$) do optymalnych obrotów silnika ($n_{opt}$):**

$$i = \frac{n_{\text{opt}}}{n_{\text{out}}} \tag{2}$$

*(Dla napędu bezpośredniego: $i = 1$, $\eta_g = 1.0$. Dla 1-stopniowej przekładni planetarnej
z PA12-CF: $\eta_g = 0.88$, dla 2-stopniowej: $\eta_g = 0.78$).*

**Warunek graniczny (zakres przełożenia):** pojedynczy stopień planetarny w druku 3D ma sens
konstrukcyjny dla $i \in [3.0, 6.0]$. Powyżej $i = 6.0$ koło słoneczne staje się zbyt małe
względem wału — wymagany jest drugi stopień lub przekładnia walcowa wielostopniowa.

> 🔧 **D14 — ścieżka A w programie:** wymaga gotowej geometrii (bo $n_0$ zależy od $V_g$ i $A_{in}$);
> $n_{sil} = i \cdot n_{out}$; $M_{out,start}$ domyślnie $= M_{out}$. Reguły przełożenia:
>
> | Przełożenie | Reakcja programu |
> |---|---|
> | $i < 1$ | napęd bezpośredni: $i = 1$, $\eta_g = 1.0$ |
> | $1 < i < 3$ | ostrzeżenie: pojedynczy stopień poniżej sensownego zakresu |
> | $3 \le i \le 6$ | 1 stopień, $\eta_g = 0.88$ |
> | $i > 6$ | 2 stopnie, $\eta_g = 0.78$ (dobór kół: rozdz. 7) |

**Wymagany moment roboczy i rozruchowy na wale silnika:**

$$M_{\text{sil,rob}} = \frac{M_{\text{out}}}{i \cdot \eta_g}, \qquad M_{\text{sil,start}} = \frac{M_{\text{out,start}}}{i \cdot (0.90\,\eta_g)} \quad [\text{Nm}] \tag{3}$$

**Wymagany moment utyku silnika ($M_{stall,req}$):** silnik musi jednocześnie spełnić warunek
pracy w punkcie ($M_{sil,rob}, n_{sil}$) oraz warunek rozruchu z postoju:

$$M_{\text{stall,req}} = \max\!\left(\frac{M_{\text{sil,rob}}}{1 - \frac{n_{\text{sil}}}{n_0}},\; \frac{M_{\text{sil,start}}}{k_{\text{start}}}\right) \quad [\text{Nm}] \tag{4}$$

**Warunek graniczny (przeciążenie obrotami):** jeśli $n_{sil} \ge 0.85\,n_0$, silnik pracuje na
krańcu charakterystyki z fatalną sprawnością i wysokim zużyciem powietrza — należy zmniejszyć
przełożenie $i$.

**Minimalne wymagane ciśnienie robocze na wejściu silnika ($p_{req}$):**

$$p_{\text{req}} = p_{\text{th}} + \frac{2\pi \cdot M_{\text{stall,req}}}{V_g \cdot \eta_{m0}} \quad [\text{Pa}] \tag{5}$$

**Warunek graniczny (niedobór ciśnienia):** jeśli $p_{\text{req}} > p_{\text{komp}} - \Delta p_{\text{wąż}}$,
układ nie ruszy lub nie utrzyma obrotów. Należy zwiększyć $V_g$ (dłuższa komora $L$ lub większa
średnica $D_{ext}$) albo zwiększyć przełożenie $i$. Jeśli $p_{\text{req}} > 8.0$ bar, konstrukcja
wchodzi w obszar niebezpieczny dla nieuzbrojonych korpusów z druku 3D.

**Zapotrzebowanie na powietrze swobodne ($Q_{air}$ w l/min):**

$$Q_{\text{air}} = V_g \cdot n_{\text{sil}} \cdot \varepsilon_{\text{fill}} \cdot \left(\frac{p_{\text{req}} + p_{\text{atm}}}{p_{\text{atm}}}\right) \cdot k_{\text{leak}} \cdot 1000 \quad [\text{l/min}] \tag{6}$$

**Warunek graniczny (wydajność sprężarki):** jeśli $Q_{\text{air}} > Q_{\text{komp,FAD}}$, kompresor
nie utrzyma zadanego ciśnienia w pracy ciągłej. Czas pracy przerywanej ze zbiornika o pojemności
$V_{zb}$ [l] przed spadkiem ciśnienia z $p_{zb}$ do $p_{req}$ wynosi w przybliżeniu

$$t_{pracy} \approx \frac{V_{zb}\,(p_{zb} - p_{req})}{p_{atm} \cdot (Q_{air} - Q_{komp,FAD})} \quad [\text{min}]$$

### Kierunek (B): Od średnicy zewnętrznej $D_{ext}$ do geometrii wewnętrznej i osiągów

**Minimalna grubość ścianki korpusu ($t_{wall}$):**

$$t_{\text{wall}} = \max\!\left(\frac{p_{\max} \cdot D_{\text{ext}}}{2\cdot\frac{R_m}{S_F} + p_{\max}},\; t_{\min,\text{tech}},\; k_w \cdot D_{\text{ext}}\right) \quad [\text{m}] \tag{7}$$

gdzie $S_F \ge 3.5$ (zapas na anizotropię FDM i pełzanie/kruchość żywic),
$t_{\min,tech} = 0.0022\,m$ dla FDM i $0.0016\,m$ dla mSLA, zaś współczynnik konstrukcyjny
$k_w \in [0.10, 0.125]$ zapewnia miejsce na tuleję mSLA + płaszcz FDM oraz kanały powietrzne.

**Warunek graniczny (rozerwanie ścianki):** w miejscach wycięć pod kanały przelotowe lub rowki
O-ringów efektywna pozostała ścianka nigdy nie może spaść poniżej wartości ze wzoru Barlowa ani
poniżej 1.2 mm (mSLA) / 1.8 mm (FDM).

> 🔧 **D4:** we wzorze Barlowa $p_{\max} = p_{komp}$ (tak liczy przykład MICRO: 0.6 MPa).
> **D5:** głębokość wycięć w ściance jest parametrem wejściowym (domyślnie 0); sprawdzane jest
> $t_{wall} - \text{głębokość} \ge \max(\text{Barlow},\ 1.2 / 1.8\,mm)$.
> Domyślne $k_w$ z przykładów: 0.114 (MICRO, $t_{wall}$ = 2.5 mm), 0.125 (STANDARD), 0.10 (HEAVY).
>
> 🔧 **D30 — $R_m$ materiałów korpusu** (PDF podaje tylko żywicę High-Temp = 55 MPa):
>
> | Materiał | $R_m$ w programie | Źródło |
> |---|---|---|
> | Żywica High-Temp / Engineering Rigid | 55 MPa | PDF (przykład MICRO) |
> | Żywica Tough 2.0 | 40 MPa ❓ | 📚 Formlabs Tough 2000 V2 (40.4 MPa) |
> | PA12-CF | 64 MPa ❓ | 📚 Bambu PAHT-CF, oś Z (X–Y: 88 MPa) |

**Średnica statora ($D_s$), rotora ($D_r$), mimośród ($e$) i wysunięcie łopatki ($h_{\max}$):**

$$D_s = D_{\text{ext}} - 2\,t_{\text{wall}}, \qquad D_r = \kappa_r \cdot D_s \quad (\kappa_r \in [0.80;\ 0.85]) \tag{8}$$

$$e = \frac{D_s - D_r}{2} - \delta_{\text{top}}, \qquad h_{\max} = (D_s - D_r) - \delta_{\text{top}} \quad [\text{m}] \tag{9}$$

> 🔧 **D7:** każdy wymiar ($t_{wall}$, $D_r$, $L$, $g_{row}$, $d_{in}$) można podać proporcją albo
> wprost w mm — przykłady używają okrągłych wymiarów ($D_r$ = 14.0 mm ⇔ $\kappa_r$ = 0.8235).

**Weryfikacja kolizji rowków łopatek z wałem ($g_{row}, \alpha_v$):** aby łopatka nie zakleszczyła
się przy maksymalnym wysunięciu, minimum 42 % jej całkowitej wysokości musi pozostać podparte
w rowku, co wymusza $g_{row} \ge 1.75\,h_{\max}$.

> 🔧 **D8:** $g_{row} = 1.75\,h_{\max}$ zaokrąglone **w górę do 0.1 mm** (jak w przykładach:
> 5.075 → 5.1; 8.1375 → 8.2; 14.35 → 14.4 mm).

Minimalny promień dna rowka pochylonego o kąt $\alpha_v$ względem promienia wynosi:

$$r_{\text{dno}} = \sqrt{R_r^2 + g_{\text{row}}^2 - 2\,R_r\,g_{\text{row}}\cos\alpha_v} - \frac{b_v}{2} \quad [\text{m}] \tag{10}$$

**Warunek graniczny (przecięcie piasty rotora):** musi być spełnione
$r_{dno} \ge \frac{d_{shaft}}{2} + t_{wpust} + t_{hub,\min}$ (gdzie $t_{hub,\min} = 1.2\,mm$ dla
MICRO i $1.6\text{–}2.0\,mm$ dla ⌀40–70 mm). Jeśli warunek zawodzi przy $\alpha_v = 0°$, pochyl
rowki w kierunku obrotu ($\alpha_v = 15° \div 32°$) lub zwiększ $\kappa_r$.

> 🔧 **D6 — progi piasty w programie:** MICRO: błąd krytyczny poniżej 1.2 mm. ⌀40–70 (STANDARD i
> HEAVY): błąd krytyczny poniżej 1.6 mm, ostrzeżenie poniżej 2.0 mm. $t_{wpust}$ = 0 dla D-shaft
> (ścięcie zmniejsza promień), dla wpustu = $t_2$ wg DIN 6885.

**Długość czynna komory ($L$) i dokładna objętość skokowa ($V_g$):** każda z $z$ komór przechodzi
raz na obrót od objętości minimalnej przy $\varphi = 0$ do maksymalnej przy $\varphi = \pi$.
Całkowita objętość skokowa na jeden obrót dla skończonej liczby łopatek $z$ wynosi:

$$L = \lambda_L \cdot D_s, \qquad V_g = 2\,e\,L\,z\left[D_s \sin\!\left(\frac{\pi}{z}\right) - b_v \cos\!\left(\frac{\pi}{z}\right)\right] \quad [\text{m}^3/\text{obr}] \tag{11}$$

*(Dla dużych $z$ równanie przechodzi w klasyczną postać graniczną $V_g = 2eL(\pi D_s - z b_v)$).*

**Moment utyku ($M_{stall}$), rozruchowy ($M_{start}$) i roboczy ($M_{rob}$):**

$$M_{\text{stall}} = \frac{(p_{\text{rob}} - p_{\text{th}}) \cdot V_g \cdot \eta_{m0}}{2\pi} \quad [\text{Nm}] \tag{12}$$

$$M_{\text{start}} = k_{\text{start}} \cdot M_{\text{stall}}, \qquad M_{\text{rob}} = 0.5 \cdot M_{\text{stall}} \quad [\text{Nm}] \tag{13}$$

**Warunek graniczny (brak rozruchu):** jeśli $p_{rob} \le p_{th}$, tarcie całkowicie blokuje
wirnik ($M_{stall} \le 0$). W programie należy natychmiast zwrócić błąd krytyczny „Ciśnienie
robocze poniżej progu tarcia”.

> 🔧 W programie $p_{th}$ jest **wejściem** (wartość empiryczna z tabeli klas); wzór z rozdz. 1
> służy tylko do raportu $M_{tarcia,stat} = p_{th} \eta_{m0} V_g / (2\pi)$.

**Prędkość biegu jałowego ($n_0$) z ograniczeniem prędkości obwodowej i przepływu krytycznego:**
prędkość maksymalną wyznacza niższa z dwóch granic — dopuszczalna prędkość ślizgowa wierzchołków
łopatek $v_{tip,\max}$ (16–18 m/s na sucho, 22–25 m/s z mgłą olejową) albo zdławienie (przepływ
krytyczny) w przekroju dolotowym $A_{in}$. Ponieważ dla każdego nadciśnienia $p_{rob} \ge 0.91\,bar$
zachodzi $\frac{p_{atm}}{p_{rob} + p_{atm}} \le 0.528$, przepływ w oknie dolotowym jest
**krytyczny** (wg Saint-Venanta–Wantzela):

$$n_{0,\text{tip}} = \frac{60 \cdot v_{\text{tip},\max}}{\pi \cdot D_s}, \qquad Q_{\text{rob},\max} = 0.6847 \cdot C_d \cdot A_{\text{in}} \cdot \sqrt{R_{\text{air}}\, T} \tag{14}$$

$$n_{0,\text{flow}} = \frac{60 \cdot Q_{\text{rob},\max}}{V_g \cdot \varepsilon_{\text{fill}} \cdot k_{\text{leak}}}, \qquad n_0 = \min\!\left(n_{0,\text{tip}},\; n_{0,\text{flow}}\right), \qquad n_{\text{opt}} = 0.5\,n_0 \tag{15}$$

*(Dla pracy podkrytycznej $p_{rob} < 0.91$ bar czynnik 0.6847 zastępuje się funkcją wypływu
$\Psi(\beta) = \sqrt{\frac{2\gamma}{\gamma - 1}\left(\beta^{2/\gamma} - \beta^{(\gamma+1)/\gamma}\right)}$,
gdzie $\beta = \frac{p_{atm}}{p_{rob} + p_{atm}}$ i $\gamma = 1.4$).*

> 🔧 Program przełącza $\Phi = \Psi(\beta)$ dla $\beta > 0.528$, w przeciwnym razie 0.6847
> (przejście jest ciągłe: $\Psi(0.528) = 0.6847$) i raportuje, które ograniczenie $n_0$ jest aktywne.
> $v_{tip,\max}$ z mgłą olejową domyślnie 22 m/s (**D3**, dolna granica zakresu).
>
> 🔧 **D10 — średnica dolotu $d_{in}$ nie ma wzoru w PDF.** We wszystkich trzech przykładach
> $d_{in} \approx 0.117\,D_s$ (2.0 / 3.5 / 6.5 mm), więc domyślnie $d_{in} = 0.117\,D_s$
> zaokrąglone do 0.5 mm; zawsze można nadpisać.

**Moc maksymalna na wale silnika ($P_{\max}$):**

$$P_{\max} = \frac{2\pi \cdot M_{\text{rob}} \cdot n_{\text{opt}}}{60} = \frac{\pi \cdot M_{\text{stall}} \cdot n_0}{120} \quad [\text{W}] \tag{16}$$

**Kontrola wytrzymałości zębów z druku 3D (wzór Lewisa ze spiętrzeniem karbu):** dla przekładni
planetarnej o $N_p$ satelitach, współczynniku nierównomierności obciążenia $K_\gamma$ (1.15 dla
$N_p = 3$, 1.25 dla $N_p = 4$), średnicy podziałowej koła słonecznego $d_s = m z_s$, szerokości
wieńca $b_w$, klasycznym współczynniku kształtu Lewisa $Y$ (stojącym w mianowniku; nie mylić
z $Y_F$ wg ISO 6336 stojącym w liczniku) oraz współczynniku karbu $K_f = 1.45$:

$$F_{t,\text{stall}} = \frac{2 \cdot M_{\text{stall}}}{d_s \cdot N_p} \cdot K_\gamma, \qquad \sigma_{F,\text{stall}} = \frac{F_{t,\text{stall}} \cdot K_f}{b_w \cdot m \cdot Y} \le \sigma_{F,\text{dop}} \tag{17}$$

*(Orientacyjne wartości $Y$ dla kąta przyporu 20°: $z = 12 \to 0.245$, $z = 15 \to 0.289$,
$z = 16 \to 0.295$, $z = 18 \to 0.308$, $z = 20 \to 0.320$. Dopuszczalne naprężenie przy utyku dla
**PA12-CF**: $\sigma_{F,dop} = 28\,MPa$, dla żywicy **Tough 2.0**: 18 MPa).*

**Warunek graniczny (ścięcie zębów i grubość wieńca koronowego):** jeśli
$\sigma_{F,\text{stall}} > \sigma_{F,\text{dop}}$, zęby ulegną ścięciu przy nagłym zablokowaniu
napędu — należy zwiększyć moduł $m$, szerokość $b_w$ lub liczbę satelitów $N_p$. Jednocześnie
grubość ścianki za dnem wrębów koła koronowego musi spełniać
$t_{rim} = \frac{D_{ext} - m(z_r + 2.5)}{2} \ge 2.2\,m$.

> 🔧 **Uzupełnienia przekładni w programie:**
>
> | Warunek | Wzór | Źródło |
> |---|---|---|
> | Współosiowość | $z_r = z_s + 2 z_p$ | 📚 kinematyka (spełniona w przykładach) |
> | Przełożenie (wieniec nieruchomy, wyjście z jarzma) | $i = 1 + z_r / z_s$ | 📚 (1 + 45/15 = 4; 1 + 48/16 = 4) |
> | Montażowy | $(z_s + z_r)/N_p \in \mathbb{N}$ | PDF (przykłady) |
> | Sąsiedztwo | $(z_p + 2) < (z_s + z_p)\sin(\pi/N_p)$ | PDF (przykład HEAVY) |
> | Piasta koła słonecznego | $d_{fs} = m(z_s - 2.5)$; ścianka $= d_{fs}/2 - (d_{shaft}/2 + t_{wpust})$ | PDF (przykłady) |
> | Wyjście | $n_{out} = n_{opt}/i$, $M_{out} = M \cdot i \cdot \eta_g$, $P_{out} = P_{\max}\eta_g$, $\sigma_{F,rob} = 0.5\,\sigma_{F,stall}$ | PDF (przykłady) |
>
> - **D15 — próg ścianki piasty słonecznego** (PDF nie podaje): błąd krytyczny < 1.2 mm,
>   ostrzeżenie < 1.8 mm (minimum FDM). Przykład STANDARD (1.38 mm, w PDF „OK”) dostaje więc ostrzeżenie.
> - **D16 — $Y$ Lewisa:** interpolacja liniowa dla $12 < z < 20$; poza tabelą błąd krytyczny (bez
>   ekstrapolacji). $Y$ liczony dla koła słonecznego (najmniej zębów, najsłabsze).
> - $K_\gamma$ tylko dla $N_p \in \{3, 4\}$.
> - $t_{rim}$ liczony względem **osi wału** (wał leży w mimośrodzie $e$, przekładnia jest z nim współosiowa).

### Kierunek (C): Spadek ciśnienia w wężu i korekta dla ciśnień ≠ 6 bar

**Strumień rzeczywisty ($Q_{rzecz}$) i prędkość przepływu w wężu ($v_{wąż}$):**

$$\Pi_{\text{komp}} = \frac{p_{\text{komp}} + p_{\text{atm}}}{p_{\text{atm}}}, \qquad Q_{\text{rzecz}} = \frac{Q_{\text{air}}}{60\,000 \cdot \Pi_{\text{komp}}} \quad [\text{m}^3/\text{s}], \qquad v_{\text{wąż}} = \frac{4\,Q_{\text{rzecz}}}{\pi\,d_{\text{wąż}}^2} \quad [\text{m/s}] \tag{18}$$

**Gęstość, lepkość kinematyczna, liczba Reynoldsa ($Re$) i współczynnik tarcia Blasiusa ($\lambda_f$):**

$$\rho_{\text{air}} = 1.204 \cdot \Pi_{\text{komp}} \quad [\text{kg/m}^3], \qquad \nu = \frac{1.51 \cdot 10^{-5}}{\Pi_{\text{komp}}} \quad [\text{m}^2/\text{s}] \tag{19}$$

$$\text{Re} = \frac{v_{\text{wąż}} \cdot d_{\text{wąż}}}{\nu}, \qquad \lambda_f = \frac{0.3164}{\text{Re}^{0.25}} \quad (\text{dla } 3000 < \text{Re} < 10^5) \tag{20}$$

**Spadek ciśnienia w przewodzie i szybkozłączkach ($\Delta p_{wąż}$):**

$$\Delta p_{\text{wąż}} = \left(\lambda_f \cdot \frac{L_{\text{wąż}}}{d_{\text{wąż}}} + \sum \zeta_i\right) \cdot \frac{\rho_{\text{air}} \cdot v_{\text{wąż}}^2}{2} \quad [\text{Pa}], \qquad p_{\text{rob}} = p_{\text{komp}} - \Delta p_{\text{wąż}} \tag{21}$$

*(Współczynniki oporów miejscowych: szybkozłączka przemysłowa $\zeta \approx 2.0$, kolanko 90°
$\zeta \approx 1.1$, reduktor/trójnik $\zeta \approx 1.5$. W programie wykonaj 2–3 iteracje pętli
$p_{rob} \to Q_{air} \to \Delta p_{wąż} \to p_{rob}$ do zbieżności).*

**Warunek graniczny (dławienie linii zasilającej):** jeśli $v_{wąż} > 20\,m/s$ lub
$\Delta p_{wąż} > 0.15\,p_{komp}$, przewód jest za wąski i powoduje głęboki spadek momentu pod
obciążeniem — zwiększ $d_{wąż}$ o jeden rozmiar w górę.

> 🔧 **D11 — pętla w programie:** start $p_{rob} = p_{komp}$; kolejno $n_0, n_{opt}$ → $Q_{air}$
> (wzór 6 z $p_{rob}$) → $\Delta p_{wąż}$ (z $\rho$, $\nu$ dla $\Pi_{komp}$, jak w PDF) → $p_{rob}$;
> kryterium $|\Delta p_{rob}| < 1$ Pa, najwyżej 25 iteracji (brak zbieżności → ostrzeżenie).
> Przykłady zbiegają w 6–8 iteracjach; po 2–3 błąd jest < 0.01 bar.
>
> 🔧 **D12 — zakres Blasiusa:** $Re > 10^5$ — nadal Blasius (tak liczy przykład HEAVY,
> $Re \approx 109\,000$) + informacja; $Re < 3000$ — $\lambda = 64/Re$ (laminarny, spoza PDF) + ostrzeżenie.
> „O jeden rozmiar w górę” = następny element szeregu $\{4, 6, 8, 10, 12\}$ mm.

**Korekta momentu, obrotów i mocy dla ciśnień różnych od $p_{nom} = 6\,bar$ (2–4 bar oraz
6–8 bar):** moment użyteczny jest proporcjonalny do nadwyżki ciśnienia ponad próg tarcia
$(p - p_{th})$, a nie do samego ciśnienia $p$:

$$k_M(p) = \frac{p - p_{\text{th}}}{p_{\text{nom}} - p_{\text{th}}}, \qquad M(p) = M(p_{\text{nom}}) \cdot k_M(p) \tag{22}$$

$$k_n(p) = \left(\frac{p - 0.5\,p_{\text{th}}}{p_{\text{nom}} - 0.5\,p_{\text{th}}}\right)^{0.55}, \qquad n_0(p) = n_0(p_{\text{nom}}) \cdot k_n(p) \tag{23}$$

$$k_P(p) = k_M(p) \cdot k_n(p), \qquad P_{\max}(p) = P_{\max}(p_{\text{nom}}) \cdot k_P(p) \tag{24}$$

*(W silniku MICRO o $p_{th} = 1.85\,bar$ obniżenie ciśnienia z 5.8 bar na 3.0 bar redukuje moment
aż o 71 %, mimo że ciśnienie spadło niespełna o połowę).*

> 🔧 **D13 — sprzeczność:** tekst podaje $p_{nom} = 6$ bar, ale przykład MICRO liczy $k_M$ względem
> 5.77 bar ($p_{rob}$ punktu projektowego). Program przyjmuje **$p_{nom} = p_{rob}$ punktu
> projektowego**, zmienną jest $p_{rob}$ (wykres 2–8 bar). Dla $p \le p_{th}$: $k_M = 0$ („brak
> rozruchu”); dla $p \le 0.5\,p_{th}$: $k_n = 0$.

---

## 3. Reguły i tabele doboru: wał, łożyska, uszczelnienia

### Wał stalowy ($d_{shaft}$)

Wał podlega złożonemu obciążeniu: skręcaniu momentem $M_{skr}$ ($M_{stall}$ lub $M_{out,stall}$)
oraz zginaniu od parcia powietrza na rotor ($F_r \approx p_{rob} D_r L$, moment na sadzeniu przy
łożysku $M_{gn} \approx \frac{F_r}{2} \cdot a_{ram}$, gdzie $a_{ram}$ to odległość od środka
łożyska do czoła rotora). Zgodnie z hipotezą Hubera-Misesa-Hencky'ego (spójna postać zginaniowa):

$$M_{\text{red}} = \sqrt{M_{\text{gn}}^2 + 0.75\,M_{\text{skr}}^2} \quad [\text{Nm}] \tag{25}$$

$$d_{\min} = \sqrt[3]{\frac{32 \cdot M_{\text{red}}}{\pi \cdot \sigma_{\text{dop}}}}, \qquad \sigma_{\text{dop}} = \frac{R_e}{S_F \cdot \beta_k} \quad [\text{m}] \tag{26}$$

gdzie $S_F = 3.0$, współczynnik spiętrzenia naprężeń od ścięcia **D-shaft** lub rowka wpustowego
wynosi $\beta_k = 1.45$, a granica plastyczności wynosi:

- stal nierdzewna A2 (304) zwykła: $R_e \approx 240\,MPa \implies \sigma_{\text{dop}} = 55.2\,MPa$,
- wałek liniowy C45 / hartowany chromowany (tani, powszechny w sklepach CNC/3D):
  $R_e \ge 380\,MPa \implies \sigma_{\text{dop}} = 87.4\,MPa$.

**Kontrola docisku tworzywa w połączeniu D-shaft** (ścięcie o głębokości $t_D = 0.15\,d_{shaft}$
na długości $l_D$, sprężysty trójkątny rozkład nacisku na krawędzi):

$$p_{\text{doc},\max} = \frac{3 \cdot M_{\text{skr}}}{l_D \cdot t_D \cdot (d_{\text{shaft}} - t_D)} \le p_{\text{dop,3D}} \quad (p_{\text{dop,3D}} = 18\,\text{MPa dla PA12-CF / żywicy Tough}) \tag{27}$$

Jeśli $p_{\text{doc},\max} > 18\,MPa$, zastosuj podwójne ścięcie (obustronny D-shaft — zmniejsza
nacisk o 50 %), kołek sprężysty albo wpust pryzmatyczny DIN 6885 (dla $d_{shaft} \ge 10\,mm$).

- **Szereg znormalizowanych średnic wałków (ISO h6/h8) do zaokrąglenia w górę:**
  $d_{shaft} \in \{3, 4, 5, 6, 8, 10, 12, 15\}\,mm$
- **Reguła wstępna:** $d_{shaft} \approx (0.14 \div 0.19)\,D_{ext}$.

> 🔧 **Dobór wałów w programie:**
>
> - **D17:** domyślne ramię $a_{ram}$ = 3.0 / 4.5 / 5.5 mm (z przykładów), interpolowane jak D1.
>   Materiał domyślny: MICRO — A2, STANDARD i HEAVY — C45 (jak w przykładach).
> - **D18 — wał silnika:** najmniejszy element szeregu $\ge \max(d_{\min},\ 0.14\,D_{ext})$. Samo
>   zaokrąglenie $d_{\min}$ dałoby 4 / 5 / 8 mm, a przykłady przyjmują 4 / 6 / 10 mm — dopiero reguła
>   z $0.14\,D_{ext}$ zgadza się ze wszystkimi trzema. $d > 15$ mm → błąd krytyczny.
> - **D19 — wał wyjściowy:** najmniejszy element szeregu $\ge \max(d_{\min,out},\ d_{shaft} + 2\,mm)$
>   (daje Ø8 dla STANDARD i Ø12 dla HEAVY, jak w przykładach).
> - **D20 — połączenie wał–piasta:** $d_{shaft} \ge 10$ mm → od razu wpust DIN 6885 (jak HEAVY;
>   D-shaft dałby tam 22.7 MPa). $d_{shaft} < 10$ mm: D-shaft → przy $p_{doc} > 18$ MPa podwójny
>   D-shaft → dalej kołek sprężysty + ostrzeżenie. Pod kołem słonecznym zawsze podwójny D-shaft.
> - **D21:** $l_D$ domyślnie $= L - 2\,mm$ (STANDARD: 22 → 20 mm, jak w PDF).
> - Wpusty pryzmatyczne DIN 6885-1 📚 (wycinek): ⌀6–8 → 2 × 2, $t_2$ = 1.0; ⌀8–10 → 3 × 3, $t_2$ = 1.4;
>   ⌀10–12 → 4 × 4, $t_2$ = 1.8; ⌀12–17 → 5 × 5, $t_2$ = 2.3; ⌀17–22 → 6 × 6, $t_2$ = 2.8 mm.

### Znormalizowane łożyska kulkowe i igiełkowe

*(Uwaga: dla łożysk miniaturowych MR63, 683, 684, 685 podana szerokość $B$ dotyczy standardowej
wersji krytej -ZZ; wersje otwarte są o 0.5–2.0 mm węższe).*

🔧 W PDF kolumna wymiarów jest ucięta (widać tylko d × D). Szerokości $B$ uzupełniono z katalogu
programu: † — z przykładów rozdz. 4 tego dokumentu, 📚 — z typowych katalogów producentów (do
potwierdzenia u dostawcy).

| Oznaczenie | Typ | Wymiary d×D×B [mm] | Nośność dyn. C [kN] | Nośność stat. C0 [kN] | nmax (smar) [obr/min] | Zalecany zakres Dext / funkcja |
|---|---|---|---|---|---|---|
| **MR63-ZZ** | Kulkowe | 3 × 6 × 2.5 📚 | 0.21 | 0.07 | 45000 | Ultra-MICRO (15 ÷ 18 mm) |
| **683-ZZ** | Kulkowe | 3 × 7 × 3 📚 | 0.31 | 0.11 | 40000 | MICRO lekkie (18 ÷ 20 mm) |
| **623-ZZ** | Kulkowe | 3 × 10 × 4 📚 | 0.63 | 0.22 | 36000 | MICRO podwyższona nośność (20 ÷ 24 mm) |
| **684-ZZ** | Kulkowe | 4 × 9 × 4 † | 0.64 | 0.23 | 34000 | MICRO (20 ÷ 26 mm) |
| **624-ZZ** | Kulkowe | 4 × 13 × 5 📚 | 1.30 | 0.49 | 32000 | Mini (25 ÷ 32 mm) |
| **685-ZZ** | Kulkowe | 5 × 11 × 5 📚 | 0.72 | 0.28 | 30000 | Kompaktowe (28 ÷ 34 mm) |
| **625-ZZ** | Kulkowe | 5 × 16 × 5 📚 | 1.73 | 0.67 | 28000 | Kompaktowe (32 ÷ 38 mm) |
| **626-ZZ** | Kulkowe | 6 × 19 × 6 † | 2.34 | 0.95 | 24000 | **STANDARD ⌀40 mm** (wał silnika) |
| **608-2RS** | Kulkowe | 8 × 22 × 7 † | 3.32 | 1.37 | 22000 | **STANDARD ⌀40–55 mm** (wyjście przekładni) |
| **6800-ZZ** | Kulkowe | 10 × 19 × 5 📚 | 1.72 | 0.84 | 22000 | Cienkościenne do dużego wału w małym korpusie |
| **6900-ZZ** | Kulkowe | 10 × 22 × 6 📚 | 2.70 | 1.27 | 20000 | Średnie (45 ÷ 60 mm) |
| **6000-ZZ** | Kulkowe | 10 × 26 × 8 † | 4.58 | 1.97 | 19000 | **HEAVY (60 ÷ 75 mm)** (wał silnika) |
| **6001-ZZ** | Kulkowe | 12 × 28 × 8 📚 | 5.10 | 2.39 | 17000 | HEAVY (65 ÷ 80 mm) |
| **6201-2RS** | Kulkowe | 12 × 32 × 10 † | 6.89 | 3.10 | 16000 | **HEAVY** (wyjście przekładni wysokomomentowej) |
| **HK0408** | Igiełkowe | 4 × 8 × 8 📚 | 1.76 | 1.37 | 26000 | Satelity przekładni / ultra-cienka zabudowa |
| **HK0609** | Igiełkowe | 6 × 10 × 9 📚 | 2.81 | 2.60 | 22000 | Satelity przekładni / wał bez obciążenia osiowego |
| **HK0810** | Igiełkowe | 8 × 12 × 10 📚 | 3.69 | 4.00 | 19000 | Kompaktowe podparcie promieniowe HEAVY |
| **HK1010** | Igiełkowe | 10 × 14 × 10 📚 | 4.29 | 5.30 | 17000 | Wysokie siły promieniowe (wymaga wałka ≥ 58 HRC) |


**Ścisłe reguły doboru łożyska (4 warunki do zaimplementowania w programie):**

1. **Średnica wału:** $d = d_{shaft}$.
2. **Gabaryt pokrywy:** $D \le 0.58\,D_{ext}$ (zapewnia ściankę gniazda oraz miejsce na
   uszczelnienie i śruby/gwint pokrywy).
3. **Prędkość i trwałość zmęczeniowa:** $n_{\max} \ge 1.3\,n_0$ oraz dla obciążenia
   promieniowego $P_{łoż} \approx F_r/2$:

   $$L_{10h} = \frac{10^6}{60 \cdot n_{\text{opt}}}\left(\frac{C}{P_{\text{łoż}}}\right)^p \ge 2000\,\text{h} \qquad (p = 3 \text{ dla kulkowych},\; p = 10/3 \text{ dla igiełkowych}) \tag{28}$$

4. **Typ osłony (-ZZ vs -2RS) i rola łożysk igiełkowych:** na wale silnika stosuj wyłącznie
   bezstykowe -ZZ (o ~50 % mniejsze tarcie i wyższe obroty graniczne), ponieważ szczelność
   zapewnia osobne uszczelnienie ciśnieniowe przed łożyskiem. Uszczelnione -2RS stosuj na
   wolnoobrotowym wale wyjściowym przekładni. Łożyska igiełkowe (HK) nie przenoszą sił osiowych
   i wymagają hartowanej bieżni wałka (≥ 58 HRC) — najlepiej sprawdzają się w satelitach
   przekładni planetarnej.

> 🔧 **Wybór łożyska w programie:**
>
> - **D22:** spośród spełniających 4 warunki — najmniejsze $D$, przy remisie najmniejsze $B$
>   (zgodne z 684-ZZ w MICRO i 6000-ZZ w HEAVY); 2 szt. na wał. Brak pasującego → błąd krytyczny.
> - **D23 — wał wyjściowy:** PDF nie definiuje jego obciążenia, więc dobór po $d$ i regule -2RS
>   (+ $D \le 0.58\,D_{ext}$); brak -2RS dla danego $d$ → -ZZ + ostrzeżenie. Jeśli podano siłę
>   promieniową na wyjściu — także $L_{10h}$ przy $n_{out}$.
> - **D24 — satelity:** łożysko HK tylko wtedy, gdy ścianka satelity pod zębami ma ≥ 1.2 mm;
>   inaczej satelita obraca się bezpośrednio na sworzniu (STANDARD: sworzeń ⌀4 + HK0408).

### O-ringi (ISO 3601) i uszczelnienia wału

**Dobór wymiarów O-ringów dla pokryw statycznych (czop wchodzący w otwór statora $D_s$)**

Pokrywa posiada czop centrujący wchodzący **do wnętrza** otworu $D_s$. Rowek toczony/drukowany na
czopie ma średnicę dna **mniejszą** od $D_s$:

$$d_{\text{row}} = D_s - 2\,h_{\text{row}}, \qquad ID_{\text{oring}} \approx (0.94 \div 0.98)\,d_{\text{row}} \tag{29}$$

Zapewnia to lekki naciąg montażowy (2–6 %) oraz pełną szczelność bez kolizji ze śrubami
spinającymi korpus. Dobór grubości sznura $CS$:

- $D_{ext} \le 25\,mm$ (MICRO): $CS = 1.0\,mm$ (lub 1.5 mm).
- $25\,mm < D_{ext} \le 55\,mm$ (STANDARD ⌀40 mm): $CS = 1.5\,mm$ (lub 2.0 mm).
- $D_{ext} > 55\,mm$ (HEAVY): $CS = 2.0\,mm$ lub 2.5 mm.

> 🔧 **D25:** domyślne CS w programie 1.0 / 1.5 / **2.5** mm (2.5 mm jak w przykładzie HEAVY).
>
> 🔧 **D26 — katalog O-ringów** (PDF go nie podaje) 📚: ID całkowite w mm — CS 1.0: 2–30, CS 1.5: 3–50,
> CS 2.0: 4–80, CS 2.5: 8–100. Wybór: ID najbliższe $d_{row}/1.04$ (naciąg docelowy 4 %) w przedziale
> $[0.94, 0.98]\,d_{row}$; naciąg poza 2–6 % → ostrzeżenie. Kontrola z przykładami:
> 15.44 → 15.0 × 1.0; 27.66 → 27.0 × 1.5; 52.10 → 50.0 × 2.5 mm. 2 szt., NBR 70.

**Dobór uszczelnienia dynamicznego wału w funkcji $d_{shaft}$ i prędkości obwodowej**

Prędkość obwodowa powierzchni wału wynosi $v_{shaft} = \frac{\pi \cdot d_{shaft} \cdot n_{opt}}{60}$:

- **$v_{shaft} \le 1.5\,m/s$ (MICRO oraz wolne silniki):**
  - Dla $d_{shaft} \in \{3, 4\}\,mm$: standardowy O-ring metryczny $CS = 1.0\,mm$ z FKM (lub
    z powłoką/smarem PTFE), o średnicy wewnętrznej równej lub o 1–3 % większej od $d_{shaft}$
    (zabezpieczenie przed efektem Gow-Joule'a — kurczeniem się rozciągniętej gumy pod wpływem
    ciepła tarcia).
  - Dla $d_{shaft} \ge 5\,mm$: **X-ring (Quad-Ring)** z szeregu AS568 ($CS = 1.78\,mm$,
    najmniejszy znormalizowany przekrój katalogowy, np. 5.28 × 1.78, 6.07 × 1.78,
    7.65 × 1.78 mm) — niższy docisk i zatrzymywanie filmu smarnego między wargami.
- **$v_{shaft} > 1.5\,m/s$ (STANDARD ⌀40 mm i HEAVY):**
  - **Miniaturowy pierścień uszczelniający (simmeryng typ SC/TC):** znormalizowane rozmiary
    m.in. 6 × 12 × 4 mm, 8 × 14 × 4 mm, 10 × 18 × 5 mm, 12 × 22 × 5 mm (dopuszczalne
    $v_{shaft}$ do 8–12 m/s).

> 🔧 **D27 — sprzeczność w przykładach:** STANDARD przy $n_{opt}$ ma 1.43 m/s (≤ 1.5, czyli wg reguły
> X-ring), a przykład wybiera simmering z uzasadnieniem „na biegu jałowym 2.87 m/s”; MICRO przy $n_0$
> ma 2.18 m/s, a dostaje O-ring. Reguła programu, zgodna ze wszystkimi trzema przykładami:
>
> 1. $v_{shaft}$ liczone przy **$n_0$** (silnik pracuje też na jałowym).
> 2. $d_{shaft} \in \{3, 4\}$ mm → zawsze O-ring CS 1.0 FKM + PTFE (brak simmeringów < 6 mm); przy
>    $v(n_0) > 1.5$ m/s ostrzeżenie.
> 3. $d_{shaft} \ge 5$ mm i $v(n_0) \le 1.5$ m/s → X-ring (**D28:** najmniejsze ID ≥ $d$; katalog 5.28,
>    6.07, 7.65 mm z PDF + 📚 9.25, 10.82, 12.42 mm — AS568-012…014).
> 4. $d_{shaft} \ge 5$ mm i $v(n_0) > 1.5$ m/s → simmering o $d = d_{shaft}$; $v > 8$ m/s ostrzeżenie,
>    $v > 12$ m/s błąd krytyczny.

**Wymiary rowków z korektą technologiczną FDM / mSLA**

| Rodzaj rowka | Docelowy zgniot ε | Głębokość nominalna h_row | Szerokość nominalna b_row | Korekta CAD — BBL H2D (FDM) | Korekta CAD — Saturn 4 Ultra (mSLA) |
|---|---|---|---|---|---|
| Statyczny (czop pokrywy) | 18 ÷ 24 % | 0.78 · CS | 1.35 · CS | Zmniejsz $h_{row}$ o 0.05 mm; $d_{czop} = D_s - 0.1$… (ucięte w PDF) → 🔧 ❓ w programie $D_s - 0.10$ mm | $h_{row}$ nominalne; $d_{czop} = D_s - 0.0$… (ucięte w PDF) → 🔧 ❓ w programie $D_s - 0.05$ mm |
| Dynamiczny (wał obrotowy) | 8 ÷ 12 % | 0.90 · CS | 1.20 · CS | Nie drukować rowków obrotowych w FDM — stosować gniazdo pod simmeryng | $h_{row}$ nominalne; średnica gniazda + 0.05 mm, wygładzić papierem P2000 |

> 🔧 ❓ **D29:** korekty $d_{czop}$ są ucięte w samym PDF („$D_s - 0.1$…”, „$D_s - 0.0$…”). Program
> używa tymczasowo $D_s - 0.10$ mm (H2D) i $D_s - 0.05$ mm (Saturn) — do potwierdzenia.

- **Dobór materiału uszczelnienia:**
  - **NBR 70 ShA:** najtańszy, idealny na pokrywy statyczne i do pracy z mgłą olejową
    (−30 do +100 °C), wysokie tarcie na sucho ($\mu \approx 0.50$).
  - **FKM (Viton) 75 ShA:** odporność termiczna do +200 °C, niskie tarcie
    ($\mu \approx 0.35\text{–}0.40$), bardzo niskie odkształcenie trwałe — **pierwszy wybór na
    simmeryngi i uszczelnienia wału**.
  - **PTFE (pierścienie teflonowe / powłoka):** najniższe tarcie ($\mu \approx 0.10$), brak
    zjawiska *stick-slip* — kluczowe dla silników MICRO pracujących całkowicie bezolejowo
    (wymaga jednak precyzyjnego gniazda z mSLA).

---

## 4. Przykłady liczbowe (do ręcznej weryfikacji obliczeń)

Wszystkie przykłady używają jednolitej stałej $p_{atm} = 1.01325\,bar$, temperatury
$T = 293.15\,K$ ($\sqrt{R_{air} T} = 290.08\,m/s$) oraz dokładnych wzorów z rozdziału 2.

> 🔧 **Przykłady są testami regresyjnymi programu** (D31: tolerancja 0.5 % dla wartości wprost ze
> wzorów, 1.5 % dla łańcucha $p_{rob} \to Q_{air} \to \Delta p$, bo PDF zaokrągla wartości pośrednie;
> dobory katalogowe — dokładnie). Przeliczenie z pełną precyzją różni się tylko w ostatniej cyfrze,
> np. MICRO $Q_{air}$ = 81.50 (PDF 81.6) l/min, $L_{10h}$ = 3775 (PDF 3800) h; HEAVY
> $L_{10h}$ = 3322 (PDF 3315) h, $P_{\max}$ = 520.2 (PDF 520.5) W. Jedyna różnica merytoryczna to D9
> w wariancie 3.

### Wariant 1: MICRO ($D_{ext} = 22.0\,mm$, napęd bezpośredni $i = 1$)

- **Założenia:** $D_{ext} = 22.0\,mm$, $p_{komp} = 6.0\,bar$, wąż PU 6/4 mm ($d_{wąż} = 4.0\,mm$,
  $L_{wąż} = 3.0\,m$, 2 szybkozłączki $\sum\zeta_i = 4.0$). Korpus i stator z żywicy inżynieryjnej
  High-Temp/Rigid na Saturn 4 Ultra 16K ($R_m = 55\,MPa$, $S_F = 3.5 \implies \sigma_{dop} = 15.7\,MPa$),
  pokrywy wkręcane lub spinane przez ucha montażowe.
- **Krok 1 — Geometria i kontrola kolizji rowków (wzory 7–11):**
  - Ścianka (wzór 7): $t_B = \frac{0.6 \times 22.0}{2(15.7) + 0.6} = 0.41\,mm < t_{\min,tech} = 1.6\,mm$.
    Przyjmujemy $t_{wall} = 2.5\,mm$ ($0.114\,D_{ext}$).
  - Stator i rotor (wzory 8–9): $D_s = 22.0 - 5.0 = 17.0\,mm$ ($R_s = 8.5\,mm$);
    $D_r = 14.0\,mm$ ($R_r = 7.0\,mm$, $\kappa_r = 0.824$); $\delta_{top} = 0.10\,mm \implies e = 1.40\,mm$;
    $h_{\max} = 2.90\,mm$.
  - Rowki łopatek (wzór 10): $g_{row} = 1.75 \times 2.90 = 5.1\,mm$, $z = 4$, $b_v = 1.0\,mm$.
    Przy wale $d_{shaft} = 4.0\,mm$ rowek promieniowy ($\alpha_v = 0°$) przeciąłby piastę
    ($7.0 - 5.1 = 1.9 < 2.0\,mm$). Pochylenie o $\alpha_v = 32°$ daje:
  - $r_{dno} = \sqrt{7.0^2 + 5.1^2 - 2(7.0)(5.1)\cos 32°} - 0.50 = 3.80 - 0.50 = 3.30\,mm$
  - Ścianka wokół wału ⌀4 mm wynosi $3.30 - 2.00 = 1.30\,mm \ge 1.2\,mm$ (brak kolizji).
  - Komora i objętość skokowa (wzór 11): $L = 15.0\,mm$ ($\lambda_L = 0.882$):
  - $V_g = 2(1.40)(15.0)(4)\left[17.0 \sin 45° - 1.0 \cos 45°\right] = 168.0 \times 11.314 = 1900.7\,mm^3 = 1.90\,cm^3$ 🔧
- **Krok 2 — Prędkość graniczna, przepływ i spadek na wężu (wzory 6, 14–15, 18–21):**
  - Parametry MICRO: $\eta_{m0} = 0.52$, $p_{th} = 1.85\,bar$, $k_{start} = 0.72$,
    $\varepsilon_{fill} = 0.85$, $k_{leak} = 1.45$.
  - Ograniczenie obwodowe ($v_{tip,\max} = 16.0\,m/s$):
    $n_{0,tip} = \frac{60 \times 16.0}{\pi \times 0.017} = 17975\,obr/min$.
  - Ograniczenie dolotem krytycznym ($d_{in} = 2.0\,mm \implies A_{in} = 3.142 \cdot 10^{-6}\,m^2$, $C_d = 0.65$):
  - $Q_{rob,\max} = 0.6847 \times 0.65 \times 3.142 \cdot 10^{-6} \times 290.08 = 4.056 \cdot 10^{-4}\,m^3/s$
  - $n_{0,flow} = \frac{60 \times 4.056 \cdot 10^{-4}}{1.901 \cdot 10^{-6} \times 0.85 \times 1.45} = 10390\,obr/min$
  - Stąd $n_0 = 10390\,obr/min$, a obroty robocze $n_{opt} = 5195\,obr/min$.
  - Zużycie powietrza (wzór 6, po zbieżności $p_{rob} = 5.77\,bar$, $\Pi = 6.695$):
  - $Q_{air} = 1.901 \cdot 10^{-6} \times 5195 \times 0.85 \times 6.695 \times 1.45 \times 1000 = 81.6\,l/min$
  - Spadek w wężu 6/4 mm ($\Pi_{komp} = 6.922$, $\rho_{air} = 8.333\,kg/m^3$,
    $\nu = 2.182 \cdot 10^{-6}\,m^2/s$): $Q_{rzecz} = 1.965 \cdot 10^{-4}\,m^3/s$,
    $v_{wąż} = 15.64\,m/s$ (< 20 m/s OK), $Re = 28670$, $\lambda_f = 0.0243$,
    $\Delta p_{wąż} = (18.23 + 4.0) \cdot 1019 = 22\,650\,Pa \approx 0.23\,bar \implies p_{rob} = 5.77\,bar$.
- **Krok 3 — Osiągi rzeczywiste (wzory 12–13, 16, 22):**
  - $M_{stall} = \frac{(5.77 - 1.85) \cdot 10^5 \times 1.901 \cdot 10^{-6} \times 0.52}{2\pi} = 0.0617\,Nm$ (61.7 mNm).
  - $M_{start} = 0.72 \times 61.7 = 44.4\,mNm$; $M_{rob} = 30.8\,mNm$ przy $5195\,obr/min$;
    $P_{\max} = \frac{\pi \times 0.0617 \times 10390}{120} = 16.8\,W$.
  - *Korekta przy obniżonym ciśnieniu $p = 3.0\,bar$:*
    $k_M = \frac{3.0 - 1.85}{5.77 - 1.85} = 0.293 \implies M_{rob}(3\,bar) = 9.0\,mNm$.
- **Krok 4 — Dobór podzespołów znormalizowanych:**
  - **Wał:** $F_r \approx 5.77 \cdot 10^5 \times 0.014 \times 0.015 = 121\,N$; dla ramienia
    $a_{ram} = 3.0\,mm$: $M_{gn} = 0.182\,Nm$, $M_{red} = 0.190\,Nm$. Dla stali A2
    ($\sigma_{dop} = 55.2\,MPa$): $d_{\min} = 3.27\,mm \to$ **wałek ⌀4 mm** (D-shaft $t_D = 0.6\,mm$).
  - **Łożyska:** 2 × 684-ZZ (4 × 9 × 4 mm, $D = 9\,mm \le 12.76\,mm$, $C = 0.64\,kN$).
    Sprawdzenie trwałości dla $P_{łoż} = 0.0605\,kN$: $L_{10h} = 3800\,h \ge 2000\,h$ (łożysko
    683-ZZ na wale 3 mm dałoby zaledwie 430 h).
  - **Uszczelnienia:** pokrywy (wewnątrz $D_s = 17.0\,mm$, $CS = 1.0\,mm$,
    $h_{row} = 0.78\,mm \implies d_{row} = 15.44\,mm$) — 2 × **O-ring 15.0 × 1.0 mm NBR 70**;
    wał ($v_{shaft} = 1.09\,m/s \le 1.5\,m/s$) — **O-ring 4.0 × 1.0 mm FKM** ze smarem PTFE
    (rowek $h = 0.90\,mm$, $b = 1.20\,mm$). 🔧 Wg D27 program liczy $v$ przy $n_0$ (2.18 m/s) — ten sam
    O-ring, z ostrzeżeniem.

### Wariant 2: STANDARD ⌀40.0 mm (punkt odniesienia + przekładnia planetarna $i = 4$)

- **Założenia:** $D_{ext} = 40.0\,mm$, $p_{komp} = 6.0\,bar$, wąż PU 10/8 mm ($d_{wąż} = 8.0\,mm$,
  $L_{wąż} = 5.0\,m$, $\sum\zeta_i = 4.0$). Konstrukcja hybrydowa: tuleja statora 2.0 mm z żywicy
  High-Temp (Saturn 4 Ultra 16K) wklejona w płaszcz korpusu 3.0 mm z **PA12-CF** (BBL H2D).
- **Krok 1 — Geometria i kontrola kolizji (wzory 7–11):**
  - Ścianka łączna: $t_{wall} = 5.0\,mm$ ($0.125\,D_{ext}$ — mieści tuleję mSLA, płaszcz PA12-CF
    oraz kanały wlotowe).
  - Stator i rotor: $D_s = 30.0\,mm$ ($R_s = 15.0\,mm$); $D_r = 25.2\,mm$ ($R_r = 12.6\,mm$,
    $\kappa_r = 0.84$); $\delta_{top} = 0.15\,mm \implies e = 2.25\,mm$; $h_{\max} = 4.65\,mm$.
  - Rowki łopatek (wzór 10): $g_{row} = 8.2\,mm$, $z = 6$, $b_v = 1.5\,mm$, pochylenie $\alpha_v = 18°$:
  - $r_{dno} = \sqrt{12.6^2 + 8.2^2 - 2(12.6)(8.2)\cos 18°} - 0.75 = 5.43 - 0.75 = 4.68\,mm$
  - Ścianka wokół wału ⌀6 mm wynosi $4.68 - 3.00 = 1.68\,mm$ (bezpieczna).
  - Komora i objętość skokowa (wzór 11): $L = 22.0\,mm$ ($\lambda_L = 0.733$):
  - $V_g = 2(2.25)(22.0)(6)\left[30.0 \sin 30° - 1.5 \cos 30°\right] = 594.0 \times 13.701 = 8138.4\,mm^3 = 8.14\,cm^3$ 🔧
- **Krok 2 — Prędkość graniczna, przepływ i spadek na wężu (wzory 6, 14–15, 18–21):**
  - Parametry STANDARD: $\eta_{m0} = 0.72$, $p_{th} = 0.55\,bar$, $k_{start} = 0.78$,
    $\varepsilon_{fill} = 0.85$, $k_{leak} = 1.18$.
  - Ograniczenie obwodowe ($v_{tip,\max} = 17.5\,m/s$): $n_{0,tip} = 11141\,obr/min$.
  - Ograniczenie dolotem krytycznym ($d_{in} = 3.5\,mm \implies A_{in} = 9.621 \cdot 10^{-6}\,m^2$, $C_d = 0.65$):
  - $Q_{rob,\max} = 1.242 \cdot 10^{-3}\,m^3/s \implies n_{0,flow} = \frac{60 \times 1.242 \cdot 10^{-3}}{8.14 \cdot 10^{-6} \times 0.85 \times 1.18} = 9\,128\,obr/min$
  - Stąd $n_0 = 9130\,obr/min$, $n_{opt} = 4565\,obr/min$.
  - Zużycie powietrza (po zbieżności $p_{rob} = 5.89\,bar$, $\Pi = 6.813$):
  - $Q_{air} = 8.14 \cdot 10^{-6} \times 4565 \times 0.85 \times 6.813 \times 1.18 \times 1000 = 253.9\,l/min$
  - *(Utrzymywalne na warsztatowej sprężarce 2.2–3.0 kW).*
  - Spadek w wężu 10/8 mm: $Q_{rzecz} = 6.114 \cdot 10^{-4}\,m^3/s$, $v_{wąż} = 12.16\,m/s$
    (< 20 m/s OK; na wężu 8/6 mm prędkość przekroczyłaby 21.6 m/s!), $Re = 44580$,
    $\lambda_f = 0.0218$, $\Delta p_{wąż} = (13.63 + 4.0) \cdot 616.1 = 10\,860\,Pa \approx 0.11\,bar \implies p_{rob} = 5.89\,bar$.
- **Krok 3 — Osiągi silnika i przekładni planetarnej ($i = 4.0$, $\eta_g = 0.88$):**
  - Silnik: $M_{stall} = \frac{(5.89 - 0.55) \cdot 10^5 \times 8.14 \cdot 10^{-6} \times 0.72}{2\pi} = 0.498\,Nm$;
    $M_{start} = 0.388\,Nm$; $M_{rob} = 0.249\,Nm$ przy $4565\,obr/min$;
    $P_{\max} = \frac{\pi \times 0.498 \times 9128}{120} = 119.0\,W$.
  - Przekładnia planetarna (PA12-CF, $N_p = 3$, $m = 0.7\,mm$, $z_s = 15$, $z_p = 15$, $z_r = 45$):
    - Warunek montażowy: $(15 + 45)/3 = 20$ (całkowite — OK).
    - Gabaryt w obudowie ⌀40 mm: $d_{fr} = (45 + 2.5) \times 0.7 = 33.25\,mm \implies t_{rim} = 3.38\,mm \ge 2.2\,m = 1.54\,mm$ (OK).
    - Piasta słonecznego: $d_{fs} = (15 - 2.5) \times 0.7 = 8.75\,mm$ (ścianka nad wałem ⌀6 mm
      to 1.38 mm — OK). 🔧 Wg D15 program zgłasza tu ostrzeżenie (< 1.8 mm, minimum FDM).
    - Wytrzymałość zębów przy utyku ($d_s = 10.5\,mm$, $b_w = 10.0\,mm$, $Y = 0.289$,
      $K_\gamma = 1.15$, $K_f = 1.45$):
    - $F_{t,stall} = \frac{2 \times 0.498}{0.0105 \times 3} \times 1.15 = 36.4\,N$,
      $\sigma_{F,stall} = \frac{36.4 \times 1.45}{0.010 \times 0.0007 \times 0.289} = 26.1\,MPa \le 28\,MPa$
    - *(W pracy ciągłej $\sigma_{F,rob} = 13.0\,MPa$).*
  - Wyjście przekładni: $n_{out} = 1141\,obr/min$, $M_{out,rob} = 0.876\,Nm$,
    $M_{out,stall} = 1.753\,Nm$, $P_{out} = 104.7\,W$.
- **Krok 4 — Kompletna lista części znormalizowanych:**
  - **Wały:** silnik — **wałek liniowy C45 ⌀6 mm** ($F_r = 326.5\,N$,
    $a_{ram} = 4.5\,mm \implies M_{red} = 0.852\,Nm$, $d_{\min} = 4.63\,mm$; ścięcie D-shaft na
    długości rotora $l_D = 20\,mm \implies p_{doc,\max} = 16.3\,MPa \le 18\,MPa$; pod kołem
    słonecznym podwójny D-shaft); wyjście — **wałek ⌀8 mm**.
  - **Łożyska:** silnik — 2 × 626-ZZ (6 × 19 × 6 mm, $L_{10h} = 10740\,h$); jarzmo wyjściowe —
    2 × 608-2RS (8 × 22 × 7 mm); satelity — opcjonalnie 3 × sworzeń ⌀4 mm + **HK0408**.
  - **Uszczelnienia:** pokrywy (wewnątrz $D_s = 30.0\,mm$, $CS = 1.5\,mm$,
    $h_{row} = 1.17\,mm \implies d_{row} = 27.66\,mm$) — 2 × **O-ring 27.0 × 1.5 mm NBR 70**; wał
    silnika ($v_{shaft} = 1.43\,m/s$, na biegu jałowym 2.87 m/s) — **simmeryng 6 × 12 × 4 mm FKM**.

### Wariant 3: DUŻY / HEAVY ($D_{ext} = 70.0\,mm$, przekładnia planetarna $i = 4$ + weryfikacja zębów)

- **Założenia:** $D_{ext} = 70.0\,mm$, $p_{komp} = 6.5\,bar$, wąż PU 16/12 mm ($d_{wąż} = 12.0\,mm$,
  $L_{wąż} = 5.0\,m$, $\sum\zeta_i = 4.0$). Korpus i przekładnia z **PA12-CF** (BBL H2D,
  $\sigma_{F,dop} = 28\,MPa$), tuleja statora mSLA High-Temp.
- **Krok 1 — Geometria i kontrola kolizji (wzory 7–11):**
  - Ścianka łączna: $t_{wall} = 7.0\,mm$ (2.5 mm tuleja mSLA + 4.5 mm korpus PA12-CF).
  - Stator i rotor: $D_s = 56.0\,mm$ ($R_s = 28.0\,mm$); $D_r = 47.6\,mm$ ($R_r = 23.8\,mm$,
    $\kappa_r = 0.85$); $\delta_{top} = 0.20\,mm \implies e = 4.00\,mm$; $h_{\max} = 8.20\,mm$.
  - Rowki łopatek (wzór 10): $g_{row} = 14.4\,mm$, $z = 6$ łopatek promieniowych ($\alpha_v = 0°$),
    $b_v = 2.5\,mm$. Promień dna rowków wynosi $23.8 - 14.4 = 9.40\,mm$; wał ⌀10 mm z wpustem
    3 × 3 mm zajmuje promień $6.40\,mm \implies$ pozostaje $3.00\,mm$ litej piasty (brak kolizji).
  - 🔧 **D9 — błąd w przykładzie:** tu pominięto $-b_v/2$ ze wzoru 10. Poprawnie
    $r_{dno} = 23.8 - 14.4 - 1.25 = 8.15\,mm$, ścianka piasty $8.15 - 6.40 = 1.75\,mm$ — nadal bez
    kolizji (≥ 1.6 mm), ale z ostrzeżeniem (< 2.0 mm wg D6). Program i testy stosują wzór 10.
  - Komora i objętość skokowa (wzór 11): $L = 36.0\,mm$ ($\lambda_L = 0.643$):
  - $V_g = 2(4.00)(36.0)(6)\left[56.0 \sin 30° - 2.5 \cos 30°\right] = 1728.0 \times 25.835 = 44643\,mm^3 = 44.6\,cm^3$ 🔧
- **Krok 2 — Prędkość graniczna, przepływ i spadek na wężu (wzory 6, 14–15, 18–21):**
  - Parametry HEAVY: $\eta_{m0} = 0.78$, $p_{th} = 0.40\,bar$, $k_{start} = 0.80$,
    $\varepsilon_{fill} = 0.85$, $k_{leak} = 1.12$.
  - Ograniczenie obwodowe ($v_{tip,\max} = 18.0\,m/s$): $n_{0,tip} = 6139\,obr/min$.
  - Ograniczenie dolotem krytycznym ($d_{in} = 6.5\,mm \implies A_{in} = 3.318 \cdot 10^{-5}\,m^2$, $C_d = 0.65$):
  - $Q_{rob,\max} = 4.284 \cdot 10^{-3}\,m^3/s \implies n_{0,flow} = 6\,048\,obr/min$
  - Stąd $n_0 = 6050\,obr/min$, $n_{opt} = 3025\,obr/min$.
  - Zużycie powietrza (po zbieżności $p_{rob} = 6.33\,bar$, $\Pi = 7.247$):
  - $Q_{air} = 4.464 \cdot 10^{-5} \times 3025 \times 0.85 \times 7.247 \times 1.12 \times 1000 = 931.6\,l/min$
  - **Alarm graniczny (sprężarka):** praca ciągła wymaga przemysłowej sprężarki ≥ 7.5 kW; na
    warsztatowej sprężarce 3 kW (350 l/min) ze zbiornikiem 200 l nabitym do 8 bar silnik popracuje
    impulsowo przez ok. 30–40 s.
  - Spadek w wężu 16/12 mm ($\Pi_{komp} = 7.415$, $\rho_{air} = 8.928\,kg/m^3$):
    $Q_{rzecz} = 2.094 \cdot 10^{-3}\,m^3/s$, $v_{wąż} = 18.51\,m/s$ (< 20 m/s OK),
    $Re = 109100$, $\lambda_f = 0.0174$,
    $\Delta p_{wąż} = (7.25 + 4.0) \cdot 1530 = 17\,210\,Pa \approx 0.17\,bar \implies p_{rob} = 6.33\,bar$.
- **Krok 3 — Osiągi silnika, przekładni ($i = 4.0$, $\eta_g = 0.89$) i weryfikacja granic zębów:**
  - Silnik: $M_{stall} = \frac{(6.33 - 0.40) \cdot 10^5 \times 4.464 \cdot 10^{-5} \times 0.78}{2\pi} = 3.286\,Nm$;
    $M_{start} = 2.629\,Nm$; $M_{rob} = 1.643\,Nm$ przy $3025\,obr/min$;
    $P_{\max} = \frac{\pi \times 3.286 \times 6050}{120} = 520.5\,W$.
  - **Weryfikacja zębów (wzór 17 — przykład wykrycia błędu i poprawki):**
    - *Wariant odrzucony ($N_p = 3$ satelity, $m = 1.25\,mm$, $z_s = 15$, $z_r = 45$, $b_w = 16\,mm$):*
      $F_{t,stall} = 134.4\,N \implies \sigma_{F,stall} = \mathbf{33.7\,MPa} > 28\,MPa$ —
      **ryzyko ścięcia zębów przy utyku!**
    - *Wariant zaakceptowany ($N_p = 4$ **satelity**, $m = 1.25\,mm$, $z_s = 16$, $z_p = 16$,
      $z_r = 48$, $b_w = 18.0\,mm$, $Y = 0.295$, $K_\gamma = 1.25$):*
      - Montaż i gabaryt: $(16 + 48)/4 = 16$ (całkowite); sąsiedztwo satelitów
        $(16 + 2) < 2(16)\sin 45° = 22.63$ (OK); wieniec koronowy
        $d_{fr} = (48 + 2.5) \times 1.25 = 63.13\,mm \implies t_{rim} = 3.44\,mm \ge 2.2\,m = 2.75\,mm$ (OK);
        piasta słonecznego $d_{fs} = 16.88\,mm$ daje 2.04 mm ścianki nad wpustem 3 × 3 mm (OK).
      - Naprężenie przy utyku ($d_s = 20.0\,mm$):
      - $F_{t,stall} = \frac{2 \times 3.286}{0.020 \times 4} \times 1.25 = 102.7\,N$,
        $\sigma_{F,stall} = \frac{102.7 \times 1.45}{0.018 \times 0.00125 \times 0.295} = 22.4\,MPa \le 28\,MPa$ 🔧 (σ_F,dop PA12-CF)
      - *(W pracy roboczej $\sigma_{F,rob} = 11.2\,MPa$ — pełne bezpieczeństwo).*
  - Wyjście przekładni: $n_{out} = 756\,obr/min$, $M_{out,rob} = 5.85\,Nm$,
    $M_{out,stall} = 11.70\,Nm$, $P_{out} = 463.2\,W$.
- **Krok 4 — Dobór podzespołów znormalizowanych:**
  - **Wały:** silnik — **⌀10 mm C45** z wpustem 3 × 3 mm ($F_r = 1085\,N$,
    $a_{ram} = 5.5\,mm \implies M_{red} = 4.12\,Nm$, $d_{\min} = 7.83\,mm$); wyjście — **⌀12 mm C45**
    z wpustem 4 × 4 mm ($M_{red} = 11.78\,Nm \implies d_{\min} = 11.11\,mm$).
    🔧 ❓ **D19a:** z samego skręcania ($M_{out,stall}$ = 11.70 Nm) wychodzi $M_{red}$ = 10.13 Nm, więc
    PDF zakłada niejawne zginanie ≈ 6 Nm o nieznanym źródle. Program ma opcjonalne wejście „siła
    promieniowa na wyjściu” (domyślnie 0) i sprawdza tylko dobór ⌀12, nie $d_{\min}$ = 11.11 mm.
  - **Łożyska:** silnik — 2 × 6000-ZZ (10 × 26 × 8 mm, $C = 4.58\,kN$,
    $P_{łoż} = 0.543\,kN \implies L_{10h} = 3\,315\,h \ge 2000\,h$; mniejsze 6900-ZZ osiągnęłoby tylko
    680 h!); wyjście — 2 × 6201-2RS (12 × 32 × 10 mm, $C = 6.89\,kN$).
  - **Uszczelnienia:** pokrywy (wewnątrz $D_s = 56.0\,mm$, $CS = 2.5\,mm$,
    $h_{row} = 1.95\,mm \implies d_{row} = 52.10\,mm$) — 2 × **O-ring 50.0 × 2.5 mm NBR 70**; wał
    silnika ($v_{shaft} = 1.58\,m/s > 1.5\,m/s$) — **simmeryng 10 × 18 × 5 mm FKM**.

---

## 5. Podział na drukarki (BBL H2D vs Saturn 4 Ultra 16K) i realia warsztatowe

### Tabela DFM (Design for Manufacturing)

| Element silnika | Wybór drukarki | Materiał (1. / 2. wybór) | Orientacja warstw i parametry | Luzy i pasowania CAD (⌀40 mm / MICRO) |
|---|---|---|---|---|
| **Tuleja statora** (gładź cylindra) | **Saturn 4 Ultra 16K** (mSLA) | 1. Żywica **High-Temp / Engineering Rigid**<br>2. Żywica **Tough 2.0** (wygrzewana termicznie) | Oś cylindra prostopadła do stołu (Z ∥ oś), brak podpór na gładzi | Otwór $D_s$: + 0.05 mm (⌀40) / + 0.04 mm (MICRO) na skurcz; szlif mokry P1000–P2000 ($R_a < 0.8\,\mu m$) |
| **Korpus zewnętrzny i pokrywy** | **BBL H2D** (komora 60 °C, dysza 0.4 mm) | 1. **PA12-CF** (niska chłonność wilgoci, wysoka sztywność)<br>2. **PET-CF** lub **PC** | Płasko na stole (Z ∥ oś), 5–6 obrysów, wypełnienie 45 % gyroid | Gniazdo łożyska w FDM (otwory drukują się ciaśniej!): + 0.08 mm (⌀40) / + 0.06 mm (MICRO) — kalibrować testowym pierścieniem |
| **Rotor** (wirnik) | **BBL H2D** (⌀40+) lub **Saturn 4 Ultra** (MICRO) | 1. **PA12-CF** (H2D — wysoka odporność rowków)<br>2. Żywica **Tough-ABS** (mSLA dla MICRO) | Oś pionowo (Z ∥ oś), szew ukryty na dnie rowka | Luz osiowy całkowity $\Delta_{ax}$: 0.10–0.12 mm (⌀40) / 0.06–0.08 mm (MICRO) |
| **Łopatki** | **BBL H2D** (lub arkusz G10/FR4) | 1. **PA12-CF / PET-CF** (alternatywnie cięty laminat szklano-epoksydowy **G10**)<br>2. Żywica **High-Temp / Tough** (tylko MICRO) | Płasko na stole (X–Y wzdłuż osi L — włókna pracują na zginanie) | Luz na grubość w rowku: + 0.08 mm (⌀40) / + 0.05 mm (MICRO); długość łopatki: L − 0.06 mm |
| **Koła zębate przekładni** | **BBL H2D** (dysza 0.2 mm dla m ≤ 0.7, 0.4 mm dla m ≥ 1.0) | 1. **PA12-CF** (samosmarowność, stabilność wymiarowa)<br>2. **PA6-CF** (wymaga kondycjonowania) lub **PET-CF** | Płasko na stole (Z ∥ oś), warstwa 0.08–0.12 mm, 100 % ścianek na zębach | Luz międzyzębny (*backlash*): odsunąć zarys (offset) o − 0.04 mm na bok zęba (m ≥ 0.7) / − 0.025 mm (MICRO) |
| **Uszczelki statyczne TPU** | **BBL H2D** (druga dysza) | 1. **TPU 85A / 90A** (tylko z mechanicznym zamkiem)<br>2. Znormalizowane O-ringi NBR/FKM *(zalecane)* | Nadruk w rowku w kształcie jaskółczego ogona (TPU nie klei się chemicznie do PA12-CF) | Wystawanie ścieżki TPU o + 0.15 mm ponad czoło pokrywy (wyłącznie uszczelnienia statyczne niskociśnieniowe) |

### Najczęstsze przyczyny porażek i sposoby ich eliminacji

1. **Puchnięcie tworzyw i zakleszczanie łopatek:** zwykły nylon (PA6) absorbuje wilgoć ze
   sprężonego powietrza i pęcznieje o 0.3–0.6 %, co błyskawicznie klinuje łopatki w rowkach.
   Stosuj wyłącznie PA12-CF lub PET-CF (absorpcja poniżej 0.2 %), a po druku wygrzewaj detale
   przed ostatecznym pasowaniem (w 80 °C przez 2–4 h).
2. **Brak rozruchu z postoju (przedmuch nad łopatkami):** bez sprężynek pod łopatkami lub
   kanałów podających ciśnienie pod dno rowków powietrze ucieka prosto na wydech. Pod każdą łopatką
   zamontuj 2 miniaturowe sprężynki naciskowe (drut nierdzewny ⌀0.25–0.30 mm,
   $D_{spr} = 1.5\text{–}2.0\,mm$) i wykonaj płytkie podcięcie zasilające w czole rotora.
3. **Przecieki czołowe rotora ($\Delta_{ax}$):** szczeliny między czołami rotora a pokrywami
   odpowiadają za większość strat objętościowych. Splanuj czoła rotora oraz tulei statora na
   papierze P800 położonym na płycie szklanej (kontrola mikrometrem), a luz osiowy ustaw
   podkładkami dystansowymi DIN 988 na wale.
4. **Praca na sucho vs mgła olejowa:** praca bezolejowa ogranicza bezpieczną prędkość łopatek do
   ok. 16 m/s i podnosi $p_{th}$. Miniaturowa naolejarka liniowa (olej pneumatyczny ISO VG 22/32,
   1–2 krople/min) obniża tarcie o 25–35 %, radykalnie ułatwia rozruch silników MICRO i wydłuża
   żywotność gładzi mSLA.

### Najprostsze stanowisko testowe ⌀40 mm do weryfikacji obliczeń

Do empirycznej walidacji wszystkich wzorów wystarczy układ z tanich komponentów pneumatycznych
zamocowany na kawałku sklejki:

1. **Tor zasilania i pomiar $\Delta p_{wąż}$ oraz $Q_{air}$:** sprężarka → filtr-reduktor
   z manometrem glicerynowym (0–10 bar, pomiar $p_{komp}$) → rotametr do powietrza (np.
   25–250 l/min z korekcją ciśnienia wg instrukcji producenta) → badany odcinek węża (np. 5 m PU
   10/8 mm) → trójnik z drugim manometrem tuż przy króćcu silnika (bezpośredni odczyt $p_{rob}$
   oraz rzeczywistego spadku $\Delta p_{wąż} = p_{komp} - p_{rob}$).
2. **Pomiar $p_{th}$, $M_{start}$ i $M_{stall}$:** na wale silnika (lub wyjściu przekładni)
   zamocuj sztywne ramię o długości $R_{ram} = 0.100\,m$ (100 mm) opierające się końcem
   o elektroniczną wagę kuchenną/jubilerską (0.1 g). Wskazanie wagi $m_{waga}$ [kg] daje moment
   $M = m_{waga} \cdot 9.81 \cdot 0.100\,Nm$. Powolne podnoszenie ciśnienia od 0 bar przy zdjętym
   ramieniu aż do ruszenia rotora wyznacza bezpośrednio $p_{th}$.
3. **Pomiar $n_0$ i pełnej krzywej mocy $P(n)$:** naklej na wał pasek odblaskowy i zmierz obroty
   biegu jałowego $n_0$ bezkontaktowym tachometrem laserowym. Następnie nałóż na wał aluminiowy
   lub drukowany krążek hamulcowy o promieniu $R_k$, przewieś przez niego linkę
   bawełnianą/kevlarową (hamulec Prony'ego) obciążoną z jednej strony odważnikami $m_1$, a z drugiej
   podpiętą do cyfrowej wagi bagażowej ($F_2$). Moment obciążający wynosi
   $M = (m_1 g - F_2) \cdot R_k$ — zmieniając $m_1$ i czytając obroty $n$, wykreślisz całą prostą
   $M(n)$ i zweryfikujesz punkt maksymalnej mocy przy $0.5\,n_0$.

---

## 6. 🔧 Jak program stosuje te dane (rozstrzygnięcia D1–D31)

Rejestr rozstrzygnięć niejasności i luk w PDF, zaimplementowanych w `pvm-core`. Szczegóły są przy
odpowiednich wzorach powyżej. Komunikaty diagnostyki w programie odwołują się do tych numerów
(np. „spec. D27”).

| Nr | Temat | Rozstrzygnięcie w programie |
|---|---|---|
| D1 | Parametry empiryczne między klasami | interpolacja liniowa po $D_{ext}$ między 22 / 40 / 70 mm, bez ekstrapolacji, przycięta do zakresu klasy |
| D2 | Granice klas | MICRO ≤ 25 mm, STANDARD ≤ 55 mm, HEAVY > 55 mm |
| D3 | $v_{tip,\max}$ z mgłą olejową | 22 m/s |
| D4 | $p_{\max}$ we wzorze Barlowa | $p_{komp}$ |
| D5 | Wycięcia w ściance | parametr „głębokość wycięć”, domyślnie 0 |
| D6 | Piasta rotora ⌀40–70 | krytyczny < 1.6 mm, ostrzeżenie < 2.0 mm (MICRO: krytyczny < 1.2 mm) |
| D7 | Wymiary | proporcja albo wartość jawna ($t_{wall}$, $D_r$, $L$, $g_{row}$, $d_{in}$) |
| D8 | Zaokrąglenie $g_{row}$ | w górę do 0.1 mm |
| D9 | $r_{dno}$ w przykładzie HEAVY | zawsze wzór 10 (z $-b_v/2$) |
| D10 | Domyślne $d_{in}$ | $0.117\,D_s$, do 0.5 mm |
| D11 | Pętla węża | $\lvert\Delta p_{rob}\rvert$ < 1 Pa, ≤ 25 iteracji |
| D12 | Blasius poza zakresem | $Re > 10^5$: Blasius + informacja; $Re < 3000$: $64/Re$ + ostrzeżenie |
| D13 | $p_{nom}$ w skalowaniu | $p_{rob}$ punktu projektowego |
| D14 | Ścieżka A | wymaga geometrii; reguły $i$ < 1 / 1–3 / 3–6 / > 6; $M_{out,start} = M_{out}$ |
| D15 | Piasta koła słonecznego | krytyczny < 1.2 mm, ostrzeżenie < 1.8 mm |
| D16 | $Y$ Lewisa poza tabelą | interpolacja dla $z$ = 12–20, poza → błąd krytyczny |
| D17 | Domyślne $a_{ram}$ | 3.0 / 4.5 / 5.5 mm + interpolacja |
| D18 | Wał silnika | szereg ≥ max($d_{\min}$, $0.14\,D_{ext}$) |
| D19 | Wał wyjściowy | szereg ≥ max($d_{\min,out}$, $d_{shaft}$ + 2 mm) |
| D19a | Zginanie ≈ 6 Nm na wyjściu HEAVY | nieznane źródło → wejście „siła promieniowa na wyjściu”, domyślnie 0 ❓ |
| D20 | Połączenie wał–piasta | $d \ge 10$ → wpust; $d < 10$ → D-shaft → podwójny D-shaft → kołek |
| D21 | Domyślne $l_D$ | $L - 2$ mm |
| D22 | Wybór łożyska | najmniejsze $D$, potem najmniejsze $B$; 2 szt. na wał |
| D23 | Łożyska wyjścia | -2RS po $d$; brak → -ZZ + ostrzeżenie |
| D24 | Łożyska satelitów | HK, gdy ścianka satelity pod zębami ≥ 1.2 mm |
| D25 | Domyślne CS O-ringów pokryw | 1.0 / 1.5 / 2.5 mm |
| D26 | Katalog i wybór O-ringu | ID całkowite; najbliższe $d_{row}/1.04$ 📚 ❓ |
| D27 | Uszczelnienie wału | $v$ przy $n_0$; $d \in \{3, 4\}$ → zawsze O-ring |
| D28 | Wybór X-ringu | najmniejsze ID ≥ $d$ |
| D29 | Ucięte korekty $d_{czop}$ | H2D: $D_s - 0.10$ mm; Saturn: $D_s - 0.05$ mm ❓ |
| D30 | $R_m$ PA12-CF / Tough 2.0 | 64 / 40 MPa 📚 ❓ |
| D31 | Tolerancje testów | 0.5 % / 1.5 % / dobory dokładnie |

Pozycje z ❓ to wartości tymczasowe — jeśli znasz pełne dane (np. ucięte korekty $d_{czop}$),
trzeba je wpisać do programu.

---

## 7. 🔧 Rozszerzenia w programie spoza PDF

Funkcje dodane w trakcie budowy programu. Nie wprowadzają nowych wzorów fizycznych — korzystają
z wzorów (1)–(29) albo są założeniami konstrukcyjnymi modelu 3D (oznaczone w `cad/README.md` jako [ZAŁ.]).

- **Dobór przekładni wielostopniowej** (`gear_synth`): do zadanego przełożenia całkowitego dobiera
  1…4 stopnie (każdy w zakresie $i$ = 3–6, jak w PDF). Ograniczenia: $z_s$ = 12–20 (zakres tabeli
  Lewisa), $N_p \in \{3, 4\}$, $z_p \ge 12$ [ZAŁ.], moduł z szeregu 0.5 / 0.6 / 0.7 / 0.8 / 1.0 / 1.25 /
  1.5 / 2.0 mm (najmniejszy wystarczający), współosiowość, montaż, sąsiedztwo, $t_{rim} \ge 2.2\,m$,
  wzór 17 przy utyku. Szerokość $b_w$ jest poszerzana do wymogu Lewisa, najwyżej do $0.6\,D_{ext}$
  [ZAŁ.], z krokiem 0.5 mm. Zęby modelowane jako ewolwentowe (kąt przyporu 20°).
- **Materiał między rowkami łopatek:** najmniejsza odległość między osiami sąsiednich rowków
  (odcinki od obwodu rotora w głąb, pochylone o $\alpha_v$, długości $g_{row}$) minus $b_v$. Progi
  jak dla piasty (D6): poniżej $t_{hub,\min}$ błąd krytyczny, poniżej progu ostrzegawczego
  ostrzeżenie. Chroni przed zachodzeniem rowków na siebie przy dużym $z$, głębokich rowkach i dużym
  pochyleniu.
- **Silnik dwukierunkowy:** wymaga rowków promieniowych ($\alpha_v = 0$, inaczej błąd krytyczny);
  osiągi liczone tymi samymi wzorami w obu kierunkach. W modelu 3D porty A (133°) i B (47°)
  symetryczne względem linii uszczelnienia, wydech pomocniczy pod 270°, śruby przeniesione na
  20° / 160° / 225° / 315° [ZAŁ.]. Do zmiany kierunku potrzebny rozdzielacz 5/3 albo 4/3.
- **Zaokrąglony wierzchołek łopatki** od strony statora: półkole $R = b_v/2$ [ZAŁ.]. Ślizga się po
  statorze przy każdym pochyleniu rowka i w obu kierunkach; wysokość łopatki nadal równa $g_{row}$.
  Obliczenia osiągów go nie uwzględniają.
- **Wykonalne warianty (optymalizacja):** przeszukanie siatki $z$, $\kappa_r$, $\alpha_v$,
  $\lambda_L$, $b_v$, $d_{in}$ przy stałym korpusie, materiale, zasilaniu i wale. Każdy kandydat to
  zwykłe obliczenie wzorami (1)–(29); pokazywane są tylko warianty bez błędów krytycznych.
  Zakresy siatki są szersze od zaleceń PDF tylko dla $\kappa_r$ (0.76–0.92), więc warianty spoza
  0.80–0.85 dostają ostrzeżenie.
- **Model 3D** (OpenSCAD, `cad/`): wymiary z `pvm-core`, korekty DFM z tabeli rozdz. 5; założenia
  konstrukcyjne (śruby, czopy, porty, układ osiowy przekładni) w `cad/README.md`.

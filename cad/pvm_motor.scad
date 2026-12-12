// Pneumatic Vane Motor Studio — parametryczny model 3D silnika łopatkowego.
//
// Geometria pochodzi z pvm-core (plik params.scad generowany przez `pvm-cad`).
// Ten plik dodaje tylko KONSTRUKCJĘ (jak części się łączą). Każde założenie,
// którego nie ma w zwiad.pdf, jest oznaczone [ZAŁ.] i opisane w cad/README.md.
//
// Wybór części:  openscad -D 'part="rotor"' -o rotor.stl build/standard/motor.scad
//   part = assembly | assembly_cut | section_mid | section_gear | stator | rotor | vane | cover_front |
//          cover_rear | shaft | sun_gear | planet_gear_<k> | ring_gear_<k> | carrier_<k> | gear_cover |
//          output_shaft   (k = 1…g_n — stopień przekładni; section_gear tnie przez stopień gear_stage)
//          (vanes_asm, planets_asm, purchased_asm — w położeniu montażowym, dla podglądu 3D)
//
// Układ: oś silnika = Z. Komora z ∈ [0, L_ch]. Przód (wyjście wału) po stronie z < 0.
// Środek statora w (0,0); oś rotora i wału przesunięta o mimośród e w +Y
// (punkt styku rotor–stator na górze, obrót przeciwnie do ruchu wskazówek zegara).

// Ten plik NIE jest otwierany bezpośrednio — wczytuje go build/<preset>/motor.scad,
// który najpierw dołącza params.scad danego wariantu.
part = "assembly";
gear_stage = 1;                      // stopień przekroju section_gear

$fa = 2;
$fs = 0.15;
eps = 0.01;

// ------------------------------------------------------------ założenia [ZAŁ.]
// Śruby spinające (decyzja użytkownika: kołnierze z 4 śrubami):
//   MICRO M2, STANDARD M3, HEAVY M4; otwór przelotowy średni (ISO 273), łeb DIN 912.
bolt_d    = [2.0, 3.0, 4.0][size_class];
bolt_hole = [2.4, 3.4, 4.5][size_class];
bolt_head = [3.8, 5.5, 7.0][size_class];
nut_h     = [1.6, 2.4, 3.2][size_class];
// Oś śruby tuż za obrysem korpusu, otwór nie nacina rury statora.
R_b = D_ext / 2 + bolt_hole / 2 + 0.6;
rev = !is_undef(reversible) && reversible == 1;   // silnik dwukierunkowy
// [ZAŁ.] śruby omijają porty: jednokierunkowy 133°/313°; dwukierunkowy A 133°, B 47°, wydech 270°
// (4 śruby symetrycznie względem osi uszczelnienia, ≥ 27° od każdego portu).
bolt_angles = rev ? [20, 160, 225, 315] : [0, 90, 180, 270];
rim = max(bolt_head / 2 + 0.5, bolt_hole / 2 + t_min_tech);
t_fl = max(t_min_tech, bolt_d);      // [ZAŁ.] grubość kołnierza statora

// Czop pokrywy: rowek O-ringu + po 1 mm (min. 0.5·CS) z każdej strony, zaokr. do 0.5 mm. [ZAŁ.]
l_sp = ceil((oring_groove_w + 2 * max(1.0, 0.5 * oring_cs)) * 2) / 2;

shaft_bore = d_shaft + 0.2;          // [ZAŁ.] luz wału w pokrywach (wał nie dotyka pokrywy)
bearing_recess = 0.3;                // [ZAŁ.] łożysko tylne cofnięte od czoła rotora
seal_len = seal_kind == "lip" ? seal_pocket_w : 1.0 + seal_groove_w;
T_f = max(l_sp + t_fl, bearing_B + seal_len + t_min_tech);   // pokrywa przednia (z czopem)
T_r0 = max(l_sp + t_fl, bearing_recess + bearing_B + t_min_tech);   // pokrywa tylna bez zaworu
stub = 3 * d_shaft;                  // [ZAŁ.] czop wyjściowy wału

// ------------------------------------------------------------ zawór LEWO–STOP–PRAWO [ZAŁ.]
// Dobór (gniazdo, kanały, suwak, O-ringi, kołek) liczy pvm-core (parts::valve), tu tylko konstrukcja.
// Suwak ma oś w osi statora (0,0), za pokrywą. Układ zaworu: kąt a ↔ kąt silnika 90° + a;
// P = 0° (do góry, szybkozłączka), A = +90° (lewo, port 133°), B = −90° (prawo, port 47°).
// Obrót suwaka φ: PRAWO = +45° (P→A, B→wydech), STOP = 0 (P zaślepione, A i B na wydech),
// LEWO = −45° (P→B, A→wydech). Widok od tyłu (z +Z): dźwignia w dół = STOP, w prawo = PRAWO.
// Pokrywa drukuje się tyłem na stole (do góry = −Z), więc kanały poziome mają strop łezkowy
// zwrócony ku −Z (zwis 45°), a ślepe dna otworów są stożkami 45°.
valve_on = !is_undef(has_valve) && has_valve == 1 && rev;
vR = v_D / 2;
dc = v_dc;
v_bore = v_D + 0.1;                  // [ZAŁ.] otwór korpusu (+0.1 jak gniazda H2D)
v_spool = v_D - 0.2;                 // [ZAŁ.] suwak: luz promieniowy 0.15 mm w otworze
v_w = valve_on ? asin(min(1, dc / 2 / vR)) : 0;   // półkąt portu na obwodzie suwaka
z0 = L_ch + l_sp;                    // czoło statora = przylga pokrywy tylnej
z_brg_top = L_ch + bearing_recess + bearing_B;
// stos suwaka, u = 0 na czole suwaka (strona komory), rośnie ku tyłowi
u_g1 = 1.5 + v_or_w / 2;                                   // dolny rowek O-ringu
u_pk0 = 1.5 + v_or_w + 2.0;                                // strop kieszeni (faza 45°)
u_pk1 = u_pk0 + v_pocket_h;                                // dno kieszeni
u_port = u_pk1 - dc / 2 - 0.3;                             // oś portów P/A/B i otworów wydechu
u_g2 = u_pk1 + 2.0 + v_or_w / 2;                           // górny rowek O-ringu
u_ret = u_g2 + v_or_w / 2 + 2.0 + v_pin_d / 2;             // rowek kołka ustalającego
u_face = max(u_ret + v_pin_d / 2 + 1.5, u_port + th_len + 2.0 + dc / 2);   // + gniazdo szybkozłączki
zv0 = max(z_brg_top + t_min_tech + 0.5 + v_bore / 2,       // dno stożkowe otworu nad łożyskiem
          z0 + t_min_tech + dc / 2 * sqrt(2) - u_port);    // kanały A/B nad przylgą
z_p = zv0 + u_port;
z_back = zv0 + u_face;
T_r = valve_on ? z_back - L_ch : T_r0;
// kanały A/B: przy statorze w żeberkach na kątach portów, dalej w pokrywie wokół suwaka
f_or_od = f_or_id + 2 * f_or_cs;                           // rowek czołowy: O-ring oparty o ściankę zewn.
// promień żeberka: ścianka do otworu statora, przylga rowka czołowego, ≥ 0.8 mm do otworów śrub
// (|R_c∠a − R_b∠b| ≥ need ⇔ R_c ≥ R_b·cosΔ + √(need² − R_b²·sin²Δ), gdy need > R_b·|sinΔ|)
function rc_bolt(need) = max([0, for (a = [133, 47])   // = port_angles A/B (definiowane niżej)
    for (b = bolt_angles)
    let (dl = a - b, s = R_b * sin(dl), c = R_b * cos(dl))
    abs(s) < need && c > 0 ? c + sqrt(need * need - s * s) : 0]);
R_c = max(D_s / 2 + t_min_tech + dc / 2, D_s / 2 + 0.8 + f_or_od / 2,
          rc_bolt(f_or_od / 2 + bolt_hole / 2 + 0.8));
r_lug = f_or_od / 2 + 1.6;
// pokrętło (jedna część z suwakiem)
g_k = max(nut_h + 0.6, 2.0);       // szczelina pokrętło–pokrywa: dźwignia nad nakrętkami
t_k = 4.0;                           // grubość tarczy i dźwigni
k_r = vR + 6.5;                      // promień tarczy
r_det = vR + 3;                      // zatrzask: wgłębienia 45° w pokrywie, wypust na języczku
r_stop = vR + 4;                     // ogranicznik ±45°: kołek pod tarczą w łukowym rowku
l_tongue = 9;                        // języczek zatrzasku (wzdłuż dźwigni)
L_lev = r_det + l_tongue + 6;        // dźwignia (szer. 9 mm), nasada języczka w niej
y_f = max(k_r + 3 + port_body_d / 2, vR + 1.6 + th_D / 2 + th_clear + th_chamfer);   // oś szybkozłączki
port_boss_r = max(port_body_d / 2, th_D / 2 + th_clear + port_wall);
z_ret = zv0 + u_ret;

// Pochodne z pvm-core / DFM
L_rot = L_ch - ax_clear;             // rotor krótszy o luz osiowy Δ_ax
h_vane = g_row;                      // łopatka = głębokość rowka (≈ 42 % podparcia przy h_max, rozdz. 3)
vane_tip_r = b_v / 2;                // [ZAŁ.] wierzchołek od strony statora: pełne zaokrąglenie R = b_v/2
rotor_pos = [0, e_ecc];
// [ZAŁ.] jak w GUI: WLOT, WYLOT — albo A, B (symetryczne względem uszczelnienia na 90°) + wydech dolny
port_angles = rev ? [133, 47, 270] : [133, 313];
port_d = d_in;                       // [ZAŁ.] wylot = średnica dolotu

// ------------------------------------------------------------ przekładnia [ZAŁ.]
// Obudowa wieńca jest współosiowa z WAŁEM (t_rim w pvm-core liczone od osi wału),
// więc jest przesunięta o mimośród e względem korpusu silnika; kołnierze i śruby wspólne.
gb_floor = t_min_tech;               // dno obudowy 1. wieńca — dociska łożysko przednie silnika
gb_ax = 0.3;                         // luz osiowy kół i jarzm
zf = -T_f;                           // czoło pokrywy przedniej
// Stopień s (0 = przy silniku): od góry [dno] luz, koła b_w, luz, jarzmo, luz.
// [ZAŁ.] Słoneczne stopnia s+1 jest jednolite z jarzmem stopnia s; jarzma pośrednie są
// „pływające” — centrują je satelity następnego stopnia, nie mają łożysk.
function planet_hk(s) = planet_bearing_D[s] > 0 && (g_d_fp[s] - planet_bearing_D[s]) / 2 >= 1.2;
function planet_bore(s) = planet_hk(s) ? planet_bearing_D[s] : planet_pin_d[s] + 0.15;   // sworzeń: luz 0.15
function t_car(s) = max(2 * t_min_tech, 1.5 * planet_pin_d[s]);                       // wcisk sworznia ≥ 1.5·d
function carrier_d(s) = gm[s] * (gz_r[s] - 2) - 1.0;                                   // w głowach wieńca
function stage_h(s) = (s == 0 ? gb_floor : 0) + 3 * gb_ax + gb_w[s] + t_car(s);
function z_seg_top(s) = s <= 0 ? zf : z_seg_top(s - 1) - stage_h(s - 1);
function z_gear_top(s) = z_seg_top(s) - (s == 0 ? gb_floor : 0) - gb_ax;
function z_gear_bot(s) = z_gear_top(s) - gb_w[s];
function z_car_top(s) = z_gear_bot(s) - gb_ax;
function z_car_bot(s) = z_car_top(s) - t_car(s);
function z_seg_bot(s) = z_car_bot(s) - gb_ax;
g_last = g_n - 1;
z_hous_bot = has_gearbox == 1 ? z_seg_bot(g_last) : zf;
T_o = 2 * out_bearing_B + t_min_tech;                               // pokrywa wyjścia: 2 łożyska + przegroda
z_cov_bot = z_hous_bot - T_o;
out_z0 = z_cov_bot - 3 * out_d;                                     // czop wyjściowy 3·d
out_z1 = has_gearbox == 1 ? z_car_top(g_last) : 0;
gb_len = has_gearbox == 1 ? zf - z_cov_bot : 0;

// ------------------------------------------------------------ kontrole
grip = T_f + L_ch + T_r + gb_len;
bolt_len = grip + nut_h + 1.5;
wall_rear = (D_s / 2 - cover_groove_h) - (bearing_seat / 2 + e_ecc);
echo(str("=== PVM CAD: Ø", D_ext, " mm, łożysko ", bearing_name, ", wał Ø", d_shaft, " ", shaft_conn));
echo(str("Pokrywa przednia T_f = ", T_f, " mm, tylna T_r = ", T_r, " mm, czop l_sp = ", l_sp, " mm"));
echo(str("Śruby: ", len(bolt_angles), " × M", bolt_d, " × ", ceil(bolt_len), " mm (chwyt ", grip, " mm) + nakrętki; rozstaw R = ", R_b, " mm"));
echo(str("Ścianka tylnego gniazda łożyska pod rowkiem O-ringu: ", wall_rear, " mm",
         wall_rear < 1.8 ? "  <-- PONIŻEJ t_min przy wycięciu (1.8 mm)!" : "  (OK ≥ 1.8 mm)"));
echo(str("Piasta rotora: r_dno − (d/2 + t_wpust) = ", r_dno - d_shaft / 2 - key_t2, " mm"));
if (has_gearbox == 1) {
    echo(str("Przekładnia i = ", g_ratio, " (", g_n, g_n == 1 ? " stopień" : " stopnie",
             "), obudowy wieńców + pokrywa wyjścia = ", gb_len, " mm"));
    for (s = [0 : g_last])
        echo(str("  Stopień ", s + 1, ": i = ", g_ratios[s], ", m ", gm[s], ", ", gz_s[s], "/", gz_p[s], "/", gz_r[s],
                 ", N_p = ", gn_p[s], ", b_w = ", gb_w[s], " mm; satelity: ",
                 planet_hk(s) ? str(planet_bearing_name[s], " na sworzniu Ø", planet_pin_d[s])
                              : str("sworzeń Ø", planet_pin_d[s], " bez łożyska"),
                 s == 0 ? "; słoneczne na wale silnika" : "; słoneczne jednolite z jarzmem stopnia poprzedniego"));
    echo(str("Wyjście: 2 × ", out_bearing_name, ", wał Ø", out_d, " ", out_conn));
}
if (valve_on) {
    d_bolt_ab = min([for (k = [0, 1]) for (b = bolt_angles)
        norm([R_c * cos(port_angles[k]) - R_b * cos(b), R_c * sin(port_angles[k]) - R_b * sin(b)])]) - f_or_od / 2 - bolt_hole / 2;
    echo(str("Zawór LEWO–STOP–PRAWO: gniazdo ", port_name, " (", port_bspp == 1 ? "BSPP 55°" : "metryczny 60°",
             ", D ", th_D, " × P ", th_P, ", D1 ", th_D1, ", długość ", th_len, " mm, gwint ", (!is_undef(th_lh) && th_lh == 1) ? "LEWY" : "prawy", ", luz ", th_clear, ", faza ", th_chamfer,
             ", ścianka bossu ", port_wall, " mm)"));
    echo(str("  Suwak Ø", v_D, " mm (otwór ", v_bore, ", suwak ", v_spool, "), kanały Ø", dc, " mm, port ±", v_w,
             "°, kieszeń ", v_pocket_h, " × ", v_pocket_t, " mm, O-ringi 2 × ", v_or_id, "×", v_or_cs,
             ", czołowe 2 × ", f_or_id, "×", f_or_cs, ", kołek Ø", v_pin_d, "×", v_pin_len));
    echo(str("  Pokrywa tylna z zaworem T_r = ", T_r, " mm; kanały A/B wokół suwaka na r = ", r_m,
             r_m > r_m_in ? " (poza śrubami — obrys pokrywy powiększony)" : " (między suwakiem a śrubami)"));
    echo(str("  Ścianka rowek czołowy A/B – otwór śruby: ", d_bolt_ab, " mm", d_bolt_ab < 0.8 ? "  <-- ZA MAŁO!" : "  (OK)"));
    echo("  Położenia (widok od tyłu): dźwignia w dół = STOP, w prawo = PRAWO (P→A), w lewo = LEWO (P→B).");
}

// ------------------------------------------------------------ 2D pomocnicze
module flange2d() {
    hull() {
        circle(d = D_ext);
        for (a = bolt_angles) rotate(a) translate([R_b, 0]) circle(r = rim);
    }
}

module bolt_holes(h, z0) {
    for (a = bolt_angles) rotate(a) translate([R_b, 0, z0]) cylinder(d = bolt_hole, h = h);
}

// Znacznik orientacji (mimośród do góry): wgłębienie Ø1 × 0.5 mm przy śrubie na 90°.
module marker(z, up = true) {
    translate([0, (D_ext / 2 + R_b - bolt_hole / 2) / 2, up ? z - 0.5 : z - eps])
        cylinder(d = 1.0, h = 0.5 + eps);
}

// Profil otworu/wału: D, podwójne D albo okrąg.
module shaft_profile(d, flat_depth, conn) {
    if (conn == "dflat")
        intersection() { circle(d = d); translate([-d, -d]) square([2 * d, d + d / 2 - flat_depth]); }
    else if (conn == "ddflat")
        intersection() { circle(d = d); square([2 * d, d - 2 * flat_depth], center = true); }
    else
        circle(d = d);
}

// ------------------------------------------------------------ stator
module stator() {
    difference() {
        union() {
            translate([0, 0, -l_sp]) cylinder(d = D_ext, h = L_ch + 2 * l_sp);
            for (zf = [-l_sp, L_ch + l_sp - t_fl]) translate([0, 0, zf]) linear_extrude(t_fl) flange2d();
            if (valve_on) for (a = [port_angles[0], port_angles[1]]) rotate(a) port_lug();
        }
        translate([0, 0, -l_sp - 1]) cylinder(d = bore_cad, h = L_ch + 2 * l_sp + 2);
        bolt_holes(L_ch + 2 * l_sp + 2, -l_sp - 1);
        // z zaworem porty A/B prowadzą kanałami do pokrywy; wydech dolny zostaje otwarty
        for (a = valve_on ? [port_angles[2]] : port_angles)
            translate([0, 0, L_ch / 2]) rotate([0, 90, a])
                translate([0, 0, D_s / 2 - 1]) cylinder(d = port_d, h = t_wall + 2);
        if (valve_on) for (a = [port_angles[0], port_angles[1]]) rotate(a) port_lug_channel();
        marker(-l_sp, up = false);
        marker(L_ch + l_sp, up = true);
    }
}

// Żeberko portu A/B na statorze (oś X): kanał osiowy Ø dc od okna w komorze do czoła statora.
// Stator drukuje się przodem na stole (do góry = +Z): spód żeberka sfazowany 45°, okno łezkowe ku +Z.
z_win = L_ch - 0.5 - port_d / 2 * sqrt(2);                 // okno tuż przed czopem pokrywy
z_lug0 = z_win - max(port_d, dc) / 2 - 1.5;
module port_lug() {
    drop = R_c + r_lug - (D_ext / 2 - 1);
    hull() {
        translate([R_c, 0, z_lug0]) cylinder(r = r_lug, h = z0 - z_lug0);
        translate([D_ext / 2 - 1 - r_lug, 0, z_lug0 - drop]) cylinder(r = r_lug, h = eps);
    }
}
module port_lug_channel() {
    td_rod([D_s / 2 - 1, 0, z_win], [R_c, 0, z_win], port_d, up = true);
    translate([R_c, 0, z_win]) cylinder(d = dc, h = z0 - z_win + 1);
}

// ------------------------------------------------------------ pokrywy
module spigot_groove(zc) {
    translate([0, 0, zc - oring_groove_w / 2])
        difference() {
            cylinder(d = spigot_d + 1, h = oring_groove_w);
            translate([0, 0, -eps]) cylinder(d = D_s - 2 * cover_groove_h, h = oring_groove_w + 2 * eps);
        }
}

module cover_front() {
    difference() {
        union() {
            translate([0, 0, -T_f]) linear_extrude(T_f - l_sp) flange2d();
            translate([0, 0, -l_sp - eps]) cylinder(d = spigot_d, h = l_sp + eps);
        }
        spigot_groove(-l_sp / 2);
        bolt_holes(T_f + 2, -T_f - 1);
        translate(rotor_pos) {
            translate([0, 0, -T_f - 1]) cylinder(d = shaft_bore, h = T_f + 2);
            // gniazdo łożyska od zewnątrz
            translate([0, 0, -T_f - eps]) cylinder(d = bearing_seat, h = bearing_B + eps);
            // uszczelnienie ciśnieniowe przed łożyskiem (od strony komory)
            if (seal_kind == "lip")
                translate([0, 0, -T_f + bearing_B - eps]) cylinder(d = seal_pocket_d, h = seal_pocket_w + eps);
            else
                translate([0, 0, -T_f + bearing_B + 1.0]) cylinder(d = d_shaft + 2 * seal_groove_h, h = seal_groove_w);
        }
        marker(-T_f, up = false);
    }
}

// ------------------------------------------------------------ kanały i gwinty pod druk [ZAŁ.]
// Kanał poziomy o przekroju łezki: okrąg + daszek 45° (bez podpór). up = true → daszek ku +Z.
module td_blob(d, up) {
    hull() {
        sphere(d = d, $fn = 24);
        translate([0, 0, (up ? 1 : -1) * d / 2 * sqrt(2)]) cube(0.01, center = true);
    }
}
module td_rod(p1, p2, d, up = false) { hull() { translate(p1) td_blob(d, up); translate(p2) td_blob(d, up); } }
module td_path(pts, d, up = false) { for (k = [0 : len(pts) - 2]) td_rod(pts[k], pts[k + 1], d, up); }

// Wypełnienie gwintu zewnętrznego (śruby) powiększone o luz `clr` — odjęte od korpusu daje gwint
// wewnętrzny. Oś +Z od 0 (czoło) do L, prawozwojny (lh = true → lewozwojny). Zarys trapezowy: kąt `ang`, wierzchołek P/8
// (metryczny) albo 0.1·P (Whitworth), stopa pod D1. Fazowanie 45° na wejściu.
module thread_cutter(D, P, L, D1, ang, clr, ch, lh = false) {
    if (lh) mirror([1, 0, 0]) thread_cutter(D, P, L, D1, ang, clr, ch, false);
    else {
        fn = 40;
        r_min = D1 / 2 + clr;
        r_maj = D / 2 + clr;
        h = r_maj - r_min + 0.05;
        w_c = (ang > 57.5 ? 0.125 : 0.1) * P;
        w_b = w_c + 2 * h * tan(ang / 2);
        n = ceil((L + 2 * P) / P * fn);
        prof = [[r_min - 0.05, -w_b / 2], [r_maj, -w_c / 2], [r_maj, w_c / 2], [r_min - 0.05, w_b / 2]];
        pts = [for (i = [0 : n]) let (th = i * 360 / fn, dz = -P + i * P / fn)
                   for (q = prof) [q[0] * cos(th), q[0] * sin(th), q[1] + dz]];
        faces = concat(
            [[3, 2, 1, 0]],
            // boki helisy nie są płaskie — każdy czworokąt jako dwa trójkąty (CGAL wymaga płaskich ścian)
            [for (i = [0 : n - 1]) for (j = [0 : 3]) each [
                [i * 4 + j, i * 4 + (j + 1) % 4, (i + 1) * 4 + (j + 1) % 4],
                [i * 4 + j, (i + 1) * 4 + (j + 1) % 4, (i + 1) * 4 + j]]],
            [[n * 4, n * 4 + 1, n * 4 + 2, n * 4 + 3]]);
        union() {
            intersection() {
                polyhedron(points = pts, faces = faces, convexity = 10);
                translate([0, 0, -1]) cylinder(r = r_maj + 1, h = L + 1);
            }
            translate([0, 0, -1]) cylinder(r = r_min, h = L + 1, $fn = 48);
            // fazowanie wejścia 45°
            translate([0, 0, -eps]) cylinder(r1 = r_maj + ch, r2 = r_min - 0.01, h = r_maj + ch - r_min, $fn = 48);
        }
    }
}

// Gniazdo szybkozłączki: gwint, podcięcie 1 mm, przelot Ø dc do poziomu portów.
// Lokalnie: czoło w z = 0, w głąb korpusu ku +Z.
module port_socket(depth_to_port) {
    thread_cutter(th_D, th_P, th_len, th_D1, port_bspp == 1 ? 55 : 60, th_clear, th_chamfer,
                  lh = !is_undef(th_lh) && th_lh == 1);
    translate([0, 0, th_len - eps]) cylinder(r = th_D1 / 2 + th_clear, h = 1.0, $fn = 48);
    translate([0, 0, th_len]) cylinder(d = dc, h = depth_to_port - th_len, $fn = 32);
}

// ------------------------------------------------------------ pokrywa tylna z zaworem
// Ścieżka kanału A (kąt portu aP) albo B: z żeberka promieniowo do r_m, łukiem do kąta wejścia
// w otwór suwaka (aV), promieniowo do otworu. r_m: między suwakiem a śrubami, jeśli się zmieści,
// inaczej na zewnątrz okręgu śrub (obrys pokrywy rośnie).
r_m_in = vR + dc / 2 + 1.0;
r_m = (r_m_in + dc / 2 + 1.0 <= R_b - bolt_hole / 2) ? r_m_in : R_b + bolt_hole / 2 + 1.0 + dc / 2;
function ab_path(aP, aV) =
    let (n = max(1, ceil(abs(aV - aP) / 12)))
    concat([[R_c * cos(aP), R_c * sin(aP), z_p]],
           [for (k = [0 : n]) let (a = aP + (aV - aP) * k / n) [r_m * cos(a), r_m * sin(a), z_p]],
           [[(vR - 1) * cos(aV), (vR - 1) * sin(aV), z_p]]);
valve_ang = [90, 180, 0];            // P, A, B — kąty silnika wejść do otworu suwaka

module cover_valve2d() {
    hull() {
        flange2d();
        circle(r = v_body_r);
        for (a = [port_angles[0], port_angles[1]]) rotate(a) translate([R_c, 0]) circle(r = r_lug);
        translate([0, y_f]) circle(r = port_boss_r);
        if (r_m > r_m_in) circle(r = r_m + dc / 2 + 2.0);
    }
}

module cover_rear_valve() {
    difference() {
        union() {
            translate([0, 0, z0]) linear_extrude(z_back - z0) cover_valve2d();
            translate([0, 0, L_ch]) cylinder(d = spigot_d, h = l_sp + eps);
        }
        spigot_groove(L_ch + l_sp / 2);
        bolt_holes(z_back - L_ch + 2, L_ch - 1);
        translate([rotor_pos[0], rotor_pos[1], L_ch - eps]) cylinder(d = bearing_seat, h = bearing_recess + bearing_B + eps);
        // otwór suwaka od tyłu, dno stożkowe 45°
        translate([0, 0, zv0 - 0.5]) cylinder(d = v_bore, h = z_back - zv0 + 1.5, $fn = 96);
        translate([0, 0, zv0 - 0.5 - v_bore / 2]) cylinder(r1 = 0, r2 = v_bore / 2, h = v_bore / 2 + eps, $fn = 96);
        // kanały A/B: rowek O-ringu czołowego na przylgi, kanał osiowy, kanał łezkowy do suwaka
        for (k = [0, 1]) {
            a = port_angles[k];
            rotate(a) translate([R_c, 0, z0 - eps]) difference() {
                cylinder(d = f_or_od, h = f_or_h + eps, $fn = 48);
                translate([0, 0, -1]) cylinder(d = f_or_od - 2 * f_or_w, h = f_or_h + 2, $fn = 48);
            }
            rotate(a) translate([R_c, 0, z0 - 1]) cylinder(d = dc, h = z_p - z0 + 1, $fn = 32);
            td_path(ab_path(a, valve_ang[k + 1]), dc);
        }
        // zasilanie P: gniazdo szybkozłączki od tyłu, kanał łezkowy do suwaka
        translate([0, y_f, z_back]) rotate([180, 0, 0]) port_socket(z_back - z_p);
        td_rod([0, y_f, z_p], [0, vR - 1, z_p], dc);
        // kołek ustalający suwak: ślepy otwór ‖ Y przy x = +R_v, wchodzi od góry
        x0 = sqrt(max(0, v_body_r * v_body_r - vR * vR));
        td_rod([vR, x0 - v_pin_len - 0.3, z_ret], [vR, 200, z_ret], v_pin_d + 0.2);
        // zatrzask: wgłębienia stożkowe 45° pod wypust (STOP, PRAWO, LEWO)
        for (ph = [-v_turn, 0, v_turn]) rotate(270 + ph) translate([r_det, 0, z_back - 0.9])
            cylinder(r1 = 0, r2 = 0.9 + eps, h = 0.9 + eps, $fn = 24);
        // ogranicznik: łukowy rowek ±45° pod kołek tarczy
        translate([0, 0, z_back - 1.5]) linear_extrude(1.5 + eps)
            arc2d(r_stop, 3.0, 90 - v_turn - asin(1.2 / r_stop) - 1, 90 + v_turn + asin(1.2 / r_stop) + 1);
        // znacznik położenia (trójkąt) na osi szybkozłączki
        translate([0, k_r + 1.0, z_back - 0.5]) linear_extrude(0.5 + eps) polygon([[-1.2, 2.2], [1.2, 2.2], [0, 0]]);
        marker(z_back, up = true);
    }
}

module arc2d(r, w, a0, a1) {
    intersection() {
        difference() { circle(r = r + w / 2); circle(r = r - w / 2); }
        polygon(concat([[0, 0]], [for (k = [0 : 16]) let (a = a0 + (a1 - a0) * k / 16) 3 * r * [cos(a), sin(a)]]));
    }
}

// ------------------------------------------------------------ suwak z pokrętłem (jedna część)
// Położenie φ = 0 (STOP). Drukowany pokrętłem na stole (do góry = −Z): strop kieszeni i otwory
// wydechu mają fazę/łezkę ku −Z. Rowki O-ringów mają strop 90° o głębokości 0.9·CS (krótki zwis).
z_k0 = z_back + g_k;                 // spód tarczy
z_top = z_k0 + t_k;                  // wierzch tarczy (na stole przy druku)
t_tongue = 1.6;                      // grubość języczka zatrzasku
module pocket_profile() {   // przekrój (r, z) kieszeni; strop ku −Z sfazowany 45°
    t = v_pocket_t;
    polygon([[vR - t, zv0 + u_pk0 + t], [vR - t, zv0 + u_pk1], [vR + 1, zv0 + u_pk1], [vR + 1, zv0 + u_pk0 - 1], [vR, zv0 + u_pk0]]);
}
module valve_spool() {
    union() {
        difference() {
            union() {
                translate([0, 0, zv0]) cylinder(d = v_spool, h = z_k0 - zv0 + eps, $fn = 96);
                translate([0, 0, z_k0]) linear_extrude(t_k) {
                    circle(r = k_r, $fn = 96);
                    hull() { circle(r = 4.5); rotate(270) translate([L_lev - 4.5, 0]) circle(r = 4.5); }
                }
            }
            // rowki O-ringów (głębokość od otworu korpusu)
            for (u = [u_g1, u_g2]) translate([0, 0, zv0 + u - v_or_w / 2]) difference() {
                cylinder(d = v_D + 2, h = v_or_w, $fn = 96);
                translate([0, 0, -1]) cylinder(d = v_D - 2 * v_or_h, h = v_or_w + 2, $fn = 96);
            }
            // kieszeń P→A/B: kąty zaworu −(45° + w) … +(45° + w) wokół P (kąt silnika 90°)
            rotate(90 - v_turn - v_w - 2) rotate_extrude(angle = 2 * (v_turn + v_w + 2), $fn = 96) pocket_profile();
            // kanał wydechu w osi (wylot przez pokrętło), dno stożkowe 45°
            translate([0, 0, z_p]) cylinder(d = v_exh_d, h = z_top - z_p + 1, $fn = 32);
            translate([0, 0, z_p - v_exh_d / 2]) cylinder(r1 = 0, r2 = v_exh_d / 2, h = v_exh_d / 2 + eps, $fn = 32);
            // otwory wydechowe: kąty zaworu ±90°, ±135° (silnika 180°, 0°, 225°, −45°)
            for (a = [180, 0, 225, -45]) td_rod([0, 0, z_p], [(vR + 1) * cos(a), (vR + 1) * sin(a), z_p], dc);
            // rowek kołka ustalającego
            translate([0, 0, z_ret - (v_pin_d + 0.3) / 2]) difference() {
                cylinder(d = v_D + 2, h = v_pin_d + 0.3, $fn = 96);
                translate([0, 0, -1]) cylinder(r = vR - v_pin_d / 2 - 0.2, h = v_pin_d + 2.3, $fn = 96);
            }
            // języczek zatrzasku wzdłuż dźwigni (nasada od strony końca dźwigni): szczelina U
            // przez dźwignię, języczek pocieniony od spodu do t_tongue (sprężynuje ~0.4 mm)
            rotate(270) translate([0, 0, z_k0 - 1]) {
                linear_extrude(t_k + 2) difference() {
                    translate([r_det - 2.3, -2.3]) square([l_tongue + 2.3, 4.6]);
                    translate([r_det - 1.5, -1.5]) square([l_tongue + 2.5, 3.0]);
                }
                translate([r_det - 1.5, -1.5, 0]) cube([l_tongue + 1.5, 3.0, 1 + t_k - t_tongue]);
            }
            // oznaczenia położeń na wierzchu tarczy (pod znacznikiem na pokrywie przy kącie 90°)
            for (m = [[v_turn, "P"], [0, "0"], [-v_turn, "L"]])
                rotate(90 - m[0]) translate([k_r - 2.6, 0, z_top - 0.5]) rotate(-90)
                    linear_extrude(1) text(m[1], size = 2.6, halign = "center", valign = "center");
        }
        // wypust zatrzasku: w stanie swobodnym 0.4 mm poniżej czoła pokrywy (napięcie wstępne)
        rotate(270) translate([r_det, 0, 0]) hull() {
            translate([0, 0, z_k0 + t_k - t_tongue - eps]) cylinder(d = 2.4, h = eps, $fn = 24);
            translate([0, 0, z_back - 0.4 + 1.2]) cylinder(d = 2.4, h = eps, $fn = 24);
            translate([0, 0, z_back - 0.4]) cylinder(d = 0.01, h = eps);
        }
        // kołek ogranicznika w łukowym rowku pokrywy
        translate([0, r_stop, z_back - 1.2]) cylinder(d = 2.4, h = z_k0 - z_back + 1.2 + eps, $fn = 24);
    }
}

module cover_rear() {
  if (valve_on) cover_rear_valve();
  else
    difference() {
        union() {
            translate([0, 0, L_ch + l_sp]) linear_extrude(T_r - l_sp) flange2d();
            translate([0, 0, L_ch]) cylinder(d = spigot_d, h = l_sp + eps);
        }
        spigot_groove(L_ch + l_sp / 2);
        bolt_holes(T_r + 2, L_ch - 1);
        // ślepe gniazdo łożyska od strony komory — tył zamknięty, bez drugiego uszczelnienia
        translate([rotor_pos[0], rotor_pos[1], L_ch - eps])
            cylinder(d = bearing_seat, h = bearing_recess + bearing_B + eps);
        marker(L_ch + T_r, up = true);
    }
}

// ------------------------------------------------------------ rotor
// Rowek k: zaczyna się na obwodzie rotora pod kątem θ_k i biegnie do środka,
// odchylony o α_v (jak w przekroju GUI). Dno rowka płaskie, głębokość g_row.
module vane_slot2d(k) {
    th = 90 + k * 360 / z_vanes;
    translate([D_r / 2 * cos(th), D_r / 2 * sin(th)])
        rotate(th + 180 + alpha_v)
            translate([-1, -slot_w_cad / 2]) square([g_row + 1, slot_w_cad]);
}

// Zakres ścięcia D na wale: od rotora do tylnego końca wału (montaż rotora od tyłu).
flat_z0 = ax_clear / 2 + (L_rot - l_D);
shaft_z_rear = L_ch + bearing_recess + bearing_B;
shaft_z_front = has_gearbox == 1 ? z_gear_bot(0) : -T_f - stub;

module rotor_with_hub() {
    difference() {
        translate([0, 0, ax_clear / 2]) linear_extrude(L_rot) difference() {
            circle(d = D_r);
            for (k = [0 : z_vanes - 1]) vane_slot2d(k);
        }
        // okrągły otwór na przedzie piasty, profil D w strefie zabieraka
        if (shaft_conn == "dflat" || shaft_conn == "ddflat") {
            translate([0, 0, ax_clear / 2 - 1]) cylinder(d = d_shaft, h = flat_z0 - ax_clear / 2 + 1 + eps);
            translate([0, 0, flat_z0]) linear_extrude(L_rot + 1) shaft_profile(d_shaft, t_D, shaft_conn);
        } else if (shaft_conn == "key") {
            translate([0, 0, -1]) linear_extrude(L_ch + 2) {
                circle(d = d_shaft);
                translate([-key_b / 2, 0]) square([key_b, d_shaft / 2 + key_t2]);
            }
        } else {
            translate([0, 0, -1]) cylinder(d = d_shaft, h = L_ch + 2);
        }
    }
}

// ------------------------------------------------------------ łopatka
// Przekrój łopatki: x = wysokość (0 = dno rowka, h_vane = wierzchołek), y = grubość.
// Wierzchołek zaokrąglony (półkole R = b_v/2) — styka się ze statorem w każdym kierunku obrotu.
module vane_profile() {
    hull() {
        square([h_vane - vane_tip_r, b_v]);
        translate([h_vane - vane_tip_r, b_v / 2]) circle(r = vane_tip_r, $fn = 40);
    }
}
// pozycja druku: płasko, długość wzdłuż X, wysokość wzdłuż Y, grubość wzdłuż Z
module vane() { rotate([90, 0, 90]) linear_extrude(vane_len) vane_profile(); }

// ------------------------------------------------------------ wał
module shaft() {
    difference() {
        translate([0, 0, shaft_z_front]) cylinder(d = d_shaft, h = shaft_z_rear - shaft_z_front);
        if (shaft_conn == "dflat" || shaft_conn == "ddflat")
            translate([0, 0, flat_z0]) linear_extrude(shaft_z_rear - flat_z0 + 1)
                difference() { square(3 * d_shaft, center = true); shaft_profile(d_shaft, t_D, shaft_conn); }
        if (shaft_conn == "key")
            translate([-key_b / 2, d_shaft / 2 - (key_h - key_t2), ax_clear / 2 + 1])
                cube([key_b, key_h, L_rot - 2]);
        // pod kołem słonecznym: podwójne D (zwiad.pdf, STANDARD) albo wpust jak w rotorze
        if (has_gearbox == 1 && shaft_conn != "key")
            translate([0, 0, shaft_z_front - 1]) linear_extrude(z_gear_top(0) - shaft_z_front + 1)
                difference() { square(3 * d_shaft, center = true); shaft_profile(d_shaft, t_D, "ddflat"); }
        if (has_gearbox == 1 && shaft_conn == "key")
            translate([-key_b / 2, d_shaft / 2 - (key_h - key_t2), z_gear_bot(0) + 0.5]) cube([key_b, key_h, gb_w[0] - 1]);
    }
}

// ------------------------------------------------------------ przekładnia planetarna
// Zarysy ewolwentowe 20° z pvm-core (fazy zazębienia policzone tam), offset boku z DFM.
module sun_bore2d() {
    if (shaft_conn == "key") { circle(d = d_shaft); translate([-key_b / 2, 0]) square([key_b, d_shaft / 2 + key_t2]); }
    else shaft_profile(d_shaft, t_D, "ddflat");
}

module out_bore2d() {
    if (out_conn == "key") { circle(d = out_d); translate([-out_key_b / 2, 0]) square([out_key_b, out_d / 2 + out_key_t2]); }
    else shaft_profile(out_d, out_t_D, out_conn);
}

module sun_gear() {   // stopień 1, w osi wału
    translate([0, 0, z_gear_bot(0)]) linear_extrude(gb_w[0])
        difference() { offset(delta = g_flank) polygon(g_sun_profile[0]); sun_bore2d(); }
}

module planet_gear(s) {   // lokalnie: oś w (0,0), z od 0 do b_w
    linear_extrude(gb_w[s]) difference() { offset(delta = g_flank) polygon(g_planet_profile[s]); circle(d = planet_bore(s)); }
}

function planet_xy(s, k) = [g_a[s] * cos(g_carrier_deg[s][k]), g_a[s] * sin(g_carrier_deg[s][k])];

module planets_in_place() {   // wszystkie stopnie, w osi wału
    for (s = [0 : g_last]) for (k = [0 : gn_p[s] - 1])
        translate([each planet_xy(s, k), z_gear_bot(s)]) rotate(g_planet_deg[s][k]) planet_gear(s);
}

// Obudowa wieńca stopnia s: osobny segment z kołnierzami (montaż stopniami od wyjścia).
module ring_housing(s) {
    top = z_seg_top(s);
    bot = z_seg_bot(s);
    difference() {
        union() {
            translate([0, 0, bot]) linear_extrude(top - bot) translate(rotor_pos) circle(d = D_ext);
            for (z0 = [top - t_fl, bot]) translate([0, 0, z0]) linear_extrude(t_fl) flange2d();
        }
        translate(rotor_pos) {
            // wręby wieńca; otwór powiększony o |offset| → luz na bokach zębów
            cut_top = s == 0 ? top - gb_floor : top + 1;
            translate([0, 0, bot - 1]) linear_extrude(cut_top - bot + 1)
                offset(delta = -g_flank) polygon(g_ring_hole[s]);
            // dno 1. stopnia: otwór między bieżniami łożyska przedniego (dociska pierścień zewnętrzny)
            if (s == 0) translate([0, 0, top - gb_floor - 1]) cylinder(d = (bearing_D + d_shaft) / 2, h = gb_floor + 2);
        }
        bolt_holes(top - bot + 2, bot - 1);
        marker(bot, up = false);
    }
}

module carrier(s) {   // w osi wału; jarzmo pośrednie niesie słoneczne stopnia s+1
    last = s == g_last;
    difference() {
        union() {
            translate([0, 0, z_car_bot(s)]) cylinder(d = carrier_d(s), h = t_car(s));
            if (last)   // piasta opiera się o bieżnię wewnętrzną łożyska wyjścia
                translate([0, 0, z_hous_bot]) cylinder(d = out_d + 3, h = gb_ax + eps);
            else
                translate([0, 0, z_gear_bot(s + 1)]) linear_extrude(z_car_bot(s) - z_gear_bot(s + 1) + eps)
                    offset(delta = g_flank) polygon(g_sun_profile[s + 1]);
        }
        if (last) translate([0, 0, z_hous_bot - 1]) linear_extrude(t_car(s) + gb_ax + 2) out_bore2d();
        for (k = [0 : gn_p[s] - 1])
            translate([each planet_xy(s, k), z_car_bot(s) - 1])
                cylinder(d = planet_pin_d[s] - 0.05, h = t_car(s) + 2);   // wcisk sworznia
    }
}

module gear_cover() {
    difference() {
        translate([0, 0, z_cov_bot]) linear_extrude(T_o) union() { flange2d(); translate(rotor_pos) circle(d = D_ext); }
        translate(rotor_pos) {
            translate([0, 0, z_cov_bot - 1]) cylinder(d = out_d + 0.5, h = T_o + 2);
            translate([0, 0, z_hous_bot - out_bearing_B]) cylinder(d = out_bearing_seat, h = out_bearing_B + eps);
            translate([0, 0, z_cov_bot - eps]) cylinder(d = out_bearing_seat, h = out_bearing_B + eps);
        }
        bolt_holes(T_o + 2, z_cov_bot - 1);
        marker(z_cov_bot, up = false);
    }
}

module output_shaft() {   // w osi wału
    difference() {
        translate([0, 0, out_z0]) cylinder(d = out_d, h = out_z1 - out_z0);
        if (out_conn == "dflat" || out_conn == "ddflat")
            translate([0, 0, z_hous_bot]) linear_extrude(out_z1 - z_hous_bot + 1)
                difference() { square(3 * out_d, center = true); shaft_profile(out_d, out_t_D, out_conn); }
        if (out_conn == "key")
            translate([-out_key_b / 2, out_d / 2 - (out_key_h - out_key_t2), z_car_bot(g_last) + 0.5])
                cube([out_key_b, out_key_h, t_car(g_last) - 1]);
    }
}

// ------------------------------------------------------------ złożenie
function vdot(a, b) = a[0] * b[0] + a[1] * b[1];

module vanes_in_place(angle = 0) {
    R_s = D_s / 2;
    for (k = [0 : z_vanes - 1]) {
        th = 90 + angle + k * 360 / z_vanes;
        p = [rotor_pos[0] + D_r / 2 * cos(th), rotor_pos[1] + D_r / 2 * sin(th)];
        u = [-cos(th + 180 + alpha_v), -sin(th + 180 + alpha_v)];   // na zewnątrz rowka
        // środek zaokrąglenia leży R_s − r od osi statora → łuk styka się ze statorem
        R_c = R_s - vane_tip_r;
        pu = vdot(p, u);
        s = -pu + sqrt(max(0, pu * pu - (vdot(p, p) - R_c * R_c)));
        tip = p + (s + vane_tip_r) * u;
        translate([tip[0], tip[1], (L_ch - vane_len) / 2])
            rotate(atan2(u[1], u[0]))
                translate([-h_vane, -b_v / 2, 0]) linear_extrude(vane_len) vane_profile();
    }
}

module ring(od, id, h) { difference() { cylinder(d = od, h = h); translate([0, 0, -1]) cylinder(d = id, h = h + 2); } }
module torus(rc, r) { rotate_extrude() translate([rc, 0]) circle(r = r); }

module purchased_parts() {
    // łożyska
    color("silver") translate(rotor_pos) {
        translate([0, 0, -T_f]) ring(bearing_D, d_shaft, bearing_B);
        translate([0, 0, L_ch + bearing_recess]) ring(bearing_D, d_shaft, bearing_B);
    }
    // uszczelnienie wału
    color("black") translate(rotor_pos)
        if (seal_kind == "lip") translate([0, 0, -T_f + bearing_B]) ring(seal_pocket_d, d_shaft, seal_pocket_w);
        else translate([0, 0, -T_f + bearing_B + 1.0 + seal_groove_w / 2]) torus(d_shaft / 2 + seal_cs / 2, seal_cs / 2);
    // O-ringi pokryw
    color("black") for (zc = [-l_sp / 2, L_ch + l_sp / 2])
        translate([0, 0, zc]) torus(D_s / 2 - cover_groove_h + oring_cs / 2, oring_cs / 2);
    // śruby
    if (has_gearbox == 1) translate(rotor_pos) {
        color("silver") {
            translate([0, 0, z_hous_bot - out_bearing_B]) ring(out_bearing_D, out_d, out_bearing_B);
            translate([0, 0, z_cov_bot]) ring(out_bearing_D, out_d, out_bearing_B);
        }
        color("silver") for (s = [0 : g_last]) for (k = [0 : gn_p[s] - 1])
            translate([each planet_xy(s, k), z_car_bot(s)])
                cylinder(d = planet_pin_d[s], h = t_car(s) + gb_ax + gb_w[s]);
    }
    if (valve_on) {
        // szybkozłączka (uproszczona: sześciokąt + tulejka), O-ringi suwaka i czołowe, kołek
        color("silver") translate([0, y_f, z_back]) {
            translate([0, 0, -th_len]) cylinder(d = th_D, h = th_len, $fn = 32);
            cylinder(d = port_body_d * 0.9, h = th_D * 0.6, $fn = 6);
            translate([0, 0, th_D * 0.6]) cylinder(d = port_body_d * 0.85, h = th_D, $fn = 32);
        }
        color("black") for (u = [u_g1, u_g2]) translate([0, 0, zv0 + u]) torus(v_D / 2 - v_or_h + v_or_cs / 2, v_or_cs / 2);
        color("black") for (k = [0, 1]) rotate(port_angles[k]) translate([R_c, 0, z0 + f_or_h - f_or_cs / 2])
            torus(f_or_od / 2 - f_or_cs / 2, f_or_cs / 2);
        color("silver") translate([vR, sqrt(max(0, v_body_r * v_body_r - vR * vR)) - v_pin_len, z_ret])
            rotate([-90, 0, 0]) cylinder(d = v_pin_d, h = v_pin_len, $fn = 16);
    }
    color("dimgray") for (a = bolt_angles) rotate(a) translate([R_b, 0, -T_f - gb_len - bolt_d]) {
        cylinder(d = bolt_d, h = bolt_len + bolt_d);
        cylinder(d = bolt_head, h = bolt_d);
    }
}

// ------------------------------------------------------------ części drukowane do próbnego montażu
// [ZAŁ.] Zamienniki części kupnych, żeby złożyć cały model z samego druku (próba montażu,
// wyłapanie kolizji). Nie przenoszą obciążeń roboczych: łożyska drukowane tylko do obracania
// ręką i krótkich prób na niskim ciśnieniu, kołki zatrzaskowe nie trzymają ciśnienia komory.

plate_gap = 3;   // odstęp części na stole [mm]

// Satelity: komplet N_p sztuk na stole (jedna część na stopień).
function planet_tip_d(s) = 2 * max([for (q = g_planet_profile[s]) norm(q)]);
module planets_plate(s) {
    for (k = [0 : gn_p[s] - 1]) translate([k * (planet_tip_d(s) + plate_gap), 0, 0]) planet_gear(s);
}

// Sworznie satelitów (stal → wydruk): leżąco, ze ścięciem 10 % cieńszej średnicy od spodu (bez podpór).
// Schodkowe: część wbijana w jarzmo (długość t_car) ma pełną średnicę sworznia, a część pod
// satelitą jest cieńsza o pp_relief — drukowany sworzeń nie ma gładkości stali, więc z luzem
// samego otworu (+0.15) satelita się zacina. Stalowy sworzeń w BOM i złożeniu bez zmian.
pp_relief = 0.3;   // [mm] zmniejszenie średnicy części pod satelitą (luz w otworze +0.15 → +0.45)
function planet_pin_len(s) = t_car(s) + gb_ax + gb_w[s];
module pin_lying(d, len, press_len = 0, d_run = 0) {
    dr = d_run > 0 ? d_run : d;
    cut = 0.1 * dr;                              // płaskie dno na poziomie cieńszej części
    translate([0, 0, dr / 2 - cut]) difference() {
        rotate([0, 90, 0]) union() {
            cylinder(d = d, h = press_len > 0 ? press_len : len);
            cylinder(d = dr, h = len);
        }
        translate([-1, -d, -d - dr / 2 + cut]) cube([len + 2, 2 * d, d]);
    }
}
module planet_pins_plate(s) {
    for (k = [0 : gn_p[s] - 1]) translate([0, k * (planet_pin_d[s] + plate_gap), 0])
        pin_lying(planet_pin_d[s], planet_pin_len(s), t_car(s), planet_pin_d[s] - pp_relief);
}
// Tuleja zamiast łożyska HK satelity — wałeczki nie zmieszczą się w ściance (D − d)/2 ≈ 2 mm.
module planet_bushings_plate(s) {
    for (k = [0 : gn_p[s] - 1]) translate([k * (planet_bearing_D[s] + plate_gap), 0, 0])
        ring(planet_bearing_D[s], planet_pin_d[s] + 0.15, planet_bearing_B[s]);
}

// Kołki zatrzaskowe zamiast śrub: łeb z jednej strony, rozcięty zatrzask z drugiej.
// Drukowane leżąco (spód i wierzch ścięte, warstwy wzdłuż kołka), zatrzask sprężynuje w poziomie.
snap_d    = bolt_hole - 0.3;              // luz 0.15 na stronę w otworze
snap_head = bolt_head;
snap_hh   = max(1.5, 0.6 * bolt_d);       // grubość łba
snap_t    = 0.8 * snap_d;                 // wysokość po ścięciu (leżąco)
snap_w    = 0.35 * snap_d;                // szerokość rozcięcia
snap_lip  = 0.45 * snap_w;                // wystawanie zaczepu na stronę
snap_lb   = max(2.0, snap_d);             // długość stożka zatrzasku
snap_x0   = snap_hh + grip + 0.2;         // koniec otworu + luz osiowy 0.2
module snap_pin() {
    slot_len = snap_lb + 2 * snap_d;
    translate([0, 0, snap_t / 2]) intersection() {
        difference() {
            rotate([0, 90, 0]) rotate_extrude($fn = 48) polygon([
                [0, 0], [snap_head / 2, 0], [snap_head / 2, snap_hh], [snap_d / 2, snap_hh],
                [snap_d / 2, snap_x0], [snap_d / 2 + snap_lip, snap_x0 + 0.4],
                [snap_d / 2 - 0.2, snap_x0 + snap_lb], [0, snap_x0 + snap_lb]]);
            translate([snap_x0 + snap_lb - slot_len, -snap_w / 2, -snap_head]) cube([slot_len + 1, snap_w, 2 * snap_head]);
        }
        translate([-1, -snap_head, -snap_t / 2]) cube([snap_x0 + snap_lb + 2, 2 * snap_head, snap_t]);
    }
}
module snap_pins_plate() {
    for (k = [0 : len(bolt_angles) - 1]) translate([0, k * (snap_head + plate_gap), 0]) snap_pin();
}

// Łożysko wałeczkowe print-in-place: pierścienie z rowkiem V, wałeczki w kształcie podwójnego
// stożka (trzymają się same osiowo), bez koszyka. Wymiary zewnętrzne d × D × B jak łożysko stalowe.
// Luz z GUI (pb_gap = łącznie po obu stronach wałeczka); starsze params.scad → 0.2 mm.
pb_clear = (is_undef(pb_gap) ? 0.2 : pb_gap) / 2;   // luz na stronę: wałeczek–bieżnia
pb_wall  = 0.8;    // najcieńsza ścianka pierścienia pod rowkiem
pb_bore  = 0.08;   // otwór drukuje się ciaśniej (korekta jak gniazda łożysk H2D)
function pb_v(B) = min(0.8, B / 5);
function pb_ri(d, B) = d / 2 + pb_wall + pb_v(B);
function pb_ro(D, B) = D / 2 - pb_wall - pb_v(B);
function pb_rho(d, D, B) = (pb_ro(D, B) - pb_ri(d, B)) / 2 - pb_clear;
function pb_rollers(d, D, B) =
    let (rc = (pb_ri(d, B) + pb_ro(D, B)) / 2)
    floor(2 * PI * rc / (2 * (pb_rho(d, D, B) + pb_v(B)) + 0.4));
function pb_ok(d, D, B) = pb_rho(d, D, B) >= 0.9;
module printed_bearing(d, D, B) {
    v = pb_v(B);
    ri = pb_ri(d, B);
    ro = pb_ro(D, B);
    rho = pb_rho(d, D, B);
    if (!pb_ok(d, D, B)) {
        // za mało miejsca na wałeczki — tuleja ślizgowa (obraca się na wale)
        ring(D, d + pb_bore + 0.2, B);
    } else {
        rotate_extrude($fn = 96) polygon([[d / 2 + pb_bore / 2, 0], [ri, 0], [ri - v, B / 2], [ri, B], [d / 2 + pb_bore / 2, B]]);
        rotate_extrude($fn = 96) polygon([[ro, 0], [D / 2, 0], [D / 2, B], [ro, B], [ro + v, B / 2]]);
        n = pb_rollers(d, D, B);
        rc = (ri + ro) / 2;
        for (k = [0 : n - 1]) rotate(k * 360 / n) translate([rc, 0, 0])
            rotate_extrude($fn = 32) polygon([[0, 0], [rho, 0], [rho + v, B / 2], [rho, B], [0, B]]);
    }
}
module bearings_plate(d, D, B, count = 2) {
    for (k = [0 : count - 1]) translate([k * (D + plate_gap), 0, 0]) printed_bearing(d, D, B);
}
for (b = concat([[bearing_name, d_shaft, bearing_D, bearing_B]],
               has_gearbox == 1 ? [[out_bearing_name, out_d, out_bearing_D, out_bearing_B]] : []))
    echo(str("Łożysko drukowane zamiast ", b[0], ": ",
             pb_ok(b[1], b[2], b[3]) ? str(pb_rollers(b[1], b[2], b[3]), " wałeczków Ø", 2 * pb_rho(b[1], b[2], b[3]), "–", 2 * (pb_rho(b[1], b[2], b[3]) + pb_v(b[3])), " mm, luz łącznie ", 2 * pb_clear, " mm")
                                     : "tuleja ślizgowa (za mało miejsca na wałeczki)",
             pb_ok(b[1], b[2], b[3]) && 4 * pb_clear >= pb_v(b[3])
                 ? str(" — UWAGA: luz ≥ ", pb_v(b[3]) / 2, " mm łącznie, wałeczki wypadną z rowka") : ""));
echo(str("Kołki zatrzaskowe: ", len(bolt_angles), " × Ø", snap_d, " × ", snap_x0 + snap_lb, " mm (zamiast śrub M", bolt_d, ")"));

// Uszczelki drukowane z TPU 85A zamiast O-ringów NBR/FKM i simmeringu.
// O-ring → pierścień o przekroju kwadratowym CS × CS ze ściętymi narożami (0.2·CS): ten sam
// zacisk co O-ring (rowki 0.78·CS / 0.90·CS), wypełnienie rowka ≈ 87 % (TPU jest prawie
// nieściśliwy — przekrój okrągły w FDM i tak wychodzi kanciasty). Leży płasko, bez podpór.
// Simmering → tuleja z wargą 45° skierowaną ku komorze (ciśnienie dociska wargę do wału),
// wcisk w gniazdo +0.2 mm na średnicy, warga z wciskiem 0.5 mm na średnicy wału.
ts_ch = 0.2;          // ścięcie naroży przekroju [·CS]
ts_lip_t = 0.9;       // grubość wargi simmeringu [mm] (≈ 2 ścieżki dyszy 0.4)
module printed_oring(id, cs) {
    c = ts_ch * cs;
    r0 = id / 2;
    rotate_extrude($fn = max(64, round(PI * (id + cs) / 0.5))) polygon([
        [r0 + c, 0], [r0 + cs - c, 0], [r0 + cs, c], [r0 + cs, cs - c],
        [r0 + cs - c, cs], [r0 + c, cs], [r0, cs - c], [r0, c]]);
}
module printed_lip_seal(d, D, B) {
    ro = D / 2 + 0.1;
    rb = ro - max(1.2, 0.3 * (D - d) / 2);           // wewnętrzna ścianka korpusu
    ri = d / 2 - 0.25;                               // krawędź wargi
    zt = B - 0.3;
    rotate_extrude($fn = 96) {
        polygon([[rb, 0], [ro, 0], [ro, B], [rb, B]]);
        polygon([[rb - ts_lip_t, 0], [rb + 0.01, 0], [rb + 0.01, 1.5 * ts_lip_t], [ri, zt], [ri, zt - 0.4]]);
    }
}
// [ID, CS, ilość, opis]
ts_rings = concat(
    [[oring_id, oring_cs, 2, "O-ring pokrywy"]],
    seal_kind == "ring" ? [[d_shaft, seal_cs, 1, "pierścień wału"]] : [],
    valve_on ? [[v_or_id, v_or_cs, 2, "O-ring suwaka"], [f_or_id, f_or_cs, 2, "O-ring czołowy A/B"]] : []);
ts_list = [for (r = ts_rings) for (k = [1 : r[2]]) [r[0], r[1]]];
function ts_x(k) = k == 0 ? 0 : ts_x(k - 1) + ts_list[k - 1][0] + 2 * ts_list[k - 1][1] + plate_gap;
module seals_plate() {
    for (k = [0 : len(ts_list) - 1]) translate([ts_x(k) + ts_list[k][0] / 2 + ts_list[k][1], 0, 0])
        printed_oring(ts_list[k][0], ts_list[k][1]);
    if (seal_kind == "lip")
        translate([ts_x(len(ts_list)) + seal_pocket_d / 2 + 0.1, 0, 0]) printed_lip_seal(d_shaft, seal_pocket_d, seal_pocket_w);
}
echo(str("Uszczelki z TPU 85A: ",
         [for (r = ts_rings) str(r[2], " × ", r[3], " ", r[0], "×", r[1], " mm")],
         seal_kind == "lip" ? str(" + simmering z wargą ", d_shaft, "×", seal_pocket_d, "×", seal_pocket_w, " mm") : "",
         min([for (r = ts_rings) r[1]]) < 1.2 ? " — UWAGA: CS < 1.2 mm, drukuj dyszą 0.2 mm" : ""));

// Numer stopnia z nazwy części „<prefiks><1…g_n>” (−1, gdy nie pasuje).
function stage_of(name, prefix, s = 0) =
    s >= g_n ? -1 : name == str(prefix, s + 1) ? s : stage_of(name, prefix, s + 1);

// Części w położeniu montażowym.
module asm(name) {
    rs = stage_of(name, "ring_gear_");
    cs = stage_of(name, "carrier_");
    if (name == "stator") stator();
    else if (name == "rotor") translate(rotor_pos) rotor_with_hub();
    else if (name == "cover_front") cover_front();
    else if (name == "cover_rear") cover_rear();
    else if (name == "shaft") translate(rotor_pos) shaft();
    else if (name == "sun_gear") translate(rotor_pos) sun_gear();
    else if (rs >= 0) ring_housing(rs);
    else if (cs >= 0) translate(rotor_pos) carrier(cs);
    else if (name == "gear_cover") gear_cover();
    else if (name == "output_shaft") translate(rotor_pos) output_shaft();
    else if (name == "valve_spool") valve_spool();
}

// Transformacja „montaż → druk”: [odwrócenie (0/2), tx, ty, tz];  druk = T + R·montaż.
// 2 = obrót 180° wokół osi X (x, y, z) → (x, −y, −z) — NIE lustro, bo lustro zamieniłoby
// gwint prawy na lewy i odbiło rozkład portów/kanałów. (1 = lustro Z w starych eksportach;
// GUI odczytuje oba, więc stare katalogi cad/build/ wyświetlają się poprawnie.)
// Jarzmo pośrednie drukowane odwrócone (słoneczne do góry), ostatnie — piastą w dół.
function xf(name) =
    let (rs = stage_of(name, "ring_gear_"), cs = stage_of(name, "carrier_"))
    name == "stator"       ? [0, 0, 0, l_sp] :
    name == "rotor"        ? [0, -rotor_pos[0], -rotor_pos[1], -ax_clear / 2] :
    name == "cover_front"  ? [0, 0, 0, T_f] :
    name == "cover_rear"   ? [2, 0, 0, L_ch + T_r] :
    name == "shaft"        ? [0, -rotor_pos[0], -rotor_pos[1], -shaft_z_front] :
    name == "sun_gear"     ? [0, -rotor_pos[0], -rotor_pos[1], -z_gear_bot(0)] :
    rs >= 0                ? [2, 0, 0, z_seg_top(rs)] :
    cs >= 0 && cs == g_last ? [0, -rotor_pos[0], -rotor_pos[1], -z_hous_bot] :
    cs >= 0                ? [2, -rotor_pos[0], rotor_pos[1], z_car_top(cs)] :
    name == "gear_cover"   ? [0, 0, 0, -z_cov_bot] :
    name == "output_shaft" ? [0, -rotor_pos[0], -rotor_pos[1], -out_z0] :
    name == "valve_spool"  ? [2, 0, 0, z_top] :      // pokrętłem na stole
    [0, 0, 0, 0];

module print_part(name) {
    t = xf(name);
    translate([t[1], t[2], t[3]])
        if (t[0] == 2) rotate([180, 0, 0]) asm(name); else asm(name);
}

motor_parts = concat(["stator", "rotor", "cover_front", "cover_rear", "shaft"], valve_on ? ["valve_spool"] : []);
gear_parts = has_gearbox == 1
    ? concat(["sun_gear"], [for (s = [1 : g_n]) str("ring_gear_", s)], [for (s = [1 : g_n]) str("carrier_", s)],
             ["gear_cover", "output_shaft"])
    : [];
for (n = concat(motor_parts, gear_parts))
    echo(str("PLACE;", n, ";", xf(n)[0], ";", xf(n)[1], ";", xf(n)[2], ";", xf(n)[3]));

module assembly(angle = 0) {
    color("SteelBlue", 0.55) stator();
    color("Gainsboro") cover_front();
    color("Gainsboro") cover_rear();
    color("DarkOrange") translate(rotor_pos) rotate(angle) rotor_with_hub();
    color("Gold") vanes_in_place(angle);
    color("LightGray") translate(rotor_pos) rotate(angle) shaft();
    if (valve_on) color("Firebrick") valve_spool();
    if (has_gearbox == 1) {
        color("SlateGray", 0.6) for (s = [0 : g_last]) ring_housing(s);
        color("Gainsboro") gear_cover();
        color("Orange") translate(rotor_pos) sun_gear();
        color("Turquoise") translate(rotor_pos) planets_in_place();
        color("DimGray") translate(rotor_pos) for (s = [0 : g_last]) carrier(s);
        color("LightGray") translate(rotor_pos) output_shaft();
    }
    purchased_parts();
}

// ------------------------------------------------------------ wybór części
if (part == "assembly") assembly();
else if (part == "assembly_cut") difference() { assembly(); translate([-200, -200, -500]) cube([200, 400, 1000]); }
else if (part == "section_mid") difference() { assembly(); translate([-100, -100, L_ch / 2]) cube([200, 200, 200]); }
else if (part == "section_gear") difference() { assembly(); translate([-200, -200, (z_gear_top(gear_stage - 1) + z_gear_bot(gear_stage - 1)) / 2]) cube([400, 400, 600]); }
else if (part == "vane") vane();
else if (stage_of(part, "planet_gear_") >= 0) planet_gear(stage_of(part, "planet_gear_"));
else if (stage_of(part, "planets_") >= 0) planets_plate(stage_of(part, "planets_"));
else if (stage_of(part, "planet_pins_") >= 0) planet_pins_plate(stage_of(part, "planet_pins_"));
else if (stage_of(part, "planet_bushings_") >= 0) planet_bushings_plate(stage_of(part, "planet_bushings_"));
else if (part == "snap_pins") snap_pins_plate();
else if (part == "print_seals") seals_plate();
else if (part == "print_bearings_motor") bearings_plate(d_shaft, bearing_D, bearing_B);
else if (part == "print_bearings_output") bearings_plate(out_d, out_bearing_D, out_bearing_B);
else if (part == "vanes_asm") vanes_in_place();
else if (part == "planets_asm") translate(rotor_pos) planets_in_place();
else if (part == "purchased_asm") purchased_parts();
else print_part(part);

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
T_r = max(l_sp + t_fl, bearing_recess + bearing_B + t_min_tech);
stub = 3 * d_shaft;                  // [ZAŁ.] czop wyjściowy wału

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
            for (z0 = [-l_sp, L_ch + l_sp - t_fl]) translate([0, 0, z0]) linear_extrude(t_fl) flange2d();
        }
        translate([0, 0, -l_sp - 1]) cylinder(d = bore_cad, h = L_ch + 2 * l_sp + 2);
        bolt_holes(L_ch + 2 * l_sp + 2, -l_sp - 1);
        for (a = port_angles)
            translate([0, 0, L_ch / 2]) rotate([0, 90, a])
                translate([0, 0, D_s / 2 - 1]) cylinder(d = port_d, h = t_wall + 2);
        marker(-l_sp, up = false);
        marker(L_ch + l_sp, up = true);
    }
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

module cover_rear() {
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

// Sworznie satelitów (stal → wydruk): leżąco, ze ścięciem 10 % średnicy od spodu (bez podpór).
function planet_pin_len(s) = t_car(s) + gb_ax + gb_w[s];
module pin_lying(d, len) {
    cut = 0.1 * d;
    translate([0, 0, d / 2 - cut]) difference() {
        rotate([0, 90, 0]) cylinder(d = d, h = len);
        translate([-1, -d, -d - d / 2 + cut]) cube([len + 2, 2 * d, d]);
    }
}
module planet_pins_plate(s) {
    for (k = [0 : gn_p[s] - 1]) translate([0, k * (planet_pin_d[s] + plate_gap), 0]) pin_lying(planet_pin_d[s], planet_pin_len(s));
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
}

// Transformacja „montaż → druk”: [lustro Z (0/1), tx, ty, tz];  druk = T + M·montaż.
// Jarzmo pośrednie drukowane odwrócone (słoneczne do góry), ostatnie — piastą w dół.
function xf(name) =
    let (rs = stage_of(name, "ring_gear_"), cs = stage_of(name, "carrier_"))
    name == "stator"       ? [0, 0, 0, l_sp] :
    name == "rotor"        ? [0, -rotor_pos[0], -rotor_pos[1], -ax_clear / 2] :
    name == "cover_front"  ? [0, 0, 0, T_f] :
    name == "cover_rear"   ? [1, 0, 0, L_ch + T_r] :
    name == "shaft"        ? [0, -rotor_pos[0], -rotor_pos[1], -shaft_z_front] :
    name == "sun_gear"     ? [0, -rotor_pos[0], -rotor_pos[1], -z_gear_bot(0)] :
    rs >= 0                ? [1, 0, 0, z_seg_top(rs)] :
    cs >= 0 && cs == g_last ? [0, -rotor_pos[0], -rotor_pos[1], -z_hous_bot] :
    cs >= 0                ? [1, -rotor_pos[0], -rotor_pos[1], z_car_top(cs)] :
    name == "gear_cover"   ? [0, 0, 0, -z_cov_bot] :
    name == "output_shaft" ? [0, -rotor_pos[0], -rotor_pos[1], -out_z0] :
    [0, 0, 0, 0];

module print_part(name) {
    t = xf(name);
    translate([t[1], t[2], t[3]])
        if (t[0] == 1) mirror([0, 0, 1]) asm(name); else asm(name);
}

motor_parts = ["stator", "rotor", "cover_front", "cover_rear", "shaft"];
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
else if (part == "print_bearings_motor") bearings_plate(d_shaft, bearing_D, bearing_B);
else if (part == "print_bearings_output") bearings_plate(out_d, out_bearing_D, out_bearing_B);
else if (part == "vanes_asm") vanes_in_place();
else if (part == "planets_asm") translate(rotor_pos) planets_in_place();
else if (part == "purchased_asm") purchased_parts();
else print_part(part);

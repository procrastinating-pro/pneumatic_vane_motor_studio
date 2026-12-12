#!/usr/bin/env bash
# Generuje model 3D silnika z obliczeń pvm-core i eksportuje STL.
# Użycie: cad/build.sh [micro|standard|heavy]          (domyślnie standard)
#         cad/build.sh projekt.json [nazwa_katalogu]    (projekt zapisany z GUI)
set -euo pipefail
PRESET="${1:-standard}"
if [[ "$PRESET" == *.json ]]; then
  PRESET="$(realpath "$PRESET")"
  NAME="${2:-$(basename "$PRESET" .json)}"
else
  NAME="$PRESET"
fi
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(dirname "$HERE")"
OUT="$HERE/build/$NAME"
mkdir -p "$OUT/stl"

# OpenSCAD: preferowany openscad-nightly (backend Manifold — gwint zaworu i kanały renderują się
# w ułamku sekundy), w razie braku zwykły openscad (CGAL — z zaworem kilka minut na pokrywę).
# Wymuszenie: OPENSCAD=/ścieżka/do/openscad cad/build.sh …
if [[ -z "${OPENSCAD:-}" ]]; then
  if command -v openscad-nightly >/dev/null; then OPENSCAD=openscad-nightly
  elif command -v openscad >/dev/null; then OPENSCAD=openscad
  else echo "Brak openscad ani openscad-nightly w PATH" >&2; exit 1
  fi
fi
echo ">> OpenSCAD: $OPENSCAD"

echo ">> Obliczenia pvm-core → $OUT/params.scad"
cargo run -q --release --manifest-path "$ROOT/Cargo.toml" -p pvm-cad -- "$PRESET" "$OUT/params.scad"

cat > "$OUT/motor.scad" <<SCAD
// Wariant $NAME — otwórz ten plik w OpenSCAD (F5 podgląd, F6 render).
include <params.scad>
include <../../pvm_motor.scad>
SCAD

rm -rf "$OUT/stl" "$OUT/asm"
mkdir -p "$OUT/stl" "$OUT/asm"
PARTS=(stator rotor vane cover_front cover_rear shaft)
G_N="$(sed -n 's/^g_n = \([0-9]*\);.*/\1/p' "$OUT/params.scad")"
if [[ "${G_N:-0}" -gt 0 ]]; then
  PARTS+=(sun_gear)
  for ((k = 1; k <= G_N; k++)); do PARTS+=("ring_gear_$k" "carrier_$k" "planets_$k"); done
  PARTS+=(gear_cover output_shaft)
fi
# [ZAŁ.] zawór rewersyjny: suwak z pokrętłem (pokrywa tylna ma wtedy korpus zaworu)
if [[ "$(sed -n 's/^has_valve = \([0-9]*\);.*/\1/p' "$OUT/params.scad")" == "1" ]]; then
  PARTS+=(valve_spool)
fi
for p in "${PARTS[@]}"; do
  echo ">> stl/$p.stl"
  "$OPENSCAD" -q -D "part=\"$p\"" -o "$OUT/stl/$p.stl" "$OUT/motor.scad"
done
# Zamienniki części kupnych do próbnego montażu z samego druku (cad/README.md, założenie 18)
mkdir -p "$OUT/stl/zamienniki"
SUB=(snap_pins print_bearings_motor print_seals)
if [[ "${G_N:-0}" -gt 0 ]]; then
  SUB+=(print_bearings_output)
  # k-ty element listy z params.scad, np. arr g_d_fp 2 → druga wartość z „g_d_fp = [a, b];”
  arr() { sed -n "s/^$1 = \[\(.*\)\];.*/\1/p" "$OUT/params.scad" | tr -d ' ' | cut -d, -f"$2"; }
  for ((k = 1; k <= G_N; k++)); do
    SUB+=("planet_pins_$k")
    # tuleja tylko tam, gdzie satelita ma gniazdo HK (ścianka pod zębami ≥ 1.2 mm, jak w pvm_motor.scad)
    if awk -v f="$(arr g_d_fp "$k")" -v d="$(arr planet_bearing_D "$k")" 'BEGIN { exit !(d > 0 && (f - d) / 2 >= 1.2) }'; then
      SUB+=("planet_bushings_$k")
    fi
  done
fi
for p in "${SUB[@]}"; do
  echo ">> stl/zamienniki/$p.stl"
  "$OPENSCAD" -q -D "part=\"$p\"" -o "$OUT/stl/zamienniki/$p.stl" "$OUT/motor.scad"
done
# Części w położeniu montażowym (tylko do podglądu 3D)
ASM=(vanes_asm purchased_asm)
[[ "${G_N:-0}" -gt 0 ]] && ASM+=(planets_asm)
for p in "${ASM[@]}"; do
  echo ">> asm/$p.stl"
  "$OPENSCAD" -q -D "part=\"$p\"" -o "$OUT/asm/$p.stl" "$OUT/motor.scad"
done
echo ">> raport + manifest położeń"
"$OPENSCAD" -D 'part="vane"' -o "$OUT/stl/vane.stl" "$OUT/motor.scad" 2>&1 | grep '^ECHO' \
  | sed 's/^ECHO: "//; s/"$//' > "$OUT/echo.txt"
grep '^PLACE;' "$OUT/echo.txt" > "$OUT/asm/place.txt"
grep -v '^PLACE;' "$OUT/echo.txt" | tee "$OUT/raport.txt"
rm -f "$OUT/echo.txt"
# Dane wejściowe modelu — GUI porównuje je z bieżącym projektem (czy model jest aktualny).
cargo run -q --release --manifest-path "$ROOT/Cargo.toml" -p pvm-cad -- "$PRESET" "$OUT/projekt.json" >/dev/null
echo "Gotowe: $OUT/stl/"

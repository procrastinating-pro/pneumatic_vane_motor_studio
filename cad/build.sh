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

command -v openscad >/dev/null || { echo "Brak openscad w PATH" >&2; exit 1; }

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
  for ((k = 1; k <= G_N; k++)); do PARTS+=("ring_gear_$k" "carrier_$k" "planet_gear_$k"); done
  PARTS+=(gear_cover output_shaft)
fi
for p in "${PARTS[@]}"; do
  echo ">> stl/$p.stl"
  openscad -q -D "part=\"$p\"" -o "$OUT/stl/$p.stl" "$OUT/motor.scad"
done
# Części w położeniu montażowym (tylko do podglądu 3D)
ASM=(vanes_asm purchased_asm)
[[ "${G_N:-0}" -gt 0 ]] && ASM+=(planets_asm)
for p in "${ASM[@]}"; do
  echo ">> asm/$p.stl"
  openscad -q -D "part=\"$p\"" -o "$OUT/asm/$p.stl" "$OUT/motor.scad"
done
echo ">> raport + manifest położeń"
openscad -D 'part="vane"' -o "$OUT/stl/vane.stl" "$OUT/motor.scad" 2>&1 | grep '^ECHO' \
  | sed 's/^ECHO: "//; s/"$//' > "$OUT/echo.txt"
grep '^PLACE;' "$OUT/echo.txt" > "$OUT/asm/place.txt"
grep -v '^PLACE;' "$OUT/echo.txt" | tee "$OUT/raport.txt"
rm -f "$OUT/echo.txt"
# Dane wejściowe modelu — GUI porównuje je z bieżącym projektem (czy model jest aktualny).
cargo run -q --release --manifest-path "$ROOT/Cargo.toml" -p pvm-cad -- "$PRESET" "$OUT/projekt.json" >/dev/null
echo "Gotowe: $OUT/stl/"

#!/usr/bin/env bash
# Pneumatic Vane Motor Studio — uruchamianie.
#
#   ./run.sh [projekt.json]       aplikacja (GUI), opcjonalnie od razu z projektem
#   ./run.sh stl [wariant|plik]   model 3D + STL (micro | standard | heavy | projekt.json)
#   ./run.sh raport [wariant]     raport Markdown na ekran (micro | standard | heavy)
#   ./run.sh przekladnia W i [p]  dobór stopni dla przełożenia i (wariant W), zapis do p.json
#   ./run.sh test                 testy obliczeń
set -euo pipefail
cd "$(dirname "$0")"

command -v cargo >/dev/null || { echo "Brak cargo — zainstaluj Rust: https://rustup.rs" >&2; exit 1; }

case "${1:-gui}" in
  gui)
    cargo run --release -p pvm-gui
    ;;
  *.json)
    cargo run --release -p pvm-gui -- "$1"
    ;;
  przekladnia)
    cargo run -q --release -p pvm-core --example przekladnia -- "${2:-standard}" "${3:-4}" ${4:+"$4"}
    ;;
  stl)
    exec cad/build.sh "${2:-standard}" ${3:+"$3"}
    ;;
  raport)
    cargo run -q --release -p pvm-core --example raport -- "${2:-standard}"
    ;;
  test)
    cargo test --workspace
    ;;
  -h|--help|help)
    sed -n '2,8p' "$0" | sed 's/^# \{0,1\}//'
    ;;
  *)
    echo "Nieznana komenda: $1 (użyj: ./run.sh help)" >&2
    exit 2
    ;;
esac

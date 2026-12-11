#!/usr/bin/env bash
# Kopiuje pliki projektu do innego folderu, pomijając to, co ignoruje .gitignore
# (target/, cad/build/, eksport/ itd.). Zachowuje strukturę katalogów.
#
# Użycie:  ./kopiuj.sh <folder_docelowy> [--zip]
#   --zip   dodatkowo pakuje wynik do <folder_docelowy>.zip
#
# Kopiowane są pliki śledzone przez git oraz nowe pliki, których .gitignore nie wyklucza
# (nie trzeba ich wcześniej commitować).
set -euo pipefail

usage() { echo "Użycie: $0 <folder_docelowy> [--zip]" >&2; exit 1; }
[[ $# -ge 1 && $# -le 2 ]] || usage
DEST="$1"
ZIP=0
if [[ $# -eq 2 ]]; then [[ "$2" == "--zip" ]] || usage; ZIP=1; fi

SRC="$(cd "$(dirname "$0")" && pwd)"
command -v git >/dev/null || { echo "Brak git w PATH" >&2; exit 1; }
git -C "$SRC" rev-parse --is-inside-work-tree >/dev/null 2>&1 \
  || { echo "$SRC nie jest repozytorium git (uruchom: git init)" >&2; exit 1; }

DEST="$(realpath -m "$DEST")"
case "$DEST/" in
  "$SRC/"*) echo "Folder docelowy nie może leżeć wewnątrz projektu: $DEST" >&2; exit 1 ;;
esac
mkdir -p "$DEST"
if [[ -n "$(ls -A "$DEST")" ]]; then
  echo "Folder docelowy nie jest pusty: $DEST" >&2
  read -r -p "Nadpisać pasujące pliki? [t/N] " ans
  [[ "$ans" == [tT] ]] || exit 1
fi

# Lista plików: śledzone + nieśledzone nieignorowane; -z chroni nazwy ze spacjami.
count=0
while IFS= read -r -d '' f; do
  [[ -f "$SRC/$f" ]] || continue          # pomiń pliki usunięte z dysku
  mkdir -p "$DEST/$(dirname "$f")"
  cp -p "$SRC/$f" "$DEST/$f"
  count=$((count + 1))
done < <(git -C "$SRC" ls-files -z --cached --others --exclude-standard | sort -zu)

echo "Skopiowano $count plików do $DEST ($(du -sh "$DEST" | cut -f1))"

if [[ $ZIP -eq 1 ]]; then
  command -v zip >/dev/null || { echo "Brak programu zip" >&2; exit 1; }
  ARCHIVE="$DEST.zip"
  rm -f "$ARCHIVE"
  (cd "$(dirname "$DEST")" && zip -qr "$ARCHIVE" "$(basename "$DEST")")
  echo "Archiwum: $ARCHIVE ($(du -h "$ARCHIVE" | cut -f1))"
fi

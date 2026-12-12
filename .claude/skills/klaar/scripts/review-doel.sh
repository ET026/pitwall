#!/usr/bin/env bash
# Bepaalt wat /code-review moet bekijken en hoe grondig, zodat een review niet meer kost dan nodig.
# Gebruik: review-doel.sh            toont de argumenten voor /code-review
#          review-doel.sh --gedaan   onthoudt dat de laatst getoonde commit gereviewd is
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"
gitdir=$(git rev-parse --absolute-git-dir)
done_file=$gitdir/pitwall-gereviewd
busy_file=$gitdir/pitwall-review-bezig

if [ "${1:-}" = --gedaan ]; then
    [ -f "$busy_file" ] || { echo "FOUT: er loopt geen review" >&2; exit 1; }
    mv "$busy_file" "$done_file"
    echo "gereviewd tot en met $(git rev-parse --short "$(cat "$done_file")")"
    exit 0
fi

if [ -n "$(git status --porcelain)" ]; then
    echo "FOUT: commit eerst alles, anders mist de review wijzigingen" >&2
    exit 1
fi

# Al eerder gereviewd? Bekijk dan alleen wat erna kwam. Na een rebase of een merge van
# master klopt dat bereik niet meer, en beginnen we opnieuw.
range=origin/master...HEAD
if [ -f "$done_file" ]; then
    last=$(cat "$done_file")
    if git merge-base --is-ancestor "$last" HEAD 2>/dev/null && [ -z "$(git rev-list --merges "$last..HEAD")" ]; then
        range=$last..HEAD
    fi
fi

# Lockfiles zijn gegenereerd en kunnen duizenden regels lang zijn.
# 'top' maakt de paden onafhankelijk van de map waarin de review draait.
paths=(':(top)' ':(top,exclude)Cargo.lock' ':(top,exclude)web/package-lock.json')
files=$(git diff --name-only "$range" -- "${paths[@]}")
lines=$(git diff --numstat "$range" -- "${paths[@]}" | awk '{n += $1 + $2} END {print n + 0}')
code=$(printf '%s\n' "$files" | grep -vE '^$|^(docs/|LICENSE)|^[^.].*\.md$' || true)

git rev-parse HEAD >"$busy_file"
echo "bereik:    $range ($lines regels)"
if [ -z "$code" ]; then
    echo "codereview: overslaan, er is geen nieuwe code"
    exit 0
fi
printf '%s\n' "$files" | sed 's/^/bestand:   /'

# Logica, data, CI en scripts verdienen altijd een grondige blik. low mist daar subtiele fouten.
level=low
if [ "$lines" -gt 80 ] || printf '%s\n' "$code" | grep -qE '^(crates|web/src|web/database|\.github)/|\.sh$'; then
    level=medium
fi
printf 'codereview: %s %s --' "$level" "$range"
printf " '%s'" "${paths[@]}"
echo

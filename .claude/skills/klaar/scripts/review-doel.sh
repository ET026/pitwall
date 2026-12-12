#!/usr/bin/env bash
# Bepaalt welke reviews nodig zijn en over welke commits, zodat ze niet meer kosten dan nodig.
# Gebruik: review-doel.sh                              toont wat /code-review en /security-review moeten bekijken
#          review-doel.sh --gedaan code|security ...   onthoudt welke van de laatst getoonde reviews gelukt zijn
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"
gitdir=$(git rev-parse --absolute-git-dir)
done_file=$gitdir/pitwall-gereviewd
busy_file=$gitdir/pitwall-review-bezig

if [ "${1:-}" = --gedaan ]; then
    shift
    [ $# -gt 0 ] || { echo "FOUT: noem welke review gelukt is: code, security of allebei" >&2; exit 1; }
    [ -f "$busy_file" ] || { echo "FOUT: er loopt geen review" >&2; exit 1; }
    for kind in "$@"; do
        case $kind in
            code | security) ;;
            *) echo "FOUT: onbekende review '$kind', kies code of security" >&2; exit 1 ;;
        esac
    done
    for kind in "$@"; do
        cp "$busy_file" "$done_file-$kind"
        echo "$kind: gereviewd tot en met $(git rev-parse --short "$(cat "$busy_file")")"
    done
    exit 0
fi

if [ -n "$(git status --porcelain)" ]; then
    echo "FOUT: commit eerst alles, anders mist de review wijzigingen" >&2
    exit 1
fi

# Al eerder gereviewd? Bekijk dan alleen wat erna kwam. Na een rebase of een merge van
# master klopt dat bereik niet meer, en beginnen we opnieuw.
range_for() {
    local last
    if [ -f "$done_file-$1" ]; then
        last=$(cat "$done_file-$1")
        if git merge-base --is-ancestor "$last" HEAD 2>/dev/null && [ -z "$(git rev-list --merges "$last..HEAD")" ]; then
            echo "$last..HEAD"
            return
        fi
    fi
    echo origin/master...HEAD
}

# Zonder --no-renames zou een verplaatst bestand alleen onder zijn nieuwe naam meetellen.
changed() {
    git diff --no-renames --name-only "$@"
}

code_range=$(range_for code)
security_range=$(range_for security)

# Lockfiles zijn gegenereerd en kunnen duizenden regels lang zijn.
# 'top' maakt de paden onafhankelijk van de map waarin de review draait.
paths=(':(top)' ':(top,exclude)Cargo.lock' ':(top,exclude)web/package-lock.json')
files=$(changed "$code_range" -- "${paths[@]}")
code=$(printf '%s\n' "$files" | grep -vE '^$|^(docs/|LICENSE)|^[^.].*\.md$' || true)

# De securityreview is veruit de duurste. Dit zijn de bestanden waar hij niets te zoeken heeft:
# documentatie, styling, afbeeldingen en de puntenlogica, die geen invoer van buiten ziet.
# Al het andere telt mee, ook wat we nog niet kennen. Vergeten kost dan geld, geen lek.
harmless='\.(md|css|png|jpe?g|gif|webp|ico)$|^LICENSE$|^crates/domain/(src|tests)/.*\.rs$'
risky=$(changed "$security_range" | grep -vE "^\$|$harmless" || true)

git rev-parse HEAD >"$busy_file"

if [ -z "$code" ]; then
    echo "codereview: overslaan, er is geen nieuwe code"
else
    printf '%s\n' "$files" | sed 's/^/  /'
    printf 'codereview: medium %s --' "$code_range"
    printf " '%s'" "${paths[@]}"
    echo
fi

echo
if [ -z "$risky" ]; then
    echo "securityreview: overslaan, niets nieuws dat de beveiliging raakt"
else
    printf '%s\n' "$risky" | sed 's/^/  /'
    echo "securityreview: $security_range"
fi

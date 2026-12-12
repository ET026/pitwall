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
    for kind in "$@"; do
        case $kind in
            code | security) ;;
            *) echo "FOUT: onbekende review '$kind', kies code of security" >&2; exit 1 ;;
        esac
        [ -f "$busy_file-$kind" ] || { echo "FOUT: er loopt geen review '$kind'" >&2; exit 1; }
    done
    for kind in "$@"; do
        mv "$busy_file-$kind" "$done_file-$kind"
        echo "$kind: gereviewd tot en met $(git rev-parse --short "$(cat "$done_file-$kind")")"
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
security_files=$(changed "$security_range")

# Haalt documentatie uit een lijst bestanden. SKILL.md, AGENTS.md, CLAUDE.md en alles in een
# verborgen map blijven altijd staan, ook onder docs/: dat zijn instructies die een agent
# uitvoert, en dus net zo goed code.
without_docs() {
    awk '
        { name = tolower($0) }
        name == "" { next }
        name ~ /(^|\/)\.|(^|\/)(skill|agents|claude)(\.local)?\.md$/ { print; next }
        name ~ /^docs\/.*\.(md|png|jpe?g|gif|webp|svg)$/ { next }
        name ~ /(^|\/)(readme|license|contributing|changelog|security|code_of_conduct)(\.md)?$/ { next }
        { print }
    '
}

# De securityreview is veruit de duurste. Hij heeft niets te zoeken in styling, afbeeldingen en
# de puntenlogica, die geen invoer van buiten ziet. De rest van crates/domain telt wel mee: daar
# zit straks wat spelers insturen en tot wanneer dat mag.
# Wat we niet kennen telt ook mee. Iets vergeten kost dan geld, geen lek.
harmless='\.(css|png|jpe?g|gif|webp|ico)$|^crates/domain/(tests/.*|src/rules/.*|src/score_calculator)\.rs$'

code=$(printf '%s\n' "$files" | without_docs)
risky=$(printf '%s\n' "$security_files" | without_docs | grep -vE "$harmless" || true)

# Alleen wat hieronder als nodig wordt genoemd, kan straks als gedaan worden gemarkeerd.
rm -f "$busy_file"-*

if [ -z "$code" ]; then
    echo "codereview: overslaan, er is geen nieuwe code"
else
    printf '%s\n' "$files" | sed 's/^/  /'
    printf 'codereview: medium %s --' "$code_range"
    printf " '%s'" "${paths[@]}"
    echo
    git rev-parse HEAD >"$busy_file-code"
fi

echo
if [ -z "$risky" ]; then
    echo "securityreview: overslaan, niets nieuws dat de beveiliging raakt"
else
    printf '%s\n' "$risky" | sed 's/^/  /'
    echo "securityreview: $security_range"
    git rev-parse HEAD >"$busy_file-security"
fi

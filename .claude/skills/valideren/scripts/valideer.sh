#!/usr/bin/env bash
# Draait dezelfde controles als .github/workflows/ci.yml in de huidige worktree.
# Houd de commando's hieronder gelijk aan die workflow.
# Slaagt alles op een schone werkmap, dan wordt de commit als gevalideerd gemarkeerd.
set -uo pipefail

root=$(git rev-parse --show-toplevel) || exit 1
cd "$root" || exit 1
logs=$(git rev-parse --absolute-git-dir)/validatie
stamp=$(git rev-parse --absolute-git-dir)/pitwall-gevalideerd
rm -f "$stamp"
mkdir -p "$logs"
failed=0

step() {
    local name=$1 dir=$2 start=$SECONDS
    shift 2
    if (cd "$dir" && "$@") >"$logs/$name.log" 2>&1; then
        printf 'OK    %-12s %ss\n' "$name" $((SECONDS - start))
        return 0
    else
        printf 'FOUT  %-12s %ss\n' "$name" $((SECONDS - start))
        tail -40 "$logs/$name.log" | sed 's/^/      /'
        echo "      volledige log: $logs/$name.log"
        failed=1
        return 1
    fi
}

database_ready() {
    local url=${DATABASE_URL:-}
    [ -n "$url" ] || url=$(sed -n 's/^DATABASE_URL=//p' web/.env 2>/dev/null | tail -1 | tr -d "\"'")
    if [ -z "$url" ]; then
        echo "Geen DATABASE_URL gevonden. Ontbreekt web/.env in deze worktree?"
        return 1
    fi
    command -v pg_isready >/dev/null || return 0
    pg_isready -q -d "$url" && return 0
    echo "Postgres is niet bereikbaar op $(printf '%s' "$url" | sed -E 's#^[a-z]+://([^@/]*@)?([^/?]+).*#\2#')."
    echo "De webtests zijn dus NIET gedraaid. Start Postgres en valideer opnieuw."
    return 1
}

# npm ci kost een paar seconden en haalt node_modules onder een draaiende Vite vandaan,
# dus alleen als de packages niet bij package.json en de lockfile passen. npm houdt zelf in
# node_modules/.package-lock.json bij wat er echt is geinstalleerd.
npm_hash() { cat web/package.json web/package-lock.json web/node_modules/.package-lock.json 2>/dev/null | git hash-object --stdin; }
npm_current() { [ "$(cat web/node_modules/.pitwall-hash 2>/dev/null)" = "$(npm_hash)" ]; }

rust_tests() { database_ready && cargo test --workspace --locked; }

echo "Valideren: $(git branch --show-current) ($(git rev-parse --short HEAD))"
step fmt . cargo fmt --all --check
step clippy . cargo clippy --workspace --all-targets --locked -- -D warnings
step test . rust_tests
npm_current || { step npm-ci web npm ci && npm_hash >web/node_modules/.pitwall-hash; }
step types web npm run types:check
step lint web npm run check
step build web npm run build

if [ $failed -ne 0 ]; then
    echo "RESULTAAT: niet geslaagd"
    exit 1
fi
if [ -n "$(git status --porcelain)" ]; then
    echo "RESULTAAT: geslaagd, maar er zijn wijzigingen die nog niet gecommit zijn. Niet gemarkeerd."
    exit 0
fi
git rev-parse HEAD >"$stamp"
echo "RESULTAAT: geslaagd, commit $(git rev-parse --short HEAD) is gevalideerd"

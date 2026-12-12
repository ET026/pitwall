#!/usr/bin/env bash
# Ruimt de worktree, lokale branch en databases van een gemerged ticket op.
# Weigert als er werk verloren zou gaan.
# Gebruik: opruimen.sh <ticketnummer>
set -euo pipefail

die() { echo "FOUT: $*" >&2; exit 1; }

nr=${1:-}
nr=${nr#\#}
case $nr in '' | *[!0-9]*) die "geef een ticketnummer" ;; esac

here=$(pwd -P)
main=$(git worktree list --porcelain | sed -n '1s/^worktree //p')
cd "$main"
branch=$(git for-each-ref --format='%(refname:short)' "refs/heads/*/$nr-*" | head -1)
[ -n "$branch" ] || die "geen lokale branch gevonden voor #$nr"
path=$(git worktree list --porcelain |
    awk -v b="branch refs/heads/$branch" '/^worktree /{p=substr($0,10)} $0==b{print p}')
[ "$path" != "$main" ] || die "$branch staat uitgecheckt in de hoofdmap"
case "$here/" in "$path"/*) die "je staat nog in deze worktree. Ga eerst naar $main" ;; esac

# Na een squash-merge herkent git de branch niet als gemerged. Daarom vergelijken we met
# de laatste commit van de PR: is die gelijk, dan staat al het werk op GitHub.
head=$(gh pr list --head "$branch" --state merged --limit 1 --json headRefOid --jq '.[0].headRefOid // ""' 2>/dev/null)
[ -n "$head" ] || die "er is geen gemergede PR voor $branch"
[ "$head" = "$(git rev-parse "$branch")" ] || die "$branch heeft commits die niet in de gemergede PR zitten"
if [ -n "$path" ]; then
    [ -z "$(git -C "$path" status --porcelain)" ] || die "er zijn wijzigingen in $path die niet gecommit zijn"
    url=$(sed -nE 's/^DATABASE_URL="?([^"]*)"?$/\1/p' "$path/web/.env" 2>/dev/null | tail -1)
    git worktree remove "$path"
    echo "worktree weg:  $path"

    # Alleen pitwall_<nr> en de testkopieën pitwall_<nr>_<n>, nooit andere databases.
    case ${url:-} in
        postgres*"/pitwall_$nr"*)
            server=$(printf '%s' "$url" | sed -E "s#/pitwall_$nr#/postgres#")
            if command -v psql >/dev/null && dbs=$(psql "$server" -XAtc "select datname from pg_database where datname ~ '^pitwall_${nr}(_[0-9]+)?\$'" 2>/dev/null); then
                for db in $dbs; do
                    psql "$server" -Xqc "drop database \"$db\"" && echo "database weg:  $db"
                done
            else
                echo "LET OP: Postgres is niet bereikbaar, databases pitwall_$nr en pitwall_${nr}_* zijn niet verwijderd"
            fi
            ;;
    esac
fi
git branch --quiet -D "$branch"
echo "branch weg:    $branch (lokaal)"

git fetch --quiet --prune origin
default=$(git symbolic-ref --short refs/remotes/origin/HEAD)
if [ "$(git branch --show-current)" = "${default#origin/}" ] && git merge --quiet --ff-only "$default" 2>/dev/null; then
    echo "bijgewerkt:    ${default#origin/} in $main"
fi

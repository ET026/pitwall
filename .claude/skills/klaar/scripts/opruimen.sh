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
git worktree prune
branch=$(git for-each-ref --format='%(refname:short)' "refs/heads/*/$nr-*")
[ -n "$branch" ] || die "geen lokale branch gevonden voor #$nr"
case $branch in *$'\n'*) die "er zijn meerdere lokale branches voor #$nr, en ze delen een database. Verwijder eerst wat er niet bij hoort:"$'\n'"$branch" ;; esac
# Leeg als de worktree al eerder is verwijderd.
path=$(git worktree list --porcelain |
    awk -v b="branch refs/heads/$branch" '/^worktree /{p=substr($0,10)} $0==b{print p}')
if [ -n "$path" ]; then
    [ "$path" != "$main" ] || die "$branch staat uitgecheckt in de hoofdmap"
    case "$here/" in "$path"/*) die "je staat nog in deze worktree. Ga eerst naar $main" ;; esac
    [ -z "$(git -C "$path" status --porcelain)" ] || die "er zijn wijzigingen in $path die niet gecommit zijn"
fi

# Na een squash-merge herkent git de branch niet als gemerged. Daarom kijken we of al het
# lokale werk in de laatste commit van de PR zit. De PR mag verder zijn dan de branch.
# Een fork kan dezelfde branchnaam hebben, dus die PR's tellen niet mee.
pr=$(gh pr list --head "$branch" --state merged --json number,isCrossRepository \
    --jq '[.[] | select(.isCrossRepository | not)][0].number // ""' 2>/dev/null)
[ -n "$pr" ] || die "er is geen gemergede PR voor $branch"
git fetch --quiet origin "pull/$pr/head" || die "PR #$pr kan niet worden opgehaald"
git merge-base --is-ancestor "$branch" FETCH_HEAD || die "$branch heeft commits die niet in PR #$pr zitten"

# Eerst de databases: lukt dat niet, dan bestaan de branch en worktree nog en kun je het
# opnieuw proberen. Alleen pitwall_<nr> en de testkopieën pitwall_<nr>_<n>, nooit andere.
env="$path/web/.env"
[ -n "$path" ] && [ -f "$env" ] || env="$main/web/.env"
url=$(sed -n 's/^DATABASE_URL=//p' "$env" 2>/dev/null | tail -1 | tr -d "\"'" || true)
case $url in
    postgres*)
        server=$(printf '%s' "$url" | sed -E 's#^(postgres(ql)?://[^/]+/)[^?]*#\1postgres#')
        if command -v psql >/dev/null && dbs=$(psql "$server" -XAtc "select datname from pg_database where datname ~ '^pitwall_${nr}(_[0-9]+)?\$'" 2>/dev/null); then
            for db in $dbs; do
                # force verbreekt verbindingen van een app of worker die nog draait.
                psql "$server" -Xqc "drop database \"$db\" with (force)" || die "database $db kan niet worden verwijderd"
                echo "database weg:  $db"
            done
        else
            echo "LET OP: Postgres is niet bereikbaar. Eventuele databases pitwall_$nr en pitwall_${nr}_* blijven staan."
        fi
        ;;
esac

if [ -n "$path" ]; then
    git worktree remove "$path"
    echo "worktree weg:  $path"
fi
git branch --quiet -D "$branch"
echo "branch weg:    $branch (lokaal)"

git fetch --quiet --prune origin
default=$(git symbolic-ref --short refs/remotes/origin/HEAD)
if [ "$(git branch --show-current)" = "${default#origin/}" ] && git merge --quiet --ff-only "$default" 2>/dev/null; then
    echo "bijgewerkt:    ${default#origin/} in $main"
fi

#!/usr/bin/env bash
# Maakt per ticket een eigen worktree met branch, .env, poort en database.
# Bestaat de worktree al, dan worden alleen de gegevens getoond.
# Gebruik: start.sh <ticketnummer> [<ticketnummer> ...]
set -euo pipefail

die() { echo "FOUT: $*" >&2; exit 1; }

# Kloon op bestandssysteemniveau (APFS, btrfs): snel en bijna geen extra schijfruimte.
clone() {
    rm -rf "$2"
    cp -cRp "$1" "$2" 2>/dev/null && return
    rm -rf "$2"
    cp -Rp --reflink=auto "$1" "$2"
}

start() {
    local nr=$1 title state url labels type slug branch remote path port db deps dep

    title=$(gh issue view "$nr" --json title --jq .title 2>/dev/null) || die "ticket #$nr niet gevonden"
    state=$(gh issue view "$nr" --json state --jq .state 2>/dev/null)
    url=$(gh issue view "$nr" --json url --jq .url 2>/dev/null)
    labels=$(gh issue view "$nr" --json labels --jq '[.labels[].name] | join(",")' 2>/dev/null)
    case $url in */pull/*) die "#$nr is een pull request, geen ticket" ;; esac

    port=$((8000 + nr))
    db="pitwall_$nr"
    branch=$(git for-each-ref --format='%(refname:short)' "refs/heads/*/$nr-*" | head -1)
    path=""
    if [ -n "$branch" ]; then
        path=$(git worktree list --porcelain |
            awk -v b="branch refs/heads/$branch" '/^worktree /{p=substr($0,10)} $0==b{print p}')
    fi

    if [ -n "$path" ] && [ -f "$(marker "$path")" ]; then
        echo "== #$nr bestaat al"
    elif [ -n "$path" ]; then
        echo "De vorige voorbereiding van #$nr is niet afgemaakt. Ik doe die opnieuw." >&2
        prepare "$path" "$port" "$db"
        echo "== #$nr hersteld"
    else
        [ "$state" = OPEN ] || die "ticket #$nr is gesloten"
        # Werk dat alleen op GitHub staat, bijvoorbeeld vanaf een andere computer.
        remote=$(git for-each-ref --format='%(refname:short)' "refs/remotes/origin/*/$nr-*" | head -1)
        if [ -z "$branch" ] && [ -n "$remote" ]; then
            branch=${remote#origin/}
            path="$main/.claude/worktrees/${branch#*/}"
            git worktree add --quiet --track -b "$branch" "$path" "$remote"
        elif [ -z "$branch" ]; then
            case ",$labels," in
                *,bug,*) type=fix ;;
                *,decision,* | *,documentation,*) type=docs ;;
                *) type=feat ;;
            esac
            slug=$(printf '%s' "$title" | LC_ALL=C tr '[:upper:]' '[:lower:]' |
                LC_ALL=C sed -E 's/[^a-z0-9]+/-/g; s/^-+//; s/-+$//')
            # Afkappen op een heel woord.
            [ ${#slug} -le 40 ] || slug=$(printf '%s' "$slug" | cut -c1-41 | sed 's/-[^-]*$//')
            branch="$type/$nr-$slug"
            path="$main/.claude/worktrees/$nr-$slug"
            git worktree add --quiet --no-track -b "$branch" "$path" "$base"
        else
            path="$main/.claude/worktrees/${branch#*/}"
            git worktree add --quiet "$path" "$branch"
        fi
        prepare "$path" "$port" "$db"
        echo "== #$nr aangemaakt"
    fi

    echo "titel:     $title"
    echo "ticket:    $url"
    echo "labels:    $labels"
    echo "branch:    $branch"
    echo "worktree:  $path"
    echo "app:       http://localhost:$port"
    echo "database:  $db (maken of bijwerken: cd web && cargo run -- migrate --force)"
    deps=$(gh issue view "$nr" --json body --jq .body 2>/dev/null | grep -E '^Depends on ' | grep -oE '#[0-9]+' | tr -d '#' || true)
    for dep in $deps; do
        gh issue view "$dep" --json number,title,state \
            --jq 'select(.state == "OPEN") | "wacht op:  #\(.number) \(.title)"' 2>/dev/null
    done
    echo
}

# Staat in de git-map van de worktree zodra de voorbereiding helemaal gelukt is.
marker() { echo "$(git -C "$1" rev-parse --absolute-git-dir)/pitwall-voorbereid"; }

prepare() {
    local path=$1 port=$2 db=$3 env="$main/web/.env"

    # .env staat niet in git, dus een nieuwe worktree heeft er geen.
    if [ ! -f "$env" ]; then
        env="$main/web/.env.example"
        echo "LET OP: web/.env ontbreekt in $main. Ik gebruik .env.example, dus APP_KEY is leeg." >&2
    fi
    (
        umask 077
        sed -E -e '/^SERVER_PORT=/d' \
            -e "s#^APP_URL=.*#APP_URL=http://localhost:$port#" \
            -e '/^SESSION_COOKIE=/d' \
            -e "s#^(DATABASE_URL=[\"']?postgres(ql)?://[^/]+/)[^?\"']*#\1$db#" "$env" >"$path/web/.env"
        # Browsers delen cookies tussen poorten, dus zonder eigen naam loggen apps elkaar uit.
        printf '\n# Alleen voor deze worktree\nSERVER_PORT=%s\nSESSION_COOKIE=%s_session\n' "$port" "$db" >>"$path/web/.env"
    )
    # Anders zou een migrate:fresh hier de database van de hoofdmap wissen.
    grep -qE "^DATABASE_URL=.*/$db([?\"']|\$)" "$path/web/.env" ||
        die "DATABASE_URL in $env heeft een vorm die ik niet kan aanpassen"

    if [ -d "$main/target" ]; then
        clone "$main/target" "$path/target"
        # Onze eigen crates bakken hun pad in (CARGO_MANIFEST_DIR). Zonder dit zou een test
        # in de worktree de .env van de hoofdmap kunnen lezen.
        (cd "$path" && cargo clean --quiet --workspace)
    fi
    if [ -d "$main/web/node_modules" ] && cmp -s "$main/web/package-lock.json" "$path/web/package-lock.json"; then
        clone "$main/web/node_modules" "$path/web/node_modules"
    else
        (cd "$path/web" && npm ci --silent)
    fi
    touch "$(marker "$path")"
}

[ $# -gt 0 ] || die "geef minstens één ticketnummer"
for nr in "$@"; do
    case ${nr#\#} in '' | *[!0-9]*) die "'$nr' is geen ticketnummer" ;; esac
done

main=$(git worktree list --porcelain | sed -n '1s/^worktree //p')
cd "$main"
git fetch --quiet --prune origin
git worktree prune
base=$(git symbolic-ref --short refs/remotes/origin/HEAD)

for nr in "$@"; do start "${nr#\#}"; done

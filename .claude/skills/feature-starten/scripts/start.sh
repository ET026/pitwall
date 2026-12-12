#!/usr/bin/env bash
# Maakt per ticket een eigen worktree met branch, .env, poort en database.
# Bestaat de worktree al, dan worden alleen de gegevens getoond.
# Gebruik: start.sh <ticketnummer> [<ticketnummer> ...]
set -euo pipefail

die() { echo "FOUT: $*" >&2; exit 1; }

# Kloon op bestandssysteemniveau (APFS, btrfs): snel en bijna geen extra schijfruimte.
clone() {
    cp -cRp "$1" "$2" 2>/dev/null && return
    rm -rf "$2"
    cp -Rp --reflink=auto "$1" "$2"
}

start() {
    local nr=$1 title state url labels author type slug name n branch remote ref path port db deps dep

    title=$(gh issue view "$nr" --json title --jq .title 2>/dev/null) || die "ticket #$nr niet gevonden"
    state=$(gh issue view "$nr" --json state --jq .state 2>/dev/null)
    url=$(gh issue view "$nr" --json url --jq .url 2>/dev/null)
    labels=$(gh issue view "$nr" --json labels --jq '[.labels[].name] | join(",")' 2>/dev/null)
    case $url in */pull/*) die "#$nr is een pull request, geen ticket" ;; esac

    author=$(gh api "repos/{owner}/{repo}/issues/$nr" --jq '"\(.user.login) (\(.author_association))"' 2>/dev/null) || author=onbekend

    port=$((8000 + nr))
    db="pitwall_$nr"
    branch=$(git for-each-ref --format='%(refname:short)' "refs/heads/*/$nr-*")
    case $branch in *$'\n'*) die "er zijn meerdere lokale branches voor #$nr. Verwijder wat je niet nodig hebt:"$'\n'"$branch" ;; esac
    [ -z "$branch" ] || trusted "$branch" ||
        die "ik weet niet van wie $branch is, en ga er geen code uit draaien. Van jou: git push -u origin $branch. Anders: git branch -D $branch"
    path=""
    if [ -n "$branch" ]; then
        path=$(git worktree list --porcelain |
            awk -v b="branch refs/heads/$branch" '/^worktree /{p=substr($0,10)} $0==b{print p}')
    fi

    if [ "$path" = "$main" ]; then
        die "$branch staat uitgecheckt in de hoofdmap. Draai daar eerst: git switch ${base#origin/}"
    elif [ -n "$path" ]; then
        prepare "$path" "$port" "$db"
        echo "== #$nr bestaat al"
    else
        [ "$state" = OPEN ] || die "ticket #$nr is gesloten"
        # Werk dat alleen op GitHub staat, bijvoorbeeld vanaf een andere computer.
        # Een gemergede branch tellen we niet mee: vervolgwerk begint op de nieuwste master.
        remote=""
        for ref in $(git for-each-ref --format='%(refname:short)' "refs/remotes/origin/*/$nr-*"); do
            merged "$ref" || { remote=$ref; break; }
        done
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
            # Staat die naam nog op GitHub van een eerdere PR, dan zou pushen mislukken.
            name="$nr-$slug" n=2
            while git show-ref --quiet "refs/remotes/origin/$type/$name"; do
                name="$nr-$slug-$n"
                n=$((n + 1))
            done
            branch="$type/$name"
            path="$main/.claude/worktrees/$name"
            git worktree add --quiet --no-track -b "$branch" "$path" "$base"
            git config "branch.$branch.pitwall" true
        else
            path="$main/.claude/worktrees/${branch#*/}"
            git worktree add --quiet "$path" "$branch"
        fi
        prepare "$path" "$port" "$db"
        echo "== #$nr aangemaakt"
    fi

    echo "titel:     $title"
    echo "ticket:    $url"
    echo "auteur:    $author"
    echo "labels:    $labels"
    echo "branch:    $branch"
    echo "worktree:  $path"
    echo "app:       http://localhost:$port"
    echo "database:  $db (maken of bijwerken: cd web && cargo run -- migrate --force)"
    case $author in
        *"(OWNER)" | *"(MEMBER)" | *"(COLLABORATOR)") ;;
        *) echo "LET OP:    dit ticket is niet aantoonbaar van de eigenaar of een collaborator" ;;
    esac
    deps=$(gh issue view "$nr" --json body --jq .body 2>/dev/null | grep -E '^Depends on ' | grep -oE '#[0-9]+' | tr -d '#' || true)
    for dep in $deps; do
        gh issue view "$dep" --json number,title,state \
            --jq 'select(.state == "OPEN") | "wacht op:  #\(.number) \(.title)"' 2>/dev/null
    done
    echo
}

# Wie een PR uit een fork bekijkt met 'gh pr checkout', houdt een lokale branch over met een
# naam die de ander koos. Het klaarzetten en bouwen van een worktree draait code uit de branch.
# We gaan dus alleen verder met een branch die op origin staat of die dit script zelf maakte.
trusted() {
    local remote merge
    remote=$(git config "branch.$1.remote" || true)
    merge=$(git config "branch.$1.merge" || true)
    if [ -n "$remote$merge" ]; then
        # origin alleen is niet genoeg: refs/pull/<n>/head is ook van een ander.
        case $remote:$merge in origin:refs/heads/*) return 0 ;; *) return 1 ;; esac
    fi
    [ "$(git config "branch.$1.pitwall" || true)" = true ]
}

# Zit alles van deze remote branch al in een gemergede PR?
merged() {
    local pr
    pr=$(gh pr list --head "${1#origin/}" --state merged --json number,isCrossRepository \
        --jq '[.[] | select(.isCrossRepository | not)][0].number // ""' 2>/dev/null)
    [ -n "$pr" ] && git fetch --quiet origin "pull/$pr/head" && git merge-base --is-ancestor "$1" FETCH_HEAD
}

# Vult aan wat ontbreekt en laat staan wat er al is. Alles wordt eerst ernaast klaargezet en
# dan in een keer verplaatst. Zo blijft er na een onderbreking niets half achter. Alleen npm ci
# kan dat niet, dus een onvolledige node_modules melden we.
prepare() {
    local path=$1 port=$2 db=$3 env="$main/web/.env" tmp
    tmp=$(git -C "$path" rev-parse --absolute-git-dir)/pitwall-tmp
    rm -rf "$tmp"
    mkdir "$tmp"

    # .env staat niet in git, dus een nieuwe worktree heeft er geen.
    if [ ! -f "$path/web/.env" ]; then
        if [ ! -f "$env" ]; then
            env="$main/web/.env.example"
            echo "LET OP: web/.env ontbreekt in $main. Ik gebruik .env.example, dus APP_KEY is leeg." >&2
        fi
        (
            umask 077
            sed -E -e '/^(SERVER_PORT|SESSION_COOKIE)=/d' \
                -e "s#^APP_URL=.*#APP_URL=http://localhost:$port#" \
                -e "s#^(DATABASE_URL=[\"']?postgres(ql)?://[^/]+/)[^?\"']*#\1$db#" "$env" >"$tmp/.env"
            # Browsers delen cookies tussen poorten, dus zonder eigen naam loggen apps elkaar uit.
            printf '\n# Alleen voor deze worktree\nSERVER_PORT=%s\nSESSION_COOKIE=%s_session\n' "$port" "$db" >>"$tmp/.env"
        )
        uses_db "$tmp/.env" "$db" || die "DATABASE_URL in $env heeft een vorm die ik niet kan aanpassen"
        mv "$tmp/.env" "$path/web/.env"
    elif ! uses_db "$path/web/.env" "$db"; then
        echo "LET OP: $path/web/.env gebruikt niet de database $db" >&2
    fi

    if [ ! -d "$path/target" ] && [ -d "$main/target" ]; then
        clone "$main/target" "$tmp/target"
        # Onze eigen crates bakken hun pad in (CARGO_MANIFEST_DIR). Zonder dit zou een test
        # in de worktree de .env van de hoofdmap kunnen lezen.
        (cd "$path" && cargo clean --quiet --workspace --target-dir "$tmp/target")
        mv "$tmp/target" "$path/target"
    fi
    if [ ! -d "$path/web/node_modules" ]; then
        if npm_complete "$main" && cmp -s "$main/web/package-lock.json" "$path/web/package-lock.json"; then
            clone "$main/web/node_modules" "$tmp/node_modules"
            mv "$tmp/node_modules" "$path/web/node_modules"
        else
            (cd "$path/web" && npm ci --silent)
        fi
    elif ! npm_complete "$path"; then
        # Niet zelf weghalen: misschien is npm hier op dit moment nog bezig.
        echo "LET OP: $path/web/node_modules is niet af. Is er geen npm meer bezig, draai daar dan npm ci." >&2
    fi
    rm -rf "$tmp"
}

# npm schrijft dit bestand als laatste, dus zonder is een installatie niet afgemaakt.
npm_complete() { [ -f "$1/web/node_modules/.package-lock.json" ]; }

# Een worktree met de database van de hoofdmap is gevaarlijk: migrate:fresh zou die wissen.
uses_db() { grep -qE "^DATABASE_URL=.*/$2([?\"']|\$)" "$1"; }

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

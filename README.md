# Pitwall

A self-hostable, open source prediction league for motorsport. Friends create a private league, predict race results and get points based on scoring rules the league admin configures.

> Unofficial. Not affiliated with Formula 1, the FIA or any team.

Race data comes from [OpenF1](https://openf1.org) (non-commercial use). Every install fetches its own data; nothing is bundled in this repo.

## Structure

| Path | What |
| --- | --- |
| `crates/domain` | Pure scoring logic: predictions, results, rules, leaderboards. No framework, no database. |
| `web` | The Laravel Rust web app. Depends on `crates/domain`. |
| `docs/adr` | Architecture Decision Records. |

## Run your own Pitwall

You need [Docker](https://docs.docker.com/get-docker/) with Compose, on amd64 or arm64, such as a Raspberry Pi with a 64-bit OS.

```sh
git clone https://github.com/ET026/pitwall.git
cd pitwall
cp .env.example .env
```

Fill in `APP_KEY` and `DB_PASSWORD` in `.env`; the file explains how. Then:

```sh
docker compose up --detach
```

The first start builds Pitwall from source, which takes a while (longer on a Pi). Pitwall then runs on <http://localhost:8000>, and starts again whenever Docker does.

Anyone who can open your Pitwall can register. Once everyone has an account, set `REGISTRATION_OPEN=false` in `.env` and run `docker compose up --detach` again to close registration.

To upgrade, run `git pull` and `docker compose up --detach --build`. The database is kept in a Docker volume and survives restarts and upgrades. `docker compose down --volumes` deletes it.

## Run the tests

```sh
cargo test --workspace
```

## Dependencies

Dependabot proposes updates once a week. CI checks every Rust and npm dependency for known vulnerabilities, and fails on a license that does not fit an MIT project. The allowed licenses are in `deny.toml`. To run the checks yourself:

```sh
cargo install --locked cargo-deny   # once
cargo deny check advisories licenses
node .github/scripts/npm-licenses.mjs
(cd web && npm audit)
```

## Status

Learning project, work in progress. First version planned before the 2027 season starts.

## License

MIT

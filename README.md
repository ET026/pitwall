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

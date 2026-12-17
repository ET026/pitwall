# ADR-005: How the leaderboard ranks players

- Status: Accepted
- Date: 2026-12-13

## Context

A league ranks its players over a season by adding up their points per race (ADR-001). Two things were open:

- Players can end on the same total.
- Players can join a league halfway through the season. One prediction counts for all leagues of a player (ADR-004), so someone who joins a second league already has predictions for the races before that.

## Decision

### A tie is a shared position

Players with the same total share a position. The next position skips the shared places: 1, 2, 2, 4. There is no tiebreak.

### A weekend counts from the first lock as a member

A race weekend counts for a player in a league if they were a member when that weekend locked at the start of FP1 (ADR-002). Joining at the moment of the lock or later is too late for that weekend. Weekends before that give 0 points in that league, also when the player predicted them for another league.

The sprint and the main race of a weekend lock together, so they always count together.

## Alternatives considered

- **Most correct winners breaks a tie.** Rejected because a league can turn `correct_winner` off or give it negative points. Then nobody has a winner hit, or more hits is worse.
- **Most races won in the league breaks a tie, as in F1.** Rejected for v0.1 because it needs its own rule for a race where two players scored the same. The leaderboard is calculated from stored breakdowns, so a tiebreak can be added later without changing what is stored.
- **Every race of the season counts, also from before joining.** Rejected for two reasons:
  - A player who did well in another league would lead from the moment they join.
  - A league created halfway through the season had no prices when the earlier weekends locked. Its admin would choose prices while already knowing those results, which is what ADR-001 prevents.

## Consequences

- A league created halfway through the season starts at the first weekend that locks after it was created, because nobody was a member before.
- We store when a player joined a league. Scoring a race (#40) only scores the players who were a member at the lock, so the leaderboard can add up every stored breakdown of a league.
- A player who joins late can't make up for the weekends they missed.
- Still open: whether a former member stays on the leaderboard (#29).

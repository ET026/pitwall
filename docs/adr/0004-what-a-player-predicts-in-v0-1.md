# ADR-004: What a player predicts in v0.1

- Status: Accepted
- Date: 2026-12-12

## Context

ADR-001 describes how scoring works, but not which rules exist. The list of rules decides what a player fills in, what we import and what we store. Two of the open points in ADR-001 depend on it: which guesses a prediction holds, and how it grows when a new rule needs a new guess.

## Decision

### Five rules

| Identifier | One hit for |
| --- | --- |
| `correct_winner` | the predicted winner won |
| `top_three_exact` | each predicted driver who finished in exactly that position |
| `top_three_wrong_position` | each predicted driver who finished in the top 3, but in another position |
| `fastest_in_qualifying` | the predicted driver was fastest in qualifying |
| `fastest_lap` | the predicted driver set the fastest lap of the race |

- **A correct winner hits twice**, for `correct_winner` and for `top_three_exact`. Rules stay independent of each other, and a league that doesn't want this turns one of them off.
- **"Pole" means fastest in qualifying**, so first in the qualifying classification. Grid penalties don't count, because they often become known after the lock. Officially, pole goes to the driver who starts first, so the app says "fastest in qualifying" and not "pole".

### A sprint is a race of its own

A sprint has its own prediction, result and breakdown. The player predicts only a top 3 for a sprint, so only the first three rules apply. A league sets separate prices for sprints, and can turn them off completely.

### One prediction for all leagues

A player makes one prediction per race. Every league they are in scores that same prediction with its own prices.

### A prediction is a struct with a field per guess

The top 3 is required and can't contain the same driver twice. Every other guess is optional. An empty guess never gives a hit, also not when the actual answer is unknown.

A new rule that needs a new guess adds an optional field. Predictions that were stored before have no value there, so they stay valid and don't hit.

## Alternatives considered

- **`top_three_exact` skips the winner.** Rejected because a league that turns `correct_winner` off would then give nothing for a correct first place.
- **Pole is the first place on the starting grid.** Rejected because players would have to predict grid penalties.
- **No sprints in v0.1.** This would have been less work, as every weekend would have one race. Rejected because the first weekend of 2027 is a sprint weekend.
- **Sprints use the same prices as the main race, or half of them.** Rejected because a league could not turn sprints off. Half of an odd price would also need rounding.
- **One prediction per league.** Rejected because players would fill in the same thing twice and forget one. It is also hard to undo once predictions are stored per league.
- **A list of question and answer pairs.** Rejected because a wrong combination only shows up at runtime, and v0.1 has only three kinds of guesses.

## Consequences

- A player makes 5 picks for a normal weekend and 8 for a sprint weekend.
- The import needs a result for the sprint as well, and the qualifying classification instead of the starting grid.
- OpenF1 has no field for the fastest lap. We have to derive it from the lap times.
- A player who is in two leagues can't play it safe in one and take risks in the other.
- Still open: whether races from before a player joined a league count there. The prediction already exists, so this needs a rule. It belongs with the leaderboard (#19).

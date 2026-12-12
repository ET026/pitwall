# ADR-001: A rule judges, the league prices, the calculator combines

- Status: Accepted
- Date: 2026-12-09

## Context

Scoring uses a fixed catalog of rule types written in code. A league admin turns rules on or off and sets the points per rule, which can be positive or negative.

One install can host several leagues. League A can give +10 for "correct winner" while league B gives +5 and turns off "fastest lap". Both leagues score the same race with the same kind of predictions.

We also need to:

- explain a score ("why did I get 23 points for Monza?")
- handle changes after a race has been scored: the admin changing points, or a penalty changing the result

## Decision

The work is split into three responsibilities:

1. **Rule** judges. `evaluate(prediction, result)` returns a list of hits, meaning which guesses matched. Example: for "driver in top 3, wrong position", a prediction of VER, NOR, LEC against a result of NOR, LEC, VER gives 3 hits. A rule knows nothing about points.
2. **LeagueScoringSettings** prices. For each rule it stores whether the rule is enabled and how many points one hit is worth. The league owns this.
3. **ScoreCalculator** combines. For each enabled rule it gets the hits, multiplies them by the price, adds everything up and returns a breakdown. It does not know about the UI, the database, or how rules judge.

The breakdown is stored per user per race: who, which rule, which hits, and how many points.

## Alternatives considered

- **The rule knows its own points** (`CorrectWinner::new(10)`). Rejected for three reasons:
  - A rule instance would have to be created per league.
  - A failing test could mean either the judging logic is wrong or the points were passed in wrong.
  - Repricing a race would mean running the rules again.
- **The rule returns a bool.** Rejected because it can't express more than one hit, as in "top 3, wrong position" hitting 3 times.

## Consequences

- Adding a rule changes zero lines in ScoreCalculator.
  - Still open: where the catalog of rules is registered (question 4).
  - Still open: a new rule can need new prediction fields, such as a pole sitter guess (question 2).
- Rules can be unit tested without any points.
- **Price change** (admin changes +10 to +15): repricing the stored hits is enough. The rules don't run again.
- **Fact change** (a penalty changes the result): the rules must run again on the corrected result.
- **Retroactive policy for v1:** TODO, decide one fixed behavior:
  - [ ] Price changes apply to all past races in the season
  - [ ] Price changes apply only to races that haven't been scored yet

  Reason: ...
- Later, not in v1: jokers, combo multiplier, double points races. These should fit into ScoreCalculator plus new data, without touching the rules. If adding them requires changing a rule, revisit this ADR.

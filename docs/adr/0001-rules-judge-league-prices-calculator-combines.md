# ADR-001: A rule judges, the league prices, the calculator combines

- Status: Accepted
- Date: 2026-12-09

## Context

Scoring uses a fixed catalog of rule types written in code. A league admin turns rules on or off and sets the points per rule, which can be positive or negative.

One install can host several leagues. League A can give +10 for "correct winner" while league B gives +5 and turns off "fastest lap". Both leagues score the same race with the same kind of predictions.

We also need to:

- explain a score ("why did I get 23 points for Monza?")
- handle changes: the admin changing points during the season, or a penalty changing the result of a race that was already scored

## Decision

The work is split into three responsibilities:

1. **Rule** judges. `evaluate(prediction, result)` returns a list of hits, meaning which guesses matched. Example: for "driver in top 3, wrong position", a prediction of VER, NOR, LEC against a result of NOR, LEC, VER gives 3 hits. A rule knows nothing about points.
2. **LeagueScoringSettings** prices. For each rule it stores whether the rule is enabled and how many points one hit is worth. The league owns this.
3. **ScoreCalculator** combines. For each enabled rule it gets the hits, multiplies them by the price, adds everything up and returns a breakdown. It does not know about the UI, the database, or how rules judge.

The breakdown is stored per user per race: who, which rule, which hits, and how many points.

### The catalog of rules is an enum

`Rule` is an enum with one variant per rule. Each rule has a stable identifier, such as `correct_winner`, which is what the database stores. Renaming a variant in code must not change its identifier.

### Prices lock together with the predictions

A league's prices for a race weekend lock at the start of FP1, the same moment as the predictions (ADR-002). A change after that counts from the next weekend.

Reason: admins usually play in their own league. Between qualifying and the race, an admin already knows whether their qualifying guess was right. Raising the price of that rule at that moment would decide the league.

## Alternatives considered

- **The rule knows its own points** (`CorrectWinner::new(10)`). Rejected for three reasons:
  - A rule instance would have to be created per league.
  - A failing test could mean either the judging logic is wrong or the points were passed in wrong.
  - Repricing a race would mean running the rules again.
- **The rule returns a bool.** Rejected because it can't express more than one hit, as in "top 3, wrong position" hitting 3 times.
- **A `Rule` trait with a list of trait objects.** Rejected because a rule that is missing from the list fails silently. Rules have no data of their own and live in our code anyway, so an enum loses nothing, and the compiler points out every place that has to handle a new rule.
- **Price changes apply to every race of the season.** Rejected because an admin could change the standings after the fact.
- **Price changes apply to races that haven't been scored yet.** Rejected because it leaves the gap between qualifying and the race open.

## Consequences

- Adding a rule changes zero lines in ScoreCalculator. It can need a new prediction field, see ADR-004.
- Rules can be unit tested without any points.
- **Price change** (admin changes +10 to +15): never touches a weekend that is already locked, so a scored race is never repriced.
- **Fact change** (a penalty changes the result): the rules run again on the corrected result, with the prices that applied when that weekend locked.
- For every race we must be able to find the prices that applied at the lock. Overwriting the settings of a league is therefore not enough.
- A rule that is turned on before FP1 applies to that weekend. Players who already predicted can still add the missing guess until the lock. Without a guess there is no hit.
- Later, not in v1: jokers, combo multiplier, double points races. These should fit into ScoreCalculator plus new data, without touching the rules. If adding them requires changing a rule, revisit this ADR.

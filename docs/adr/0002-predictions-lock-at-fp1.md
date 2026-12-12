# ADR-002: Predictions lock at the start of FP1

- Status: Accepted (replaces the original plan "lock at lights out")
- Date: 2026-12-09

## Context

The original plan locked predictions at lights out of the race. Free practice and qualifying give a lot of information about car pace and grid position. Players who predict late would have an advantage over players who predicted early.

## Decision

All predictions for a race weekend lock at the start of FP1, the first session of the weekend. After the lock, predictions can't be created or changed.

## Alternatives considered

- **Lock at lights out.** Rejected because practice and qualifying results give late players an advantage.
- **Lock at the start of qualifying.** Rejected because practice data is still available by then.

## Consequences

- One deadline per weekend is simple to explain and to enforce.
- A sprint weekend has two races (ADR-004). The predictions for both lock at the start of FP1.
- The prices of a league lock at the same moment (ADR-001).
- The lock time depends on the session schedule from external data. Open questions for Phase 3:
  - What happens if OpenF1 has the wrong time?
  - What happens if FP1 is delayed or cancelled? Do we lock at the scheduled time or the actual time?
- Hardcoding the 2027 calendar would break the decision "nothing is bundled in the repo". If we want that fallback, it needs its own ADR.
- Reminders (Phase 4) must be sent before FP1, not before the race.
- Still open: when predictions for a weekend open.
- Later: jokers would use the same deadline, so there is only one lock moment to reason about.

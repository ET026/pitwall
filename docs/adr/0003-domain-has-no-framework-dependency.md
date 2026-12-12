# ADR-003: The domain crate does not depend on the web framework

- Status: Proposed
- Date: 2026-12-12

## Context

TODO (Erenay): Laravel Rust has been in public beta since 1 December 2026. Phase 1 is pure logic with unit tests.

## Decision

`crates/domain` has no dependency on Laravel Rust, a database or an async runtime. The web app depends on the domain, never the other way around.

## Alternatives considered

TODO (Erenay)

## Consequences

TODO (Erenay): why is this worth it, and what does it cost?

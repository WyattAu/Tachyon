# PATTERN_ADOPTION: Tachyon

Relationship to the WyattAu pattern canon
(`github.com/WyattAu/pattern-standards`), validated by
`scripts/adoption-check.py` per `references/adoption-format.md`.

Tachyon is a Rust knowledge-management platform (axum server, WASM
frontend, desktop client) under tachyon/crates. Shared domain types and
identifiers live in a core crate; the server crate is the HTTP shell
around them.

| Pattern | Status | Evidence |
|---|---|---|
| T13 | adopted | tachyon/crates/core/src/lib.rs:3 (core crate: shared types, identifiers, utilities) separated from the server shell in tachyon/crates/server/src/audit.rs and siblings |

Domain hints checked against code and rejected: T27 (collaboration state
is yrs CRDT updates applied per row, tachyon/crates/server/src/crdt.rs:101,
not a double-entry ledger), P51 (no circuit breaker in the tree; the only
grep hit is CLI test seed data), P83 (security audit logging exists as
plain DB inserts at tachyon/crates/server/src/audit.rs:1 with no hash
chain; the pattern is relevant but unadopted and unscheduled, so no row is
claimed for it).

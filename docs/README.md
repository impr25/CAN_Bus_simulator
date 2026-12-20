# `docs/` — Shared Reference Documentation

## Purpose
Central place for cross-crate specifications that both `host-sim` and `firmware` must agree on, since the two crates intentionally share no Rust library code.

## Concepts Learned
- Interface-first design: documenting the wire protocol and hardware pinout before writing code.
- Separating shared documentation from crate-specific implementation docs.

## Files & Responsibilities
- [protocol.md](protocol.md) — Complete ASCII SLCAN + periodic-scheduler serial wire protocol specification.
- [hardware-wiring.md](hardware-wiring.md) — BBC micro:bit v2 pinout, 3.3 V safety guide, future BOM, and real-ECU checklist.

## Data Flow
Both `host-sim/src/protocol/` and `firmware/src/protocol/` implement the contract defined in `protocol.md`. Future hardware drivers in `firmware/src/can/` follow `hardware-wiring.md`.

## How to Run / Test
No build step—cross-check protocol changes here whenever updating either crate's parser or formatter.

## Common Pitfalls / Notes
- Update `protocol.md` **before** changing any serial command syntax in code so both crates stay in sync.

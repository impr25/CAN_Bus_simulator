# `host-sim/src/engine/` — Signal Modifier Engine

## Purpose
Evaluates active signal overrides over time (static values, temporary holds/pulses, periodic toggles, linear ramps/sweeps, and multi-signal scenarios) and emits only changed messages.

## Concepts Learned
- Modeling state machines cleanly with Rust `enum` variants.
- Deterministic time-based testing (passing `elapsed` / `now` explicitly instead of calling `std::thread::sleep` inside unit tests).
- Delta encoding to avoid spamming USB serial when a signal value hasn't changed.

## Files & Responsibilities
- `mod.rs` — Planned `SignalModifier` enum, tick evaluator, revert logic, and multi-signal scenario runner.

## Data Flow
Receives modifier commands from `app` and periodic tick timestamps; produces updated `(message_id, signal_values)` deltas for `dbc` to re-encode and transmit as `P:<ms>:<frame>\r`.

## How to Run / Test
```powershell
cd host-sim
cargo test engine
```

## Common Pitfalls / Notes
- Define clear precedence rules when two modifiers target the same signal (e.g., newest override replaces old, temporary hold reverts to underlying base value when expired).
- Clamp computed ramp values to the signal's DBC `[min, max]` range to avoid encoding overflow.

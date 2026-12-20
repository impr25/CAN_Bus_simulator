# `host-sim/src/app/` — Application State & Event Loop

## Purpose
Coordinates the simulator's central state, startup wizard transitions, keyboard/tick/transport events, and graceful shutdown (`K\r`, `C\r`).

## Concepts Learned
- Elm-style / TEA architecture in Rust (`Event` → `update(&mut state, event)` → `render(state)`).
- Keeping side effects at the boundary while keeping state transitions easy to reason about and test.

## Files & Responsibilities
- `mod.rs` — Planned top-level `App` struct, startup mode vs running mode, and event loop.

## Data Flow
Receives terminal key events, periodic simulation tick events, and decoded RX/ACK events from `transport`. Calls `engine`, `dbc`, and `protocol` to send updates, then hands read-only state to `ui`.

## How to Run / Test
```powershell
cd host-sim
cargo test app
```

## Common Pitfalls / Notes
- Never perform blocking serial reads directly on the UI thread; read events from a channel with a bounded timeout so rendering stays responsive.

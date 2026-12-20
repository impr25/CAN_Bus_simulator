# `host-sim/src/ui/` — Terminal User Interface (`ratatui`)

## Purpose
Renders the interactive full-screen TUI: startup wizard (`.dbc` picker, serial port selector, defaults editor), live message/signal table, modifier editor popup, bus status bar, and decoded TX/RX log pane.

## Concepts Learned
- Immediate-mode terminal UI rendering with `ratatui` layout constraints.
- Safe raw-mode / alternate-screen lifecycle management with `crossterm`.
- Separating rendering (pure view function over `&App`) from state mutation.

## Files & Responsibilities
- `mod.rs` — Planned layout composition, startup screens, signal table, editor modal, and keybinding help bar.

## Data Flow
Reads immutable snapshots of `app` state and draws directly to the terminal buffer; emits no serial I/O directly.

## How to Run / Test
```powershell
cd host-sim
cargo run -- --dbc ..\samples\demo_powertrain.dbc --virtual
```

## Common Pitfalls / Notes
- Keep terminal minimum-size fallbacks clean so narrow windows don't panic or clip key controls.
- Use clear visual badges for active modifiers (e.g., `HOLD 3.2s`, `TOGGLE 200ms`, `RAMP ↑`).

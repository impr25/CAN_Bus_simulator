# `host-sim/` — AI Agent Guide (Laptop Simulator & TUI)

## 1. Crate Identity & Scope
- **Role:** Desktop `std` Rust simulator and full-screen `ratatui` TUI that loads `.dbc` files, edits defaults/presets, evaluates time-varying signal modifiers (static, hold/pulse, toggle, ramp, multi-signal scenarios), communicates over ASCII SLCAN with the BBC micro:bit v2 (or an in-memory virtual bus), and logs decoded TX/RX CAN traffic.
- **Relationship to Sibling Crate:** Independent crate (NO root Cargo workspace). Communicates with `../firmware/` solely via the ASCII SLCAN + extensions wire contract in [../docs/protocol.md](../docs/protocol.md).
- **Mandatory Cold-Start Reading:**
  1. [PROGRESS.md](PROGRESS.md) — exact current implementation state, verified checks, blockers, and next steps.
  2. [../docs/protocol.md](../docs/protocol.md) — shared serial wire protocol (source of truth).
  3. [../samples/README.md](../samples/README.md) — teaching `.dbc` database (`demo_powertrain.dbc`) with both `SIM_HOST` TX and `ECU_POWERTRAIN` RX messages.
  4. [README.md](README.md) — crate architecture and learning concepts.

## 2. Commands (Run Inside `host-sim/`)
```powershell
cargo check
cargo test

# Run against virtual bus once Phase 4+ CLI is wired:
cargo run -- --dbc ..\samples\demo_powertrain.dbc --virtual
```

## 3. Non-Negotiable Invariants
- **Synchronous concurrency (no `tokio`):** Use `std::thread` + `std::sync::mpsc` channels for serial reader, tick timer, and TUI loop unless ADR-004 / `project.md` is explicitly revised.
- **Panic-safe terminal restore:** Always install a panic hook restoring `crossterm` raw mode / alternate screen before entering TUI mode in Phase 6.
- **Isolate DBC parser behind `src/dbc/`:** Wrap `dbc-rs` (or `can-dbc` fallback) strictly inside `src/dbc/` so no other module depends on third-party DBC types. Remember `GenSigStartValue` in DBC is a **raw** integer (`physical = raw * factor + offset`).
- **Node TX filtering (`BU_`):** Only register/transmit messages belonging to the user-selected simulated node(s) (e.g., `SIM_HOST`), keeping real ECU messages (`ECU_POWERTRAIN`) RX-only.
- **Strict SLCAN request-response:** Send one control/slot command in flight at a time with timeout + initial `\r` flush on connect while continuously demultiplexing unsolicited RX frames.
- **Deterministic engine tests:** Pass elapsed/mock time explicitly into `src/engine/` unit tests—never rely on `std::thread::sleep` in unit tests.

## 4. Documentation Maintenance Rule
After any meaningful code, dependency, protocol, or milestone change in `host-sim/`:
1. Update [../docs/protocol.md](../docs/protocol.md) **first** if any wire command/response syntax changed.
2. Update [PROGRESS.md](PROGRESS.md) with verified module states, command outputs, blockers, sibling sync flags, and exact next steps.
3. Update [README.md](README.md) and any touched `src/<module>/README.md` (preserving all 6 ADR-009 sections).
4. Follow [../.agents/skills/crate-doc-handoff/SKILL.md](../.agents/skills/crate-doc-handoff/SKILL.md).

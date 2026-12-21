# CAN Network Simulator — Root AI Agent Instructions

## 1. Repository Layout (Two Independent Crates)
This repository intentionally has **NO root `Cargo.toml` workspace** (ADR-006 in [project.md](project.md)). It contains two independent Rust crates communicating exclusively over the ASCII SLCAN serial contract in [docs/protocol.md](docs/protocol.md):

- **`firmware/`** — BBC micro:bit v2 (`nRF52833`, `#![no_std]`, Embassy async). Read [firmware/AGENTS.md](firmware/AGENTS.md) and [firmware/PROGRESS.md](firmware/PROGRESS.md) before modifying.
- **`host-sim/`** — Laptop CAN simulator & `ratatui` TUI (`std`, synchronous threads + `mpsc`). Read [host-sim/AGENTS.md](host-sim/AGENTS.md) and [host-sim/PROGRESS.md](host-sim/PROGRESS.md) before modifying.
- **`docs/`** — Shared cross-crate specifications ([docs/protocol.md](docs/protocol.md), [docs/hardware-wiring.md](docs/hardware-wiring.md)).
- **`samples/`** — Teaching `.dbc` fixtures ([samples/demo_powertrain.dbc](samples/demo_powertrain.dbc)).

## 2. Mandatory Cold-Start Rule
When starting or resuming work (especially after a long break or when focused on a single crate):
1. Read `<crate>/AGENTS.md` and `<crate>/PROGRESS.md` first.
2. Read [docs/protocol.md](docs/protocol.md) (and [docs/hardware-wiring.md](docs/hardware-wiring.md) for `firmware/` hardware changes).
3. Verify claims against actual `Cargo.toml` and `src/` files before assuming any module is implemented.

## 3. Mandatory Documentation Sync Rule
Whenever making significant code, dependency, protocol, hardware, or milestone changes in either crate, follow [.agents/skills/crate-doc-handoff/SKILL.md](.agents/skills/crate-doc-handoff/SKILL.md):
1. **Update `docs/` first** for any serial protocol, timing, error-code, or hardware-pinout change, and record sibling-crate sync status (`Needs Sync` if the other crate wasn't updated yet).
2. **Update `<crate>/PROGRESS.md`** with dated, verified module states, real build/test results, known issues, and the next 1–3 atomic resume tasks.
3. **Update `<crate>/README.md`** and any touched `<crate>/src/<module>/README.md` with important development details, preserving the 6-section ADR-009 learning contract.
4. **Update root [project.md](project.md) / [README.md](README.md)** only on phase transitions, ADR changes, or toolchain updates.

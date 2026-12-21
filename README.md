# CAN Network Simulator (Rust + BBC micro:bit v2)

A learning-focused, DBC-driven CAN network simulator built with two independent Rust crates:

- **`host-sim/`** — Desktop simulator & full-screen `ratatui` TUI (loads `.dbc` files, edits defaults, drives static/timed/periodic/ramp signal overrides, logs decoded TX/RX traffic).
- **`firmware/`** — BBC micro:bit v2 (`nRF52833`) bridge running Embassy async (`no_std`), handling low-jitter firmware-timed periodic CAN transmission, ASCII SLCAN over USB serial, and a mock/loopback backend ready to swap for real CAN hardware (`MCP2515` / `MCP2518FD`).

> **Current Status:** Project skeleton, documentation, and boilerplate only. Implementation begins in Phase 1. See [project.md](project.md) for the full architecture and roadmap.

---

## Learning Map (Every Folder Has Its Own `README.md`)

| Path | Role |
|---|---|
| [AGENTS.md](AGENTS.md) | Repo-wide AI agent instructions & documentation sync rules |
| [project.md](project.md) | Architectural Decision Records (ADRs), diagrams, and phased roadmap |
| [docs/](docs/README.md) | Shared specs: [protocol.md](docs/protocol.md) and [hardware-wiring.md](docs/hardware-wiring.md) |
| [samples/](samples/README.md) | Teaching `.dbc` database (`demo_powertrain.dbc`) |
| [.agents/](.agents/README.md) | Workspace AI agent customizations and [.agents/skills/](.agents/skills/README.md) (`crate-doc-handoff`) |
| [host-sim/](host-sim/README.md) | Laptop simulator crate (`std`) — live state in [host-sim/PROGRESS.md](host-sim/PROGRESS.md) |
| [firmware/](firmware/README.md) | BBC micro:bit v2 embedded crate (`no_std`, Embassy async) — live state in [firmware/PROGRESS.md](firmware/PROGRESS.md) |

---

## Toolchain Snapshot & Prerequisites

Detected on this machine:
- `rustc` / `cargo`: `1.98.0-nightly`
- `git`: `2.45.2.windows.1`
- `probe-rs`: `0.24.0` *(upgrade to `>= 0.27` recommended before Phase 1 flashing so RTT decodes `defmt 1.x` used by `microbit-bsp 0.4`)*
- Targets installed: `x86_64-pc-windows-msvc`, `thumbv7em-none-eabihf`

---

## Quick Verification Commands (Boilerplate Stage)

```powershell
# Host simulator crate
cd host-sim
cargo check

# Firmware crate (once thumbv7em-none-eabihf target is installed)
cd ..\firmware
cargo check
```

> **Note:** `host-sim` and `firmware` are intentionally **two independent crates** (no root Cargo workspace) to avoid Windows host vs Cortex-M target conflicts.

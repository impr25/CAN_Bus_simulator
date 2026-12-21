# Template: `<crate>/AGENTS.md`

Place an `AGENTS.md` file inside each independent crate (`firmware/AGENTS.md` and `host-sim/AGENTS.md`), plus a lightweight root `AGENTS.md`.
Why `AGENTS.md`? It is automatically discovered by Antigravity (walking up from CWD) and widely recognized across other AI coding agents (Codex, Cursor, Copilot, Claude Code, Gemini CLI) even if a future session opens ONLY one crate folder.

Keep `<crate>/AGENTS.md` **stable and concise** (rules & onboarding only; put mutable session progress in `<crate>/PROGRESS.md`).

```markdown
# `<crate>` — AI Agent Guide

## 1. Crate Identity & Scope
- **Role:** `<1-2 sentence mission of this crate>`
- **Relationship to Sibling Crate:** Independent Rust crate (NO root Cargo workspace). Communicates with `<sibling>` exclusively via the ASCII SLCAN contract in `../docs/protocol.md`.
- **Mandatory Cold-Start Reading:**
  1. `./PROGRESS.md` — exact current implementation state, blockers, and next steps.
  2. `../docs/protocol.md` — shared serial wire protocol (source of truth).
  3. `./README.md` — crate architecture and learning concepts.
  *(For `firmware/`: also read `../docs/hardware-wiring.md` before touching pins or CAN drivers.)*

## 2. Commands (Run Inside `<crate>/`)
```powershell
cargo check
cargo test    # (or firmware-specific target/probe-rs commands)
```

## 3. Non-Negotiable Invariants
*(Examples — tailor to each crate)*
- **firmware:** `#![no_std]`, zero heap allocation (`heapless` fixed buffers), keep `uart_tx` sole owner of UART TX, FD-ready `CanFrame` (`[u8; 64]` + `len`), never advise connecting micro:bit GPIO directly to `CAN_H`/`CAN_L` or 5 V transceiver RXD.
- **host-sim:** Synchronous `std::thread` + `mpsc` (no `tokio` unless ADR-004/plan explicitly revised), install panic hook before `crossterm` raw mode, keep `dbc-rs` wrapped inside `src/dbc/`, deterministic time injection for `src/engine/` tests.

## 4. Documentation Maintenance Rule
After any meaningful code, dependency, protocol, or milestone change in this crate:
1. Update `../docs/protocol.md` (or `../docs/hardware-wiring.md`) first if any shared contract changed.
2. Update `./PROGRESS.md` with verified status, module states, command results, and next steps.
3. Update `./README.md` and any touched `./src/<module>/README.md` (preserving all 6 ADR-009 sections).
4. Follow `.agents/skills/crate-doc-handoff/SKILL.md` for full checklists and templates.
```

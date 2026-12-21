# Documentation Sync Matrix

Use this matrix to decide exactly which files must be updated after a change.

| What Changed | Must Update | Update If Applicable |
|---|---|---|
| New or modified Rust code in `<crate>/src/<mod>/` | `<crate>/PROGRESS.md` (Module Matrix, Verified Commands, Resume Queue) | `<crate>/src/<mod>/README.md` (if files, data flow, concepts, or pitfalls changed) |
| Dependencies or features in `<crate>/Cargo.toml` or `.cargo/config.toml` | `<crate>/PROGRESS.md` (Snapshot, Verified Commands, Known Issues) + `<crate>/README.md` | `<crate>/AGENTS.md` (if build/test commands changed) |
| Serial wire command, response, error code, or timing | `docs/protocol.md` **first**, then `<crate>/PROGRESS.md` (Contract Sync table + sibling sync flag) | Both `firmware/src/protocol/README.md` and `host-sim/src/protocol/README.md` |
| Hardware pinout, transceiver, or wiring notes | `docs/hardware-wiring.md` **first**, then `firmware/PROGRESS.md` | `firmware/src/can/README.md`, `firmware/README.md` |
| Sample `.dbc` file or presets in `samples/` | `samples/README.md` | `host-sim/PROGRESS.md` (if test fixtures/defaults changed) |
| Phase completed or ADR changed | `<crate>/PROGRESS.md` + `project.md` + root `README.md` | `<crate>/README.md` |
| Toolchain installed/upgraded (`rustup`, `probe-rs`) | Root `README.md` (Toolchain Snapshot) + `<crate>/PROGRESS.md` | `project.md` (if prerequisites changed) |

## Naming & Style Rules for 6-Month AI Readability

1. **Date every snapshot** in ISO format (`YYYY-MM-DD`) so a returning agent can judge freshness immediately.
2. **Separate "Implemented" from "Planned" explicitly.** Never write future behavior in present tense inside `PROGRESS.md` or `README.md` without tagging it `(Planned — Phase N)`.
3. **Record real command results, not aspirations.** Write `cargo check: FAIL (missing #![no_std])` rather than assuming it compiles.
4. **Use relative links** (`../docs/protocol.md`, `./src/can/README.md`) so links work on any machine, OS, or Git host.
5. **Keep crate progress self-contained.** Someone opening only `firmware/` or only `host-sim/` should immediately see that crate's exact state without needing to scan the sibling crate's source files.

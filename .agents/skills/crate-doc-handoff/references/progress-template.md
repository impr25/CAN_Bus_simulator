# Template: `<crate>/PROGRESS.md`

Use this exact structure for both `firmware/PROGRESS.md` and `host-sim/PROGRESS.md`.
Keep it concise, factual, and scannable so any AI agent or developer returning after 6+ months can understand the crate in under 30 seconds.

```markdown
# `<crate>` Progress & AI Handoff Snapshot

> **Purpose of this file:** Live implementation status for `<crate>` alone.
> For architecture & roadmap see `../project.md`. For wire spec see `../docs/protocol.md`.
> For learning concepts see `./README.md`.

## 1. Current Snapshot
- **Crate:** `<firmware | host-sim>` (`<no_std, thumbv7em-none-eabihf | std, host>`)
- **Current Phase:** Phase `<N>` — `<Short Phase Name>`
- **Overall Status:** `<Scaffolded | In Progress | Blocked | Milestone Complete>`
- **Last Updated:** `YYYY-MM-DD`
- **Toolchain / Target Verified:** `rustc <version>`, `<target>`, `<probe-rs version if firmware>`

## 2. Phase Progress (This Crate Only)
| Phase | Milestone | Status | Evidence / Notes |
|---|---|---|---|
| Phase 0 | Skeleton & Docs | Done | Folder tree & READMEs created |
| Phase 1 | ... | In Progress / Planned | ... |

*(Allowed Status values: `Done`, `In Progress`, `Blocked`, `Planned`, `N/A (Sibling Crate)`)*

## 3. Module Implementation Matrix
| Module / File | State | Implemented Symbols / Behavior | Missing / Next |
|---|---|---|---|
| `src/main.rs` | `Stub` / `Partial` / `Implemented` | ... | ... |
| `src/<mod>/mod.rs` | `Stub` | Boilerplate comments only | Implement in Phase X |

*(Allowed State values: `Implemented`, `Partial`, `Stub`, `Blocked`)*

## 4. Cross-Crate Contract Sync (`docs/protocol.md`)
Track only the contract items relevant to this crate so independent work never causes silent drift.

| Contract Area | `docs/protocol.md` Section | This Crate Status | Sibling Crate Sync Note |
|---|---|---|---|
| Transport (`115200 8N1`, `\r`) | §1 | `Not Started` / `Implemented` | Unknown / Verified / Needs Sync |
| Handshake & Bus Control (`V`,`S`,`Y`,`O`,`L`,`C`) | §3, §5 | `Not Started` | ... |
| Classic Frames (`t`,`T`) & Unsolicited RX | §2, §3 | `Not Started` | ... |
| Periodic Scheduler (`P:`,`X:`,`K`,`H`) | §5 | `Not Started` | ... |
| FD Frame Syntax Rejection (`d`,`D`,`b`,`B`) | §4 | `Not Started` | ... |

## 5. Verified Commands & Last Check Results
Run from `<crate>/`:

| Command | Last Result | Date | Notes |
|---|---|---|---|
| `cargo check` | `Pass` / `Fail` / `Not Run` | `YYYY-MM-DD` | Brief error/warning summary |
| `cargo test` | `Not Run` | — | ... |

## 6. Known Issues, Blockers & Active Decisions
- **[Open / Resolved]** Short factual description + file reference (e.g., `Cargo.toml` version mismatch, hardware gotcha, deviation from `project.md`).

## 7. Resume Queue (Exact Next Steps)
Ordered, atomic tasks for the next developer or AI session:
1. **[Next]** `<Concrete task>` — *Done when:* `<verifiable command or behavior>`.
2. `<Following task>` — *Done when:* `<verifiable command or behavior>`.
3. `<Following task>` — *Done when:* `<verifiable command or behavior>`.
```

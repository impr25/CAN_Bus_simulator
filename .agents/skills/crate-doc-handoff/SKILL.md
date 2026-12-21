---
name: crate-doc-handoff
description: >-
  Maintains per-crate progress tracking, cross-crate documentation sync, and
  6-month AI-handoff readiness across the independent `firmware` and `host-sim`
  crates. Use this skill whenever starting/resuming work on a single crate,
  completing a milestone or significant code/dependency/protocol change in
  either crate, or auditing crate docs (`PROGRESS.md`, `AGENTS.md`, `README.md`,
  and `docs/`) for drift.
---

# Crate Documentation & AI-Handoff Workflow

This repository contains **two independent Rust crates** (`firmware/` and `host-sim/`) connected only by the shared specs in `docs/` (`docs/protocol.md`, `docs/hardware-wiring.md`). Documentation must stay accurate per crate even when you work on one crate alone, and must allow any human or AI agent to resume either crate cold after 6+ months.

## Documentation Roles (Single Source of Truth)

Never duplicate the same mutable status in five places. Each file has one clear job:

| File | Scope | Owner / Role | Update Frequency |
|---|---|---|---|
| `<crate>/PROGRESS.md` | Single crate | **Live progress & 6-month handoff state** (implemented vs stub, verified checks, blockers, exact next steps) | Every significant code, dependency, or milestone change |
| `<crate>/AGENTS.md` | Single crate | **Stable AI onboarding rules** (crate mission, commands, hard invariants, pointer to `PROGRESS.md` and `../docs/`) | Only when commands, architecture, or hard rules change |
| `<crate>/README.md` & `src/*/README.md` | Single crate / module | **Human & learning guide** (ADR-009 6-section format: Purpose, Concepts, Files, Data Flow, How to Run, Pitfalls) | Whenever module APIs, files, or learned concepts change |
| `docs/protocol.md` & `docs/hardware-wiring.md` | Cross-crate | **Shared contract** (SLCAN wire spec, hardware pinout & 3.3 V safety) | **Before or alongside** any wire protocol or hardware change |
| `project.md` & root `README.md` | Repo-wide | **Architecture, ADRs, roadmap, and top-level status** | Only on phase transitions, ADR changes, or toolchain updates |

Templates and trigger rules live in:
- [progress-template.md](./references/progress-template.md)
- [crate-agents-template.md](./references/crate-agents-template.md)
- [doc-sync-checklist.md](./references/doc-sync-checklist.md)

---

## Workflow A: Cold-Start / Resuming a Crate (Read Before Coding)

Run this when starting a session on `firmware/` or `host-sim/` (especially after a long break):

1. Read `<crate>/AGENTS.md` (if present) and `<crate>/PROGRESS.md` first.
2. Read `docs/protocol.md` (and `docs/hardware-wiring.md` if touching `firmware/src/can/` or pins).
3. **Verify reality against docs before trusting them**:
   - Inspect `<crate>/Cargo.toml` and key `src/` files to confirm what is genuinely implemented vs still stubbed.
   - Run a quick non-destructive build/test check (`cargo check` / `cargo test`) if needed.
   - Check the **Cross-Crate Contract Sync** table in `<crate>/PROGRESS.md` for any `Needs Sync` items left by work on the sibling crate.
4. If `<crate>/PROGRESS.md` does not exist yet, initialize it from [progress-template.md](./references/progress-template.md) based on actual inspected code (never guess).

---

## Workflow B: Updating Docs & Progress After Changes

Run this before finishing any significant code, config, dependency, or milestone change in a crate:

### 1. Ground Everything in Actual Repo State
Inspect `git status`, `git diff`, `<crate>/Cargo.toml`, and modified `src/` files. Record only facts verified from files and command outputs—never describe planned code as implemented.

### 2. Sync Shared Contracts First (`docs/`)
If any serial command, response format, DLC/error behavior, baud rate, or hardware pinout changed:
1. Update `docs/protocol.md` or `docs/hardware-wiring.md` immediately.
2. Update the **Cross-Crate Contract Sync** table in the active crate's `PROGRESS.md`.
3. If the sibling crate has NOT been updated yet to match, explicitly mark the sibling's status as `Needs Sync (<reason>)` in your active crate's `PROGRESS.md` (and add a brief note in the sibling crate's `PROGRESS.md` under Cross-Crate Contract Sync if modifying both is in scope; otherwise flag it clearly in your handoff summary).

### 3. Update `<crate>/PROGRESS.md`
Follow [progress-template.md](./references/progress-template.md) and update:
- **Snapshot Header**: Current phase, overall status, date (`YYYY-MM-DD`), toolchain/target notes.
- **Phase Checklist**: Mark phases `Done`, `In Progress`, `Blocked`, or `Planned` with concrete evidence.
- **Module Implementation Matrix**: Accurately classify every `src/<module>/` as `Implemented`, `Partial`, or `Stub` and list key public types/functions actually present.
- **Verified Commands & Last Observed Results**: Exact PowerShell commands and pass/fail summary from your latest run (include known warnings/errors honestly).
- **Known Issues & Active Decisions**: Any dependency mismatches, workarounds, or deviations from `project.md`.
- **Resume Queue (Next 1–3 Concrete Tasks)**: Specific, atomic next steps with "Done when..." criteria so a fresh AI agent can continue immediately after 6 months.

### 4. Update Learning Docs (`README.md`)
Using [doc-sync-checklist.md](./references/doc-sync-checklist.md):
- Update `<crate>/README.md` if crate structure, active dependencies, build commands, or pitfalls changed.
- Update any touched `<crate>/src/<module>/README.md`, keeping all 6 ADR-009 sections intact:
  1. Purpose
  2. Concepts Learned
  3. Files & Responsibilities
  4. Data Flow
  5. How to Run / Test
  6. Common Pitfalls / Notes
- Remove stale `"Planned"` / `"Boilerplate only"` wording for modules that are now implemented, and keep `"Stub"` / `"Planned"` explicit for modules that are not.

### 5. Update `<crate>/AGENTS.md` & Root Docs Only When Warranted
- Update `<crate>/AGENTS.md` (template: [crate-agents-template.md](./references/crate-agents-template.md)) only if build/test/flash commands, non-negotiable invariants, or directory layout changed.
- Update root `README.md` or `project.md` only when a project phase finishes, toolchain prerequisites change, or an ADR is added/revised.

---

## Validation Checklist (Required Before Finishing)

Before reporting completion, verify all of the following:
- [ ] **No Code-Doc Drift**: Every module marked `Implemented` or `Partial` in `<crate>/PROGRESS.md` actually has real code in `src/`; every uncommented crate in `Cargo.toml` matches documented status.
- [ ] **Honest Verification Status**: Commands listed under `Verified Commands` reflect actual recent runs (distinguish `Passed`, `Failing`, and `Not Run`).
- [ ] **Independent Crate Clarity**: Reading ONLY `<crate>/AGENTS.md` + `<crate>/PROGRESS.md` + `docs/protocol.md` is enough to understand and continue developing this crate without reading chat history.
- [ ] **Cross-Crate Honesty**: Working on one crate did not leave undocumented protocol drift or falsely claim the sibling crate is complete.
- [ ] **Valid Links**: All relative markdown links in updated docs point to real files.

# `.agents/` — Workspace Agent Customizations

## Purpose
Holds project-specific customizations (such as skills and rules) that Antigravity automatically discovers for this repository.

## Concepts Learned
- Workspace-level agent configuration checked into Git alongside the project.
- Progressive disclosure: skills are discovered by metadata (`name` + `description`) and loaded only when relevant.

## Files & Responsibilities
- [skills/](skills/README.md) — Directory for custom agent `SKILL.md` packages (including [crate-doc-handoff](skills/crate-doc-handoff/SKILL.md)).

## Data Flow
Antigravity walks upward from the current working directory to the repository root (`.git`) and discovers `.agents/skills/*/SKILL.md`.

## How to Run / Test
Add a skill folder containing a `SKILL.md` file with valid YAML frontmatter, then start or continue a conversation in this workspace.

## Common Pitfalls / Notes
- Keep `SKILL.md` files inside named subdirectories (`.agents/skills/<skill-name>/SKILL.md`), not directly loose inside `.agents/skills/`.
- Do not store secrets, tokens, or personal credentials in checked-in customization files.
- Put always-on agent rules in [AGENTS.md](../AGENTS.md) (or `<crate>/AGENTS.md`), not in `.agents/README.md`—AI agents auto-discover `AGENTS.md` and `.agents/skills/*/SKILL.md`, not `.agents/README.md`.

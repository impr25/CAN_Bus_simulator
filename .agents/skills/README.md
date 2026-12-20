# Agent Skills (`.agents/skills/`)

## Purpose
Stores reusable, project-specific agent skills (`SKILL.md` files) for workflows such as flashing the micro:bit v2, running protocol checks, or documenting new modules.

## Concepts Learned
- Each skill lives in its own folder with a `SKILL.md` file starting with YAML frontmatter (`name` and `description`).
- Supporting scripts, examples, or references can live alongside `SKILL.md` to keep the main prompt concise.

## Files & Responsibilities
Add one subfolder per skill:

```text
.agents/skills/
├── README.md                  # This guide
└── <skill-name>/
    ├── SKILL.md               # Required: YAML frontmatter + step-by-step workflow
    ├── scripts/               # Optional: helper PowerShell/Python scripts
    ├── examples/              # Optional: example configs or outputs
    └── references/            # Optional: bulky docs linked from SKILL.md
```

### Minimal `SKILL.md` Template
```markdown
---
name: my-skill-name
description: >-
  Describe what this skill does and when the agent should use it.
---

# My Skill Name

1. Step one...
2. Step two...
```

## Data Flow
Only each skill's `name` and `description` are advertised to the agent up front. When a task matches, the agent reads the full `SKILL.md` on demand.

## How to Run / Test
Create `.agents/skills/<skill-name>/SKILL.md`, then ask the agent to perform the workflow it describes and verify it picks up the skill.

## Common Pitfalls / Notes
- `name` must be lowercase and hyphenated (e.g., `flash-microbit`, `verify-dbc`).
- Keep `description` specific—it determines when the skill activates.
- Only commit team-safe, portable instructions (no local secrets or absolute personal paths unless clearly documented).

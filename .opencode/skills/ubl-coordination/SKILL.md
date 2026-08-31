---
name: ubl-coordination
description: Use when working on UBL build system. Forces re-reading AGENTS.md and other context after compaction, and logs work after every prompt.
---

# UBL Coordination Skill

## After Context Compaction

After every context compaction event, immediately re-read the following files to restore project state:

1. `AGENTS.md` — full project snapshot, critical decisions, known pitfalls
2. `ARCHITECTURE.md` — technical architecture details
3. `ROADMAP.md` — current phase and next steps

## After Every Prompt

After responding to the user, append to a session log (if one exists) with:
- Time and status of completed items
- Key decisions made
- Any blockers encountered

## Before Starting Work

1. Read `AGENTS.md` and check current status section
2. Read `ROADMAP.md` for the high-level plan and current phase
3. Read `RULES.md` to refresh on zero-compromise requirements
4. Check git status — verify branch, pending changes

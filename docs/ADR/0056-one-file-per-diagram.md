---
id: ADR-0056
title: "One .mmd file per diagram, shown by Mermaid View"
status: accepted
date: 2026-12-24
tags: [adr, process]
---

# ADR-0056: One .mmd file per diagram, shown by Mermaid View

**Decision: Each UML diagram is one `.mmd` file in `x/Diagrams`. Notes embed it, and the Obsidian plugin Mermaid View shows it.**

## Why
- One file per diagram, so no picture can get out of date.
- Everything that isn't a written note is together in `x`.

## Rejected
| Option | Why not |
|---|---|
| A picture beside each `.mmd` | Two files that must be drawn again together |
| Diagrams inside the notes | No separate files to use in several notes |

## Consequences
- Everyone who opens the vault installs [Mermaid View](https://github.com/weppos/obsidian-mermaid-view) once.
- GitHub shows the text of the link instead of the diagram. C4 pictures still show there.

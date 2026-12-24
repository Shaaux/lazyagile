---
id: ADR-0040
title: "Write the C4 model in Structurizr"
status: accepted
date: 2026-12-24
tags: [adr, tools, architecture]
---

# ADR-0040: Write the C4 model in Structurizr

**Decision: The C4 model is one text file in Structurizr's language, and Structurizr draws the pictures from it.**

## Why
- One model for all diagrams, so a part is described once.
- Made by the author of C4.

## Rejected
| Option | Why not |
|---|---|
| Mermaid | Nothing to install, but every diagram repeats the names |
| LikeC4 | One model too, but exports no SVG |
| D2 | You choose by hand what each diagram shows |

## Consequences
- Drawing needs Docker, or Java 21 with a downloaded file.
- Structurizr draws light and dark apart. Our script puts both in one picture for GitHub and Obsidian.
- UML diagrams stay in Mermaid.

---
title: Agent workflow
status: draft
date: 2026-12-23
tags: [process, agents]
---

# Agent workflow

How agents design and build Lazyagile. The code should be maintainable, secure and up to industry standard. The skills are part of stage 2 of the [[development-plan]].

[CLAUDE.md](../CLAUDE.md) tells every agent which skill to open before each step. The rules themselves are only in the skills.

Claude added anything marked *(suggested)*, and it is not decided.

## Steps for a feature
The order after step 2 is *(suggested)*.
1. Diagram the design in UML.
2. Refine it until it follows SOLID, DRY and clean code.
3. Ask Shaaux about any new dependency.
4. Record any decision as an ADR.
5. Build it, with durable tests.
6. Check the code against the design and the same principles.

## Commits
Commits and pull requests are in Shaaux's name. Shaaux reviews every change and is responsible for it.

## Overviews in the vault
- Use an Obsidian base for an overview of notes, never a handwritten table. Those are hard to update and quickly get out of sync.
- The base reads the properties of the notes.
- Embed the base where people need it, as in [[ADR/xREADME|the ADR README]] and [[requirements]].

## Skills
- They follow the [GeeksforGeeks](https://www.geeksforgeeks.org/) guides for development, coding practices and design patterns, without the interview material.
- They are modular, so an agent loads only what the problem needs.

| Skill | What it does | Status |
|---|---|---|
| `uml` | Draws UML diagrams | Ready |
| `design-feature` | Designs a story and tests the design against SOLID, DRY and clean code | Ready |
| `add-dependency` | Applies the rules below | Ready |
| `write-adr` | Writes ADRs by the rules in [[ADR/xREADME\|the ADR README]] | Ready |
| `write-tests` | Builds an approved design, tests first, as clean code | Ready |
| `review` | Has a fresh Claude check the finished code | Ready |
| `release` | Takes a version out | Ready |
| User stories | Writes stories and acceptance criteria in one format | *(suggested)* |
| Jira check | Confirms a feature works with Jira before it is built | *(suggested)* |
| Security check | Looks for vulnerabilities before a merge | *(suggested)* |

## Dependencies
- Before adding a dependency, the agent explains what it does and why we need it, and Shaaux approves it.
- One log lists every dependency, what it does and why we use it.
- The log also lists its license, how many other packages it pulls in, and what writing it ourselves would take. *(suggested)*
- GitHub Actions fails when a dependency is missing from the log. *(suggested)*

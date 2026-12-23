---
title: Agent workflow
status: draft
date: 2026-12-23
tags: [process, agents]
---

# Agent workflow

How agents design and build Lazyagile. The code should be maintainable, secure and up to industry standard. The skills are part of stage 2 of the [[development-plan]].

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
| Diagramming | UML diagrams | To build, replaces Shaaux's earlier skill |
| Design patterns | Finds the pattern that fits a problem, if any | To build |
| Design check | Tests a design against SOLID, DRY and clean code | To build |
| Dependencies | Applies the rules below | To build |
| ADRs | Writes and maintains ADRs by the rules in [[ADR/xREADME\|the ADR README]] | To build |
| Testing | Writes durable tests, keeps the testing procedure up to date | To build |
| User stories | Writes stories and acceptance criteria in one format | *(suggested)* |
| Jira check | Confirms a feature works with Jira before it is built | *(suggested)* |
| Security check | Looks for vulnerabilities before a merge | *(suggested)* |

## Dependencies
- Before adding a dependency, the agent explains what it does and why we need it, and Shaaux approves it.
- One log lists every dependency, what it does and why we use it.
- The log also lists its license, how many other packages it pulls in, and what writing it ourselves would take. *(suggested)*
- GitHub Actions fails when a dependency is missing from the log. *(suggested)*

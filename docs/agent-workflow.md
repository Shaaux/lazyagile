---
title: Agent workflow
status: draft
date: 2026-12-23
tags: [process, agents]
---

# Agent workflow

How agents design and build Lazyagile. The goal is maintainable, secure, industry-grade code, not AI slop. The skills are part of stage 2 of the [[development-plan]].

Anything marked *(suggested)* comes from Claude and is not decided.

## Steps for a feature
The order after step 2 is *(suggested)*.
1. **Diagram** the design in UML.
2. **Refine** it until it follows SOLID, DRY and clean code.
3. **Ask** Shaaux about any new dependency.
4. **Record** any decision as an ADR.
5. **Build** it, with durable tests.
6. **Check** the code against the design and the same principles.

## Commits
All changes are committed in Shaaux's name, under Shaaux's GitHub profile, with no credit to Claude.

## Overviews in the vault
- An overview of notes is an Obsidian base, never a table kept by hand. Such a table is hard to update and out of sync at once.
- What the overview shows lives in the properties of the notes themselves.
- Embed the base where it is read, as in [[ADR/xREADME|the ADR README]] and [[requirements]].

## Skills
- They follow the [GeeksforGeeks](https://www.geeksforgeeks.org/) guides for development, coding practices and design patterns, without the interview material.
- They are modular: an agent loads only what the problem at hand needs.

| Skill | What it does | Status |
|---|---|---|
| Diagramming | UML diagrams | To build, replaces Shaaux's earlier one |
| Design patterns | Finds the pattern that fits a problem, if any | To build |
| Design check | Tests a design against SOLID, DRY and clean code | To build |
| Dependencies | Applies the rules below | To build |
| ADRs | Writes and maintains ADRs by the rules in [[ADR/xREADME\|the ADR README]] | To build |
| Testing | Writes durable tests, keeps the testing procedure up to date | To build |
| User stories | Writes stories and acceptance criteria in one format | *(suggested)* |
| Jira check | Confirms a feature works with Jira before it is built | *(suggested)* |
| Security check | Looks for vulnerabilities before a merge | *(suggested)* |

## Dependencies
- Shaaux approves every dependency before it is added.
- The agent first explains what it does and why we need it.
- Every dependency is in one log, with what it does and why it is there.
- The log also holds its license, how many other packages it pulls in, and the alternative of writing it ourselves. *(suggested)*
- GitHub Actions fails when a dependency is missing from the log. *(suggested)*

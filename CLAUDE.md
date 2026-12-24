# Lazyagile

A terminal app for managing sprints, epics, stories and bugs from the keyboard, with Jira or with our own server.

## Open the skill first
The rules for designing, writing and reviewing are in the `engineering-skills` plugin, not in this file. **Before each step below, open its skill and follow it, including the pages it links to.** This also holds for small changes.

| Before you | Open |
|---|---|
| Design a story | `design-feature` |
| Write or change any code or test | `write-tests` |
| Review code or open a pull request | `review` |
| Add a dependency | `add-dependency` |
| Make a decision that reaches beyond one story | `write-adr` |
| Draw a diagram | `uml` |
| Release a version | `release` |

If the plugin isn't among your skills, read `skills/<name>/SKILL.md` in the clone of `engineering-skills` beside this repository. If you can't find that either, stop and tell Shaaux. Don't go on without the skill.

When you hand over your work, say which skills you followed.

## This project
- `docs/` is an Obsidian vault with the requirements, decisions (`ADR/`), architecture, designs and approved dependencies. `docs/agent-workflow.md` describes how the work goes.
- Every feature must work with Jira, and everything must work from the keyboard.
- Before a push, run every check in `.github/workflows/checks.yml` that can run locally.
- Commits and pull requests are in Shaaux's name, without credit to Claude.

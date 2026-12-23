---
title: Development plan
status: draft
date: 2026-12-23
tags: [process]
---

# Development plan

Lazyagile follows the seven stages of the [GeeksforGeeks system design life cycle](https://www.geeksforgeeks.org/system-design/system-design-life-cycle-phases-models-and-use-cases/), in order. No product code is written before the [[#Before implementation|gate]] is passed.

- **End result:** the [prototype](https://claude.ai/artifact/Hkoj8turpHPX5JBQyuB9Ed). It is the source of truth for what we build.
- **No deadline.** This is a hobby project, so there is no risk analysis and no MoSCoW prioritization.
- **How agents work:** [[agent-workflow]].
- **Decisions:** [[ADR/xREADME|ADRs]].

Anything marked *(suggested)* comes from Claude and is not decided. The same goes for every "Done when" line except the one for deployment.

## 1. Planning
**Setup**
- One [GitHub repository](https://github.com/Shaaux/lazyagile), private while we set up.
- Its `docs/` folder is a new Obsidian vault, so the docs are version controlled and stay next to the code.

**Requirements**
- A requirement specification: the epics and user stories needed to deliver the prototype.
- One note per epic and one per story, with its acceptance criteria.
- A release version for every story, see [[requirements#Releases]].

**Done when** the vault holds this plan and every feature in the prototype belongs to a story.

## 2. Feasibility study
Our analysis step, and the most important one.

- **Jira test:** a small throwaway test on a real Jira site. It covers every point the design depends on, so a surprise can't force a big change later. The points come from the two checks of Jira's documentation: [features](https://claude.ai/artifact/XLk6tWUWeFtYssvU7L3Y8B) and [later additions](https://claude.ai/artifact/P8WaxxptCbwNEDnmKMYfkR).
- **Tools:** what we build, test and release with, including GitHub Actions and the release method. What the ADRs already decide stays decided.
- **Agent workflow:** the skills and instructions agents follow, listed in [[agent-workflow]].

**Done when** every Jira point is confirmed or designed around, the tools are recorded as ADRs, and the skills are ready to use.

## 3. System design
**Architecture**
- The overall architecture, drawn with C4.
- Other models where C4 falls short, possibly 4+1.

**Design**
- The software and all user stories, designed on top of the architecture.
- Conceptual only. Details will change during implementation.

**Done when** every story has a design that passed the design check.

## Before implementation
All of this is in place first:
- [ ] Stages 1 to 3
- [ ] GitHub Actions
- [ ] The release method

## 4. Implementation
- Release by release, and in it story by story, following [[agent-workflow]]. Jira connection first, then our own server.
- Each story is read again just before it is built, and changed if we learned something.
- Each story gets durable tests as it is built.
- The testing procedure is documented as it takes shape.

**Done when** every story is built and its tests pass.

## 5. Testing
- The whole product is tested against the requirements and the prototype, on Jira and on our own server.

**Done when** every story meets its acceptance criteria.

## 6. Deployment
- Every release, from v0.1 to v1.0, goes out with the method from stage 2.

**Done when** v1.0 is out, with every feature in the prototype working.

## 7. Maintenance and support
- Updates and bug fixes. New features go through the same stages, at a smaller scale. *(suggested)*

## Open questions
| Question | Suggestion |
|---|---|
| Do we need 4+1 next to C4? | Decide at the start of architecture. |
| What happens to the current Lazyagile folder in the PKM vault? | Move its notes and ADRs to `docs/` and leave a link, so there is one copy. |
| When does the repository go public? | At the gate, before the first code. |

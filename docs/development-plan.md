---
title: Development plan
status: draft
date: 2026-12-23
tags: [process]
---

# Development plan

Lazyagile follows the seven stages of the [GeeksforGeeks system design life cycle](https://www.geeksforgeeks.org/system-design/system-design-life-cycle-phases-models-and-use-cases/), in order. Planning and the feasibility study cover all of 1.0. After that we take one release at a time: we design its stories, Shaaux approves them, and we build them before designing the next release. We write no product code until we pass the [[#Before implementation|gate]].

- The [prototype](design/prototype.html) is the source of truth for what we build.
- This is a hobby project without a deadline, so we skip risk analysis and MoSCoW prioritization.
- [[agent-workflow]] describes how agents work, and the [[ADR/xREADME|ADRs]] record our decisions.

Claude added anything marked *(suggested)*, and every "Done when" line except the one for deployment. None of those are decided.

## 1. Planning
**Setup**
- One [GitHub repository](https://github.com/Shaaux/lazyagile), public once it is cleaned up and protected.
- Its `docs/` folder is a new Obsidian vault, so the docs are version controlled with the code.

**Requirements**
- A requirement specification with the epics and user stories needed to deliver the prototype.
- One note per epic and one per story, with its acceptance criteria.
- A release version for every story, see [[requirements#Releases]].

**Done when** the vault holds this plan and every feature in the prototype belongs to a story.

## 2. Feasibility study
This is our analysis step, and the most important one.

- **Jira test:** a small throwaway test on a real Jira site. It covers every point the design depends on, so we don't have to make a big change later. The points come from two checks of Jira's documentation.
- **Tools:** what we build, test and release with, including GitHub Actions and the release method. Decided in [[0028-one-exact-rust-version|ADR-0028]] to [[0039-lock-releases-and-prove-their-origin|ADR-0039]].
- **Agent workflow:** the skills and instructions agents follow, listed in [[agent-workflow]].

**Done when** every Jira point is confirmed or designed around, the tools are recorded as ADRs, and the skills are ready to use.

## 3. System design
**Architecture**
- We draw the overall [[architecture]] with C4, from the surroundings down to the parts inside each program.
- UML shows behavior and what runs where. We don't use 4+1.
- [[rules-for-every-part]] holds what applies everywhere, such as errors and security.

**Design**
- We design the stories of the next release on top of the architecture, in [[design]].
- The design is only conceptual. Details will change during implementation.

**Done when** every story of the release has a design that passed the design check and that Shaaux approved.

## Before implementation
We need these first:
- [ ] Stages 1 and 2, and the architecture
- [ ] An approved design for the stories of the release
- [x] GitHub Actions
- [x] The release method

## 4. Implementation
- We build one release at a time, story by story, following [[agent-workflow]]. The Jira connection comes before our own server.
- We reread each story just before building it, and change it if we learned something.
- We write durable tests with each story.
- We document the testing procedure as we go.

**Done when** every story of the release is built and its tests pass. Then we design the next release.

## 5. Testing
- We test the whole product against the requirements and the prototype, on Jira and on our own server.

**Done when** every story meets its acceptance criteria.

## 6. Deployment
- We publish every release, from v0.1 to v1.0, with the method from stage 2.

**Done when** v1.0 is out, with every feature in the prototype working.

## 7. Maintenance and support
- We release updates and bug fixes. New features go through the same stages on a smaller scale. *(suggested)*

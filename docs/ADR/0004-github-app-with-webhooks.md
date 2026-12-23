---
id: ADR-0004
title: "Integrate through a GitHub App with webhooks"
status: accepted
date: 2026-12-22
status_note: "GitLab is part of 1.0, see ADR-0025"
tags: [adr, github]
---

# ADR-0004: Integrate through a GitHub App with webhooks

**Decision: A GitHub App links items to issues, branches and PRs. Webhooks move cards when PRs merge.**

## Why
- One integration serves branches ([[0005-pick-repository-when-branching|0005]]) and teams ([[0021-identity-and-teams-from-a-provider|0021]]).

## Consequences
- A self-hosted server must be reachable from GitHub.
- GitLab comes later, through the same layer.

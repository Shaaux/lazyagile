---
id: E10-9
title: "Set the dates of a sprint"
epic: "[[10-backlog-and-sprints]]"
applies_to: Both
release_jira: "[[v0.3]]"
release_own_server: "[[v0.6]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E10-9 Set the dates of a sprint

As a planner, I want to type dates the way I say them, so that planning is quick.
- `t` in the list takes a start and an end, or a start and a length: `28 Dec to 8 Jan`, `4 Jan, 2 weeks`, `today, 10 days`, `3 weeks`. Days are workdays.
- Later sprints move along and keep their length. Sprints never overlap, except parallel ones in Jira.
- A sprint can't end before it starts, or in the past. The start of a running one can't be later than today.

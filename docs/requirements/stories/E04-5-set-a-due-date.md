---
id: E04-5
title: "Set a due date"
epic: "[[04-items]]"
applies_to: Both
release_jira: "[[v0.2]]"
release_own_server: "[[v0.6]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E04-5 Set a due date

As a team member, I want an optional due date, so that a promise isn't forgotten.
- `D` takes a date as people type it: `4 Jan`, `tomorrow`, `fri`, `in 3 days`, `+2w`, `2027-01-04`. `none` removes it.
- It is yellow in the last three days and red when late.
- A date that has passed is refused. A date before the item's planned end gives a warning.

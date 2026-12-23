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

As a team member, I want to set an optional due date, so that we don't forget what we promised.
- `D` accepts dates such as `4 Jan`, `tomorrow`, `fri`, `in 3 days`, `+2w`, `2027-01-04`. `none` removes the date.
- It is yellow in the last three days and red when late.
- I can't set a date in the past. If the date is before the item's planned end, I get a warning.

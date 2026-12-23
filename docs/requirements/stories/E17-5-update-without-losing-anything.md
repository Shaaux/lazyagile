---
id: E17-5
title: "Update without losing anything"
epic: "[[17-running-your-own-server]]"
applies_to: Own server
release_own_server: "[[v0.6]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E17-5 Update without losing anything

As a host, I want to update by starting a newer version, so that it isn't a project.
- The database is brought up to date by itself. *(suggested)*
- With several servers side by side there is no downtime.
- A failed update leaves the data as it was. *(suggested)*

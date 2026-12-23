---
id: E17-11
title: "Repair the sign-in"
epic: "[[17-running-your-own-server]]"
applies_to: Own server
release_own_server: "[[v0.6]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E17-11 Repair the sign-in

As a server admin, I want to change how we sign in, so that an expired secret or a new address doesn't lock us out.
- The details of the git provider and single sign-on can be changed at any time.
- When nobody can sign in, or no server admin is left, a command on the server prints a new code, as in [[E17-2-be-the-first-admin|E17-2]].

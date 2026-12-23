---
id: E17-2
title: "Be the first admin"
epic: "[[17-running-your-own-server]]"
applies_to: Own server
release_own_server: "[[v0.6]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E17-2 Be the first admin

As a host, I want to set the server up from the app, so that nobody else can take it over.
- The server prints a code in its log. The first person to type it becomes the first server admin, and the code stops working.
- Then they connect a git provider, single sign-on or both. They need at least one.

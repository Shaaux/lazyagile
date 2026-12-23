---
id: E17-1
title: "Start a server"
epic: "[[17-running-your-own-server]]"
applies_to: Own server
release_own_server: "[[v0.6]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E17-1 Start a server

As a host, I want one command to start it, so that I'm running within minutes.
- A ready-made Docker Compose file starts the server and Postgres.
- A host fills in only the address of the server and the database password. The guide explains both. *(suggested)*
- A wrong or missing setting stops the start with a clear message. *(suggested)*

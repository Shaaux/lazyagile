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

As a host, I want one command to start it, so that I can set it up in minutes.
- A ready-made Docker Compose file starts the server, Postgres and Caddy, which handles HTTPS.
- I only fill in the server's address and the database password. The guide explains both. *(suggested)*
- If a setting is wrong or missing, the server doesn't start and shows a clear message. *(suggested)*

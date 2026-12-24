---
id: E17-10
title: "Be encrypted from the start"
epic: "[[17-running-your-own-server]]"
applies_to: Own server
release_own_server: "[[v0.6]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E17-10 Be encrypted from the start

As a host, I want HTTPS without extra work, so that every server is encrypted.
- Caddy starts along with the server, and gets and renews the certificate automatically. See [[0049-caddy-for-https|ADR-0049]].
- I can use my own certificate instead.

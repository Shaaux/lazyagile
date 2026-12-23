---
id: ADR-0013
title: "HTTPS with JSON, plus a websocket"
status: accepted
date: 2026-12-23
status_note: "The server gets the certificate by itself, see ADR-0027"
tags: [adr, architecture]
---

# ADR-0013: HTTPS with JSON, plus a websocket

**Decision: The app sends actions as JSON over HTTPS. Live updates arrive over an encrypted websocket.**

## Why
- Plain and well known.
- Everything is encrypted.

## Consequences
- Self-hosters need a TLS certificate.

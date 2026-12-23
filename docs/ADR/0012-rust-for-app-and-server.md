---
id: ADR-0012
title: "Rust for app and server"
status: accepted
date: 2026-12-23
tags: [adr, architecture]
---

# ADR-0012: Rust for app and server

**Decision: The app and the server are written in Rust. The TUI uses Ratatui.**

## Why
- One language, so app and server can share code.

## Rejected
| Option | Why not |
|---|---|
| Go with Bubble Tea | Quicker to write, but Rust was preferred |

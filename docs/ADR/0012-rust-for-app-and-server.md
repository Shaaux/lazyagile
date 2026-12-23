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
- App and server can share code in one language.

## Rejected
| Option | Why not |
|---|---|
| Go with Bubble Tea | Quicker to write, but we preferred Rust |

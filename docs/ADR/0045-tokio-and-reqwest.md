---
id: ADR-0045
title: "Do network requests with tokio and reqwest"
status: accepted
date: 2026-12-24
tags: [adr, libraries, architecture]
---

# ADR-0045: Do network requests with tokio and reqwest

**Decision: The app and the server run on tokio and send their requests with reqwest.**

## Why
- The screen keeps responding while a request waits.
- The app and the server share the code for the git providers.

## Rejected
| Option | Why not |
|---|---|
| Threads and ureq | Fewer packages (31 instead of 88), but the web server needs tokio anyway |
| tokio and hyper | We would write redirects, proxies and time limits ourselves |

## Consequences
- Asynchronous Rust is harder to read.
- Encrypted connections use rustls, so the system's OpenSSL version doesn't matter.

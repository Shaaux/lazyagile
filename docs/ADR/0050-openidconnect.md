---
id: ADR-0050
title: "Sign people in with openidconnect"
status: accepted
date: 2026-12-24
tags: [adr, libraries, security]
---

# ADR-0050: Sign people in with openidconnect

**Decision: The server handles single sign-on with openidconnect, and sign-in through git providers with oauth2, which comes with it.**

## Why
- It does the checks of the OpenID Connect standard. Forgetting one would let the wrong person in.

## Rejected
| Option | Why not |
|---|---|
| oauth2 and jsonwebtoken | Fewer packages, but we would write those checks ourselves |
| A separate program, such as Keycloak | One more program for every host to run |

## Consequences
- It uses a version of rsa with [a known weakness](https://rustsec.org/advisories/RUSTSEC-2023-0071.html) that can leak a private key. openidconnect only checks signatures with public keys, so cargo-deny gets an exception until it updates. We never sign with rsa ourselves.

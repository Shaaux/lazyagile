---
id: ADR-0044
title: "Forgejo: sign in with the browser, work with a limited token"
status: accepted
date: 2026-12-24
refines: ADR-0021
tags: [adr, architecture, security, git]
---

# ADR-0044: Forgejo: sign in with the browser, work with a limited token

**Decision: On our own server, the browser shows who you are, and the server doesn't keep that sign-in. The first time you branch or review, the app asks for an access token with limited rights.**

## Context
- Forgejo can't limit a browser sign-in, so keeping it would give the server full rights to your account.

## Rejected
| Option | Why not |
|---|---|
| Only the browser | The server would hold full rights |
| Only a token | Everyone must make one before they can start, also people who never touch code |

## Consequences
- People who work with code on Forgejo take one extra step.
- The app warns two weeks before the token expires, if it has an end date.
- Merging and commenting need the token too. With Jira there is no server, so the app asks for a limited token when you connect the code.

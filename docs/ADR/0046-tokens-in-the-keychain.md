---
id: ADR-0046
title: "Keep the app's tokens with keyring-core"
status: accepted
date: 2026-12-24
tags: [adr, libraries, security]
---

# ADR-0046: Keep the app's tokens with keyring-core

**Decision: The app keeps tokens in the system's keychain through keyring-core. Without a keychain it uses a file that only you can read, after asking you once.**

## Why
- We add only the parts for macOS and Linux: 46 packages on Linux.
- A computer you reach over SSH often has no keychain, and neither does WSL by default.

## Rejected
| Option | Why not |
|---|---|
| keyring | Picks the keychain for us, but brings 100 packages on Linux |
| Only a file | Not encrypted, and it can end up in a backup |

## Consequences
- We write a little more code to set it up.
- In the file, tokens are less safe than in a keychain.

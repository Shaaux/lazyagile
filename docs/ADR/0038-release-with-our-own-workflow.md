---
id: ADR-0038
title: "Release with our own workflow"
status: accepted
date: 2026-12-24
tags: [adr, tools, distribution]
---

# ADR-0038: Release with our own workflow

**Decision: Our own GitHub Actions workflow builds and publishes each release when a version tag is pushed.**

## Why
- The release holds our most powerful keys. We can read a short workflow in full, and it only uses GitHub's own actions.

## Rejected
| Option | Why not |
|---|---|
| dist | Less to maintain, but it generates 351 lines in which zizmor found serious problems |
| GoReleaser | Moves to a Homebrew format where macOS blocks apps without Apple's paid signature |
| By hand | Nobody can check what went into a build |

## Consequences
- We write and maintain the Homebrew step. It needs a second repository, `homebrew-tap`.
- We don't pay for Apple's signature for now, so macOS warns about downloads made in a browser.

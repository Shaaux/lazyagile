---
title: Releasing
status: draft
date: 2026-12-24
tags: [process]
---

# Releasing

Pushing a version tag starts the release workflow ([[0038-release-with-our-own-workflow|ADR-0038]]). It builds the app for Linux and macOS, waits until Shaaux approves, and then publishes on GitHub and Homebrew.

## A new version
1. Pick the number with [Semantic Versioning](https://semver.org/). A version to try first ends in `-rc.1`. It is marked as a pre-release on GitHub, and Homebrew doesn't get it.
2. In one pull request, set `version` in `Cargo.toml`, run `cargo check` so that `Cargo.lock` follows, and write `docs/release-notes/v0.1.0.md` for the people who use the app. Update the README too, because every download contains it.
3. After the merge and when every check on `main` has passed, Shaaux pushes the tag:
   ```
   git switch main && git pull --ff-only
   git tag v0.1.0 && git push origin v0.1.0
   ```
4. The workflow stops if the tag isn't on `main`, doesn't match the version or has no notes. It also starts each build once, and starts the Linux builds on an empty system.
5. Shaaux approves the job **Publish on GitHub**. A published release is locked ([[0039-lock-releases-and-prove-their-origin|ADR-0039]]), so this is the last moment to stop.
6. Install it with a download and with Homebrew, and check `lazyagile --version`.

## When it goes wrong
- **Before it is published:** delete the tag and any draft release, fix the problem and push the tag again.
- **After it is published:** release a new patch version. If only the Homebrew job failed, run that job again.

## Checking a download
```
gh attestation verify lazyagile-v0.1.0-x86_64-unknown-linux-musl.tar.gz --repo Shaaux/lazyagile
```

## Settings on GitHub
These aren't in the code, so they are listed here.

| Setting | Value |
|---|---|
| Releases | Immutable |
| Tags `v*` | Only Shaaux can create them, and nobody can move them |
| Environment `release` | Only for tags `v*`, needs approval by Shaaux |
| Environment `homebrew` | Only for tags `v*`, holds the secret `HOMEBREW_TAP_KEY` |
| `homebrew-tap` repository | A deploy key with write access, whose private half is that secret |

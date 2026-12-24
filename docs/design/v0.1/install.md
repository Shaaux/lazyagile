---
title: "Install the app"
release: "[[v0.1]]"
order: 8
stories:
  - "[[E01-1-install-the-app|E01-1]]"
status: draft
date: 2026-12-24
tags: [design, design-note]
---

# Install the app

**Result:** I install one file with a download or Homebrew, and `lazyagile --version` shows its version.

There is no diagram, because the release workflow is a list of steps ([[0038-release-with-our-own-workflow|ADR-0038]]).

## Design
- **Builds**: Linux and macOS, each for x86-64 and ARM (Q-17). The Linux build has no needs of its own, so it runs on every distribution.
- **Download**: one archive per build on the GitHub release, with the program, the license and the README.
- **Homebrew**: our own `homebrew-tap`, filled in by the release workflow.
- **AUR**: follows later, because it takes no new accounts for now ([[0016-installing-and-updating|ADR-0016]]).
- **Commands**: `lazyagile`, `lazyagile teamselect`, `lazyagile --version` and `lazyagile --help`. Anything else shows the help and ends with an error.

## Tests
| Criterion | Test | Level |
|---|---|---|
| Installs both ways | Install each release candidate on a clean Linux and macOS, and start it | end to end |
| Needs nothing else | Start it on an empty Linux image | end to end |
| `--version` | Same as the tag of the release | end to end |

## Questions and assumptions
1. **E01-1 also names the AUR.** Recommended: v0.1 comes out without it, and it is added as soon as the AUR takes new accounts.
2. **An empty repository named `homebrew-tap`** is needed before v0.1 comes out. We can make it when we set up the release method.

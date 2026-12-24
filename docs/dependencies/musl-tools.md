---
name: musl-tools
kind: tool
does: "C compiler for Linux programs that need nothing else on the computer"
why: "reqwest's encryption library is partly written in C, and the release builds for Linux use musl"
license: MIT
packages: 0
instead_of: "Building against the C library of one Linux distribution, which older ones can't run"
approved: 2026-12-24
tags: [dependency]
---

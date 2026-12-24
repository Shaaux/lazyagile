---
name: EmbarkStudios/cargo-deny-action
kind: action
does: "Runs cargo-deny, from its own makers"
why: "Checks vulnerabilities, licenses and sources, see [[0029-check-dependencies-with-cargo-deny|ADR-0029]]"
license: MIT OR Apache-2.0
packages: 0
instead_of: "Installing cargo-deny ourselves, which Dependabot would not update"
approved: 2026-12-24
tags: [dependency]
---

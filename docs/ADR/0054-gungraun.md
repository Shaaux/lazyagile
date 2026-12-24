---
id: ADR-0054
title: "Measure speed with Gungraun"
status: accepted
date: 2026-12-24
tags: [adr, tools, testing]
---

# ADR-0054: Measure speed with Gungraun

**Decision: Gungraun checks the speed of our code on pull requests. A load test of our own with 200 pretend people runs before each release.**

## Why
- Gungraun counts instructions instead of time, so GitHub's shared computers don't change the result.
- The load test measures the real times.

## Rejected
| Option | Why not |
|---|---|
| Criterion | The best known, but time is [too noisy in the cloud](https://bheisler.github.io/post/benchmarking-in-the-cloud) |
| Divan | Simplest to write, but has the same noise |
| Only a load test | A slow screen is noticed just before a release |

## Consequences
- It needs Valgrind or perf installed.
- Fewer instructions doesn't always mean faster.

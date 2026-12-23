---
id: ADR-0035
title: "Stand in for other services with httpmock"
status: accepted
date: 2026-12-24
tags: [adr, tools, testing]
---

# ADR-0035: Stand in for other services with httpmock

**Decision: In tests, httpmock takes the place of Jira and the git providers.**

## Why
- We can test slow, refused and odd answers without a real site.
- It can record real answers, so we can check our stand-in against Jira.

## Rejected
| Option | Why not |
|---|---|
| wiremock | Used more, but no new version since August 2025 |
| mockito | No ready-made way to answer slowly |
| Our own server | We would maintain a web server just for tests |
| Only a real Jira site | Slow, and we can't make it fail |

## Consequences
- It brings 60 packages into the tests. None end up in the app.
- It has one maintainer.

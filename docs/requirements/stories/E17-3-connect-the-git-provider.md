---
id: E17-3
title: "Connect the git provider"
epic: "[[17-running-your-own-server]]"
applies_to: Own server
release_own_server: "[[v0.6]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E17-3 Connect the git provider

As a server admin, I want to connect GitHub, GitLab or Forgejo once, so that it works for everyone.
- The admin picks the organization or group. One server is for one company.
- On GitLab and Forgejo, the server gets an account of its own there, so that it keeps working when people leave.
- GitLab and Forgejo ask for the address, with gitlab.com filled in for GitLab.
- On GitHub it is a GitHub App. See [[0004-github-app-with-webhooks|ADR-0004]].
- The guide says which addresses the provider must reach. *(suggested)*
- Missed messages from the provider are caught up. *(suggested)*

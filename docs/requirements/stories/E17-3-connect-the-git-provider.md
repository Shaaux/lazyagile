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
- I pick the organization or group. Each server is for one company.
- On GitLab and Forgejo, the server has its own account, so that it keeps working when people leave.
- For GitLab and Forgejo, it asks for the address, with gitlab.com filled in for GitLab.
- On GitHub, it uses a GitHub App. See [[0004-github-app-with-webhooks|ADR-0004]].
- The guide says which addresses the provider must reach. *(suggested)*
- The server catches up on messages it missed from the provider. *(suggested)*

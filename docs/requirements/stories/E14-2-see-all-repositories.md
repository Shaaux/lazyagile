---
id: E14-2
title: "See all repositories"
epic: "[[14-development-overview]]"
applies_to: Both
release_jira: "[[v0.5]]"
release_own_server: "[[v0.8]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E14-2 See all repositories

As a team, we want one line per repository, so that we see which one needs a look.
- Open pull requests, cycle time, main branch, production version, merged but not live, vulnerabilities.
- First those that need a look: main branch or last deploy failed, merged work isn't live, or a vulnerability is due within a week. *(suggested)*
- In a shared repository, only pull requests linked to our items count. For teams from the git provider, also those in the folders its CODEOWNERS file gives them.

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

As a team, we want one line per repository, so that we can see which ones need attention.
- Each line shows open pull requests, cycle time, main branch, production version, merged but not live, and vulnerabilities.
- Repositories that need attention come first: the main branch or last deploy failed, merged work isn't live, or a vulnerability is due within a week. *(suggested)*
- In a shared repository, we only count pull requests linked to our items. Teams from the git provider also count those in the folders its CODEOWNERS file gives them.

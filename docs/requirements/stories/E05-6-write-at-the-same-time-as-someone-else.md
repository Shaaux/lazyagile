---
id: E05-6
title: "Write at the same time as someone else"
epic: "[[05-descriptions-and-files]]"
applies_to: Both
release_jira: "[[v0.2]]"
release_own_server: "[[v0.6]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E05-6 Write at the same time as someone else

As a team member, I want to edit a text at the same time as someone else, so that neither of us loses work.
- Lazyagile merges changes to different lines.
- If we changed the same lines, it asks whose version to keep.
- Jira: Lazyagile checks for a newer text just before it saves. If two people save at almost the same moment, the last one still wins without a warning. The other text stays in Jira's history.

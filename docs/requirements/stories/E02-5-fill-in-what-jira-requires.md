---
id: E02-5
title: "Fill in what Jira requires"
epic: "[[02-jira-connection]]"
applies_to: Jira
release_jira: "[[v0.1]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E02-5 Fill in what Jira requires

As a Jira user, I want Lazyagile to ask for required fields, so that I can add or move an item without opening the browser.
- When I add an item, Lazyagile asks for its required fields first. When I move it or change its type, it asks for the ones Jira lists. It leaves out optional fields.
- If Jira only names a required field by refusing the change, Lazyagile shows Jira's message, lets me fill in the field and tries again.
- If I leave the question, nothing changes and Lazyagile keeps what I typed.
- The item's card shows the answers.

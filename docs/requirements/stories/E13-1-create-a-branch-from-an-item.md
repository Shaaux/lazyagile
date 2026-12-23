---
id: E13-1
title: "Create a branch from an item"
epic: "[[13-branches-and-pull-requests]]"
applies_to: Both
release_jira: "[[v0.5]]"
release_own_server: "[[v0.8]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E13-1 Create a branch from an item

As a developer, I want to create a branch from an item, so that I don't have to name and link it myself.
- `b` lists repositories I can push to and searches as I type. Those used in the same epic come first, then the team's, then the rest.
- Lazyagile creates the branch at the provider, with the item's full number and title in its name, such as `feat/WEB-24-accept-invite`, and linked to the item.
- An item can have branches in several repositories, all with the same name.
- Without a connected provider, `b` asks to connect one.

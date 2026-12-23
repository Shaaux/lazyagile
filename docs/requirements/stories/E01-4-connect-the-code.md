---
id: E01-4
title: "Connect the code"
epic: "[[01-installing-and-signing-in]]"
applies_to: Jira
release_jira: "[[v0.5]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E01-4 Connect the code

As a Jira user, I want to connect our code, so that I can use branches and pull requests.
- I can choose GitHub, GitLab or Forgejo. For GitLab and Forgejo it asks for the address, with gitlab.com filled in for GitLab.
- I sign in with my own account, because I approve, merge and comment in my own name. This also works over SSH. If the provider needs an access token, it asks for one.
- I can change the connection in the settings.
- A team without code can skip this and connect later. Until then, Lazyagile shows nothing about code.

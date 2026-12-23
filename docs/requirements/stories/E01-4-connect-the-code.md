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

As a Jira user, I want to say where our code is, so that branches and pull requests work too.
- GitHub, GitLab and Forgejo can be chosen. GitLab and Forgejo ask for the address, with gitlab.com filled in for GitLab.
- I sign in there as myself, because approving, merging and commenting happen in my name. It also works over SSH. Where the provider needs an access token, it asks for that.
- The connection can be changed in the settings.
- A team without code can skip this and connect later. Until then nothing about code is shown.

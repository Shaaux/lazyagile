---
id: E01-5
title: "Sign in to our server"
epic: "[[01-installing-and-signing-in]]"
applies_to: Own server
release_own_server: "[[v0.6]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E01-5 Sign in to our server

As a team member, I want to sign in with an account I already have, so that I don't need a new password.
- It asks for the server's address. `lazyagile login <address>` skips that question.
- I sign in with GitHub, GitLab, Forgejo or single sign-on, whichever the server uses.
- Only members of the company's organization, group or subgroups there can sign in, or anyone single sign-on accepts. Single sign-on uses OpenID Connect.
- I sign in through the browser. Over SSH it shows an address I can open on any computer.
- With single sign-on, I can connect a git provider right away or later. If Lazyagile already knows that git account, it merges the two into one person with all their work.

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

As a team member, I want to sign in with an account I already have, so that there is no new password.
- It asks for the address of the server. `lazyagile login <address>` skips that question.
- GitHub, GitLab, Forgejo or single sign-on, whichever the server has connected.
- Only members of the company's organization or group there, or of one of its subgroups, can sign in, or anyone the single sign-on lets through. Single sign-on is OpenID Connect.
- Signing in happens in the browser. Over SSH it shows an address to open on any computer.
- With single sign-on, a git provider can be connected right away or later. If Lazyagile knows that git account already, the two become one person with all their work.

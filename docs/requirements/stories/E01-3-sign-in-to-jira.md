---
id: E01-3
title: "Sign in to Jira"
epic: "[[01-installing-and-signing-in]]"
applies_to: Jira
release_jira: "[[v0.1]]"
status: draft
date: 2026-12-23
tags: [requirements, story]
---

# E01-3 Sign in to Jira

As a Jira user, I want to sign in with my own API token, so that I have the same rights as in Jira.
- It asks for the site address, the Atlassian email, the token and its expiry date, because Jira doesn't provide that date. *(last one suggested)*
- The token is never shown, not even while I type it.
- If signing in fails, a message says whether the problem is the address, or the email or token. Jira doesn't tell us which of those two is wrong. *(suggested)*
- Jira can send the same error for a wrong token as for a change I'm not allowed to make. Lazyagile therefore checks my account before it asks me to sign in again.

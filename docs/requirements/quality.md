---
id: Q
title: "Quality requirements"
status: draft
date: 2026-12-23
tags: [requirements]
---

# Quality requirements

These apply to every epic. The prototype covers none of them, so everything without a link to an ADR is *(suggested)*, including the numbers. For Q-17, the operating systems are decided but the processors are not.

## Security
- **Q-1** All traffic between computers is encrypted, and plain HTTP isn't an option. See [[E17-10-be-encrypted-from-the-start|E17-10]]. ([[0013-https-json-and-a-websocket|ADR-0013]])
- **Q-2** Lazyagile stores no passwords. ([[0021-identity-and-teams-from-a-provider|ADR-0021]])
- **Q-3** The app keeps tokens in the system's keychain, or in a file only the user can read.
- **Q-4** Tokens and secrets never appear in logs, error messages or command history.
- **Q-5** The server encrypts other people's tokens, and asks the provider for as few rights as possible.
- **Q-6** The server checks the user, team and role on every request.
- **Q-7** The server only accepts messages from a git provider with a valid signature, or with the shared secret if GitLab is too old to sign.
- **Q-8** Text from others can't control the terminal, because the app removes control characters before showing it.
- **Q-9** Only `http` and `https` links open. Lazyagile never runs attachments.
- **Q-10** We check the dependencies for known vulnerabilities before every release.

## Speed
Measured on an ordinary laptop in a 120 by 34 window, with 50 ms to the server.
- **Q-11** A key press shows its result within 50 ms, and the app saves in the background.
- **Q-12** The app opens Home within one second on our own server, and three on Jira.
- **Q-13** These times also hold for a team with 10,000 items.
- **Q-14** One small server (2 cores, 2 GB) handles 200 people at once.

## Reliability
- **Q-15** When two people change the same item, nobody loses a change without being told. Jira can't guarantee this for texts and settings saved at almost the same moment, see [[E05-6-write-at-the-same-time-as-someone-else|E05-6]].
- **Q-16** After a crash the terminal still works, and a message says where to report it.

## Compatibility
- **Q-17** The app runs on Linux and macOS, and on Windows through WSL, on x86-64 and ARM.
- **Q-18** It works in every terminal with a Nerd Font, including over SSH and in tmux.
- **Q-20** It only supports Jira Cloud.

## Open source
- **Q-21** Every dependency has a license that fits the AGPL. ([[0018-open-source-under-agpl|ADR-0018]])
- **Q-22** We write guides for users and hosts before 1.0.
- **Q-23** Lazyagile sends no usage data to anyone.

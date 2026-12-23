---
id: Q
title: "Quality requirements"
status: draft
date: 2026-12-23
tags: [requirements]
---

# Quality requirements

These apply to every epic. None of them is in the prototype, so everything without a link to an ADR is *(suggested)*, numbers included. Which systems the app runs on (Q-17) is decided, the processors are not.

## Security
- **Q-1** All traffic is encrypted. No plain HTTP, not even as an option. See [[17-running-your-own-server#E17-10 Be encrypted from the start|E17-10]]. ([[0013-https-json-and-a-websocket|ADR-0013]])
- **Q-2** Lazyagile stores no passwords. ([[0021-identity-and-teams-from-a-provider|ADR-0021]])
- **Q-3** Tokens on the user's computer are kept in the system's keychain, or in a file only the user can read.
- **Q-4** Tokens and secrets are never in logs, error messages or command history.
- **Q-5** The server stores tokens of others encrypted, and asks the provider for the fewest rights that work.
- **Q-6** The server checks every request: who it is, in which team, with which role.
- **Q-7** Messages from a git provider are only accepted with a valid signature, or the shared secret on a GitLab too old to sign.
- **Q-8** Text from others can't control the terminal: control characters are removed before showing.
- **Q-9** Links open only `http` and `https`. Attachments are never run.
- **Q-10** Every release is checked for known vulnerabilities in dependencies.

## Speed
Measured on an ordinary laptop in a 120 by 34 window, with 50 ms to the server.
- **Q-11** A key press shows its result within 50 ms. Saving happens behind it.
- **Q-12** The app opens on Home within one second on our own server, and three on Jira.
- **Q-13** It stays that fast with 10,000 items in a team.
- **Q-14** One small server (2 cores, 2 GB) carries 200 people at once.

## Reliability
- **Q-15** Two people changing the same item never lose a change without being told.
- **Q-16** A crash leaves the terminal usable, and says where to report it.

## Compatibility
- **Q-17** The app runs on Linux and macOS, and on Windows through WSL. On x86-64 and ARM.
- **Q-18** It works in every terminal with a Nerd Font, also over SSH and in tmux.
- **Q-20** Jira Cloud only.

## Open source
- **Q-21** Every dependency has a license that fits the AGPL. ([[0018-open-source-under-agpl|ADR-0018]])
- **Q-22** There are guides for users and hosts, written before 1.0.
- **Q-23** Lazyagile sends no usage data to anyone.

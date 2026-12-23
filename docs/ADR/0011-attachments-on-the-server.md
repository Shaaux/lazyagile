---
id: ADR-0011
title: "Attachments live on the server, shown as file names"
status: accepted
date: 2026-12-22
tags: [adr, attachments]
---

# ADR-0011: Attachments live on the server, shown as file names

**Decision: Images and videos in descriptions are stored on the Lazyagile server and shown as an icon and file name. Images open fullscreen in the terminal where it supports them, otherwise in the image viewer. Videos open in a normal player.**

## Why
- The whole team can open them.
- Works in every terminal.

## Rejected
| Option | Why not |
|---|---|
| Video inside the terminal | Heavy, and likely choppy over SSH |

## Consequences
- Lazyagile reads images from the clipboard itself; a file path is the backup.
- Self-hosters must back up files as well as the database.

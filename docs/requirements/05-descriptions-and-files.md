---
id: E05
title: "Descriptions and files"
status: draft
applies_to: [Both]
date: 2026-12-23
tags: [requirements, epic]
---

# E05 Descriptions and files

Text, links, pictures and videos on items and epics.

## E05-1 Write a description
**Both.** As a team member, I want to write and change descriptions, so that the item explains itself.
- `d` edits, `ctrl+s` saves, `ctrl+x` leaves and asks when something changed.
- `ctrl+e` opens it in my own editor.
- Jira: formatting that Lazyagile can't show is kept when someone saves. *(suggested)*

## E05-2 Open links
**Both.** As a team member, I want to open links from the keyboard, so that a design is one key away.
- An address works as it is, or as `[name](address)`.
- `enter` on the card or a click opens it, and `o` opens it from a list.
- An item or pull request number in a text opens too.

## E05-3 Add pictures and videos
**Both.** As a reporter, I want to paste a screenshot or video, so that others see what I mean.
- Pasting reads the clipboard. `ctrl+o` takes a file path instead.
- The text shows an icon and the file name.
- Other kinds of files are refused with a message.
- Jira: they are attached to the item and listed under the text.

## E05-4 View pictures and videos
**Both.** As a team member, I want to open a picture without leaving the terminal, so that I stay in my work.
- A picture fills the terminal where that is possible, otherwise it opens in the picture viewer. See [[0011-attachments-on-the-server|ADR-0011]].
- `h l` goes to the next one, and `o` opens the picture viewer.
- A video opens in the normal player.

## E05-5 Remove a file
**Both.** As a team member, I want to take a file off an item, so that a wrong screenshot disappears.
- `x` while viewing removes it, and `u` brings it back. Not on Jira: [[02-jira-connection#E02-12 Know what Jira can't undo|E02-12]].

## E05-6 Write at the same time as someone else
**Both.** As a team member, I want nobody's text to be lost, so that we can edit together.
- Changes in different lines are joined.
- Changes in the same lines ask whose to keep.

---
title: Design
status: draft
date: 2026-12-23
tags: [design]
---

# Design

The whole design is in one working prototype. To try it, download the repository and open [prototype.html](prototype.html) in a browser. Press `?` to see every key.

The prototype uses sample data, doesn't connect to anything and resets when you reload.

## Files

- `prototype.html`: the page. It has no build step.
- `app.js`: the sample data, screens and keys. Most changes go here.
- `test.mjs`: the tests. Run `node test.mjs` after a change. It takes about two minutes.
- `show.mjs`: prints one screen in the terminal, for example `node show.mjs '2l' 80x24`.
- `fonts/`: the letters and icons, with their licenses.

Format changes with [Prettier](https://prettier.io), so diffs stay readable.

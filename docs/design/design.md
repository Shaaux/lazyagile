---
title: Design
status: draft
date: 2026-12-23
tags: [design]
---

# Design

The whole design is one working prototype: [prototype.html](prototype.html). Download the repository and open that file in a browser. `?` shows every key.

It plays with sample data. It connects to nothing and forgets everything when you reload.

## Files

- `prototype.html`: the page. It has no build step.
- `app.js`: the sample data, screens and keys. Most changes happen here.
- `test.mjs`: the checks. Run `node test.mjs` after a change, it takes about two minutes.
- `show.mjs`: prints one screen in the terminal, for example `node show.mjs '2l' 80x24`.
- `fonts/`: the letters and icons, with their licenses.

Format changes with [Prettier](https://prettier.io), so the differences stay readable.

# lazyagile

A keyboard-driven terminal tool for team project management: sprints, epics, user stories, subtasks and issues, without leaving the terminal. Renamed from lazysprint on 2026-12-23, because [a similar terminal app](https://github.com/simobrusch/lazysprint) already uses that name.

## Original idea

- A TUI for managing sprints, epics, user stories and issues.
- Vim keybindings, so the mouse is never needed.
- GitHub/GitLab integration: sync branches and development status, create branches from issues.
- Possibly lazygit integration.

## Decisions so far

Recorded as ADRs: [[xREADME|ADR]].

- **For teams**, not only solo use.
- **Online only.** No offline mode and no CRDTs: merges without conflicts are not always sensible merges (two people moving the same card, deleting an epic while someone adds to it).
- **Connected to Jira, or on your own server.** The Jira connector is built first. On your own server, the TUI is a client with live updates over a websocket.
- **Very easy to self-host**, with the option to offer it as a paid hosted service later.
- **GitHub is an integration**, not the backend.

## Product direction

Added 2026-12-22.

- **Simple, clean and intuitive.** Easy navigation, and simple project and sprint management for each team.
- **Workspace / team at the top of the screen**, for example `acme / platform`: the company, then the team whose sprint is open.
- **Larger corporations too**, not only single teams.

### Later: management view

Not being built now, but the design should leave room for it.

- A zoomed-out level for CEOs, CTOs and similar roles, above the individual teams.
- See how progress is going across the company.
- Plan out a year, like the Plans feature in Jira but much simpler and cleaner.

## Wanted features

### Images and videos in descriptions

Added 2026-12-22. Goes together with editable descriptions that can hold clickable links, for example to a UI design or a video.

**How it should work**

- Paste an image or video into the description of an issue. The description shows an icon and the file name, not the picture itself.
- Click it, or move to it with the keyboard and press `enter`, to open it.

**Suggested approach**

- **Images:** fullscreen in the terminal where it can show real images, otherwise in the normal image viewer.
- **Videos:** in a normal player window by default. The player mpv [can draw video inside a terminal](https://github.com/mpv-player/mpv/blob/master/DOCS/man/vo.rst), but it is heavy and likely to be choppy, especially over SSH.
- **Pasting:** terminals normally only paste text, so Lazyagile reads the image from the clipboard itself. Attaching by file path is the backup.
- **Storage:** files are stored on the Lazyagile server, so the whole team can see them.

**Terminal support for images**

- Yes: kitty, Ghostty, WezTerm, iTerm2, foot and others ([list](https://yazi-rs.github.io/docs/image-preview)).
- No: Alacritty, which is [the default in Omarchy](https://learn.omacom.io/2/the-omarchy-manual/106/terminal). Ghostty, kitty or foot can be installed from the Omarchy menu instead.

This comes from reading the linked pages, not from trying the terminals. Choppy video and reading the clipboard directly are Claude's own judgment, not tested.

### Later: import from Jira

Added 2026-12-23. Not part of the first version.

- When a team moves from Jira to its own Lazyagile server, bring its items, sprints, epics and comments along.

## Architecture sketch

- **Server:** a single binary with Postgres. Self-hosting is one Docker Compose command. The paid service would be the same binary, hosted.
- **Data model:** items belong to a workspace, not a repository, so a non-code epic (e.g. a marketing launch) is just an epic.
- **GitHub App:** an item can link to a branch or PR. Webhooks move cards when PRs merge. The TUI can create a branch from an item.
- **Later:** GitLab through the same integration layer, import from GitHub Issues to ease adoption.
- **To build ourselves:** auth, permissions, the server.

## Why not GitHub Projects as the backend

- Nothing to host means nothing to sell.
- Stuck with GitHub's data model for hierarchy, sprints, fields and reporting (burndown, velocity).
- Every action is an API round trip; Projects v2 is GraphQL-only with rate limits, so a fast TUI needs a local cache.
- No live updates without running a server for webhooks anyway.
- GitHub only; some features are organisation-only.
- Real issues must still live in a repository. Workarounds: an empty planning repo, or draft items (no labels, milestones or notifications).

## Open questions

- Per-project access, which matters for larger teams.
- Before committing to the name: check the domain, GitHub org name and trademarks. `lazyagile` is free on crates.io, npm, PyPI, Homebrew and the AUR (checked 2026-12-23).

## Prior art

Closest to this idea:
- [pinto](https://dev.to/moriturus/pinto-a-git-native-scrum-backlog-and-kanban-board-for-your-terminal-509): Rust, git-native Scrum backlog and kanban in text files.
- [terka](https://github.com/andreymarkinppc/terka): sprints, story points, epics, time tracking.
- [pomban](https://pypi.org/project/pomban/), [kanban-tui](https://docs.rs/crate/kanban-tui/latest/source/README.md): local sprints and kanban.

Clients for existing trackers:
- Jira: [lazyjira](https://github.com/textfuel/lazyjira) (TUI only), [jira-cli](https://github.com/ankitpokhrel/jira-cli) (scriptable commands plus interactive views), [tick](https://github.com/aeswibon/tick), [jiratui](https://pypi.org/project/jiratui/).
- GitHub: [gh-dash](https://github.com/dlvhdr/gh-dash) (PRs and issues, not Projects), [lazydash](https://pkg.go.dev/github.com/0xheartcode/lazydash) (Projects v2 board, table, roadmap), [hog](https://github.com/ondrej-svec/hog).
- Linear: [linear-tui](https://docs.rs/crate/linear-tui/0.1.3) (Rust, includes cycles).

Markdown-file trackers: [Backlog.md](https://github.com/cytrowski/backlog-md), [kanban-md](https://github.com/antopolskiy/kanban-md), [git-issues](https://steviee.github.io/git-issues/).

Gap this project aims at: no tool found combines a real hierarchy, sprints, vim-modal navigation and git branch workflow for a team. This comes from search results, not from trying the tools.

Sync reference: the Obsidian plugin [Relay](https://community.obsidian.md/plugins/system3-relay) uses Yjs CRDTs with a self-hostable server. Considered and rejected for this project.

# lazyagile

A terminal tool, controlled from the keyboard, for managing a team's sprints, epics, user stories, subtasks and issues. It was called lazysprint until 2026-12-23, but [a similar terminal app](https://github.com/simobrusch/lazysprint) already has that name.

## Original idea

- A TUI for managing sprints, epics, user stories and issues.
- Vim keybindings, so you never need the mouse.
- GitHub/GitLab integration: sync branches and development status, create branches from issues.
- Possibly lazygit integration.

## Decisions so far

The [[xREADME|ADRs]] record these.

- It is for teams as well as solo use.
- It works online only, without an offline mode or CRDTs. A merge without conflicts can still be wrong, for example when two people move the same card, or someone deletes an epic while another person adds to it.
- It connects to Jira or to your own server. We build the Jira connector first. On your own server, the TUI is a client with live updates over a websocket.
- It must be very easy to self-host. We may offer a paid hosted service later.
- GitHub is an integration, not the backend.

## Product direction

Added 2026-12-22.

- It should be simple, clean and intuitive, with easy navigation and simple project and sprint management for each team.
- The top of the screen shows workspace / team, for example `acme / platform`: the company, then the team whose sprint is open.
- It should work for larger corporations as well as single teams.

### Later: management view

We aren't building this now, but the design should leave room for it.

- A zoomed-out level for CEOs, CTOs and similar roles, above the individual teams.
- Shows progress across the company.
- Lets them plan a year, like Plans in Jira but much simpler and cleaner.

## Wanted features

### Images and videos in descriptions

Added 2026-12-22. Descriptions are also editable and can hold clickable links, for example to a UI design or a video.

**How it should work**

- Paste an image or video into the description of an issue. The description shows an icon and the file name instead of the picture.
- Click it, or move to it with the keyboard and press `enter`, to open it.

**Suggested approach**

- **Images:** open fullscreen if the terminal can show images, otherwise in the normal image viewer.
- **Videos:** open in a normal player window by default. mpv [can draw video inside a terminal](https://github.com/mpv-player/mpv/blob/master/DOCS/man/vo.rst), but that is heavy and probably choppy, especially over SSH.
- **Pasting:** terminals normally only paste text, so Lazyagile reads the image from the clipboard. You can also attach a file by its path.
- **Storage:** the Lazyagile server stores the files, so the whole team can see them.

**Terminal support for images**

- Yes: kitty, Ghostty, WezTerm, iTerm2, foot and others ([list](https://yazi-rs.github.io/docs/image-preview)).
- No: Alacritty, which is [the default in Omarchy](https://learn.omacom.io/2/the-omarchy-manual/106/terminal). You can install Ghostty, kitty or foot from the Omarchy menu.

This is based on the linked pages; we haven't tried the terminals. Choppy video and reading the clipboard directly are Claude's untested judgment.

### Later: import from Jira

Added 2026-12-23. Not part of the first version.

- A team that moves from Jira to its own Lazyagile server can bring its items, sprints, epics and comments.

## Architecture sketch

- **Server:** a single binary with Postgres, and Caddy for HTTPS. You self-host them with one Docker Compose command. The paid service would host the same binary.
- **Data model:** items belong to a workspace, not a repository, so a non-code epic (e.g. a marketing launch) is just an epic.
- **GitHub App:** an item can link to a branch or PR. Webhooks move cards when PRs merge, and the TUI can create a branch from an item.
- **Git providers:** GitHub, GitLab and Forgejo, through one integration layer.
- We build auth, permissions and the server ourselves.

## Why not GitHub Projects as the backend

- We would have no hosting to sell.
- We would be stuck with GitHub's data model for hierarchy, sprints, fields and reporting (burndown, velocity).
- Every action is an API round trip. Projects v2 only has a GraphQL API with rate limits, so a fast TUI needs a local cache.
- Live updates need a server for webhooks anyway.
- It only works with GitHub, and some features are only for organisations.
- Real issues still have to be in a repository. The workarounds are an empty planning repo or draft items, which have no labels, milestones or notifications.

## Open questions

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

We found no tool that combines a real hierarchy, sprints, vim-modal navigation and a git branch workflow for a team. That is based on search results; we haven't tried the tools.

We also considered syncing like the Obsidian plugin [Relay](https://community.obsidian.md/plugins/system3-relay), which uses Yjs CRDTs with a self-hostable server, and rejected it.

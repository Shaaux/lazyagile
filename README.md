# Lazyagile

A terminal app for managing sprints, epics, stories and bugs from the keyboard. It will work with Jira or with a server you host yourself.

> [!NOTE]
> There is nothing to install yet. I'm still designing Lazyagile, so this repository only has requirements, decisions and a prototype. Code comes after the architecture.

## Why I'm building it

I'm using this project to test how efficient a workflow I can build for designing a whole piece of software with AI, using my own ability to guide it and set up workflows, and the latest features from Anthropic. I want to push AI to its limits and find out what it can really do.

I make the decisions and review the changes. You can also read [how the agents work](docs/agent-workflow.md).

## What it will do

- You use Vim keys on every screen and never need the mouse.
- It connects to Jira Cloud, or to a server you host with Postgres if you don't want Jira.
- It has a board, a backlog, subtasks and a timeline of epics. A team that doesn't use sprints can turn them off and keep the board.
- You can create a branch from an item, then review and merge its pull request, and the item moves. This works with GitHub, GitLab and Forgejo.
- On your own server, teams can send work to each other.

I plan to support Linux, macOS, and Windows through WSL. The app and server will be in Rust, with [Ratatui](https://ratatui.rs) for the screens.

## Status

| Stage | State |
|---|---|
| Requirements | First version written |
| Prototype of every screen | Done, open to changes |
| Tools, and a test against a real Jira site | In progress |
| Architecture and technical design | Not started |
| Code | Not started |

The first release, v0.1, will let you sign in to Jira, read your board and move cards. Jira comes first, and your own server from v0.6. I haven't set any dates.

## Read more

- [Design](docs/design/design.md): a prototype of every screen that you can try in a browser, with sample data
- [Development plan](docs/development-plan.md): the stages, and what has to be ready before I write code
- [Releases](docs/requirements/releases): what each version adds, from v0.1 to v1.0
- [User stories](docs/requirements/stories): what 1.0 must do, one note per story
- [Not in 1.0](docs/requirements/not-in-1.0.md): what I left out and why
- [Decisions](docs/ADR): a short note on each of the larger choices

The `docs` folder is an [Obsidian](https://obsidian.md) vault. GitHub can't show its overview tables or `[[note]]` links. To see them, clone the repository and open `docs` as a vault.

## Contributing

If you find a problem or have an idea, [open an issue](https://github.com/Shaaux/lazyagile/issues). I will fix reported problems, but I won't accept pull requests until v1.0 is released. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Security

Please report vulnerabilities privately, as described in [SECURITY.md](SECURITY.md).

## License

[AGPL-3.0](LICENSE). You can use, change and host Lazyagile freely. If you offer a changed version to others, including over a network, you must share your changes under the same license.

Lazyagile is not affiliated with Atlassian. Jira is a trademark of Atlassian.

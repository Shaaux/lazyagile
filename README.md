# Lazyagile

Manage sprints, epics, stories and bugs from the terminal, entirely by keyboard. Lazyagile will work with Jira, or with a server you host yourself.

> [!NOTE]
> **Nothing to install yet.** Lazyagile is being designed, and this repository holds the requirements, decisions and a prototype. Code comes after the architecture.

## Why I'm building it

I'm using this project to test how efficient a workflow I can build for designing a whole piece of software with AI, using my own ability to guide it and set up workflows, and the latest features from Anthropic. I want to push AI to its limits and find out what it can really do.

I make the decisions and review the changes. [How the agents work](docs/agent-workflow.md) is written down too.

## What it will do

- **Everything by keyboard.** Vim keys on every screen, and never a need for the mouse.
- **Jira or your own server.** Use it as a client for Jira Cloud, or host your own server with Postgres and leave Jira out.
- **Sprints, or no sprints.** Board, backlog, epics on a timeline and subtasks. A team can also turn sprints off and keep the board running.
- **From item to merged code.** Create a branch from an item, review and merge its pull request, and see the item move. For GitHub, GitLab and Forgejo.
- **Several teams.** On your own server, teams can send work to each other.

It is planned for Linux and macOS, and for Windows through WSL. App and server will be written in Rust, with [Ratatui](https://ratatui.rs) for the screens.

## Where it stands

| Stage | State |
|---|---|
| Requirements | First version written |
| Prototype of every screen | Done, open to changes |
| Tools, and a test against a real Jira site | In progress |
| Architecture and technical design | Not started |
| Code | Not started |

The first release, v0.1, will let you sign in to Jira, read your board and move cards. Jira comes first, your own server from v0.6. There are no dates.

## Read more

- [Design](docs/design/design.md): a prototype of every screen, with sample data, to try in a browser
- [Development plan](docs/development-plan.md): the stages, and what has to be ready before the first code
- [Releases](docs/requirements/releases): what each version adds, from v0.1 to v1.0
- [User stories](docs/requirements/stories): what 1.0 must do, one note per story
- [Not in 1.0](docs/requirements/not-in-1.0.md): what is left out, and why
- [Decisions](docs/ADR): the larger choices, one short note each

The `docs` folder is an [Obsidian](https://obsidian.md) vault. GitHub doesn't show its overview tables, or links written as `[[note]]`. To see those, clone the repository and open `docs` as a vault.

## Contributing

Found a problem, or have an idea? [Open an issue](https://github.com/Shaaux/lazyagile/issues). I will fix things that are reported there, but I won't be accepting pull requests until v1.0 is released. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Security

Please report a vulnerability in private, as described in [SECURITY.md](SECURITY.md).

## License

[AGPL-3.0](LICENSE). You can use, change and host Lazyagile freely. If you offer a changed version to others, also over a network, you share your changes under the same license.

Lazyagile is not affiliated with Atlassian. Jira is a trademark of Atlassian.

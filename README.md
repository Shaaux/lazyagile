# Lazyagile

A terminal app for managing sprints, epics, stories and bugs from the keyboard. It works with Jira Cloud, and later also with a server you host yourself.

> [!NOTE]
> v0.1 is written but not released yet, because I'm still trying it out on a real Jira site. Until it's on the [releases page](https://github.com/Shaaux/lazyagile/releases), you can build it from source. The v0.0.1-rc.1 download there only tested how I publish releases, and all it can do is show its version.

## Install

You need Linux, macOS, or Windows with WSL. The icons on the cards come from a [Nerd Font](https://www.nerdfonts.com), so set your terminal to use one. The window has to be at least 60 columns wide and 20 rows high.

### From source

Install Git, [Rust with rustup](https://rustup.rs) and a C compiler. On Debian or Ubuntu the compiler is in the package `build-essential`, and on macOS you get it with `xcode-select --install`. Then run:

```sh
git clone https://github.com/Shaaux/lazyagile.git
cd lazyagile
cargo install --locked --path crates/lazyagile
```

The first build downloads the right version of Rust and takes a few minutes. To update later, run `git pull` in that folder and then the last command again.

### With Homebrew, from v0.1

```sh
brew install shaaux/tap/lazyagile
```

### As a download, from v0.1

Each release will have an archive for Linux and macOS, for both Intel and ARM processors. Unpack it and move `lazyagile` to a folder in your `PATH`, such as `/usr/local/bin`. I don't pay Apple to sign the app, so macOS may refuse to open it if you download it with a browser. Homebrew avoids that.

## Sign in to Jira

Run `lazyagile`. The first time, it asks for:

1. The address of your Jira site, such as `acme.atlassian.net`. Jira Data Center doesn't work.
2. The email of your Atlassian account.
3. An API token. Make one on [Atlassian's token page](https://id.atlassian.com/manage-profile/security/api-tokens) with **Create API token**, not the kind with scopes.
4. The day the token expires, such as `2027-03-01`. You choose it when you make the token.

After that you pick a board, and Lazyagile opens it again next time. Your token goes into your computer's keychain. If there is no keychain, which is common in WSL and over SSH, Lazyagile asks if it may save the token in a file that only you can read.

## Keys

| Key | What it does |
|---|---|
| `j` `k` | Next or previous card |
| `h` `l` | Column to the left or right |
| `enter` | Open the card |
| `H` `L` | Move the card to the column on the left or right |
| `J` `K` | Move the card down or up |
| `m` | Move the card to a status, a sprint or the backlog |
| `z` | Hide or show subtasks |
| `S` | Pick another board |
| `q` | Go back |
| `ctrl-c` | Quit |

Press `?` in the app to see all of them. You can only move cards if Jira allows you to.

## Why I'm building it

I'm using this project to test how efficient a workflow I can build for designing a whole piece of software with AI, using my own ability to guide it and set up workflows, and the latest features from Anthropic. I want to push AI to its limits and find out what it can really do.

I make the decisions and review the changes. You can also read [how the agents work](docs/agent-workflow.md).

## What works, and what comes later

In v0.1 you can sign in to Jira, read a board, open a card to read its description, details, subtasks, links and newest comment, and move cards. You can't create or edit items yet.

| Release | What it adds |
|---|---|
| v0.2 | Search, and creating, editing, commenting on and closing items |
| v0.3 | The backlog, planning sprints, and epics |
| v0.4 | A home screen with your work and who is waiting for you, files, and time spent |
| v0.5 | Branches and pull requests on GitHub, GitLab and Forgejo |
| v0.6 to v0.8 | The same without Jira, on your own server with Postgres |
| v0.9 | Sending work to another team, on your own server |
| v1.0 | Nothing new, only testing, fixes and guides |

I design and build one release at a time, and I haven't set any dates. The app is in Rust and uses [Ratatui](https://ratatui.rs) for the screens. The server will be in Rust too.

## Read more

- [Design](docs/design/design.md): a prototype of every screen that you can try in a browser, with sample data
- [Development plan](docs/development-plan.md): the stages, and what has to be ready before I build a release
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

---
id: E01
title: "Installing and signing in"
status: draft
date: 2026-12-23
tags: [requirements]
---

# E01 Installing and signing in

From nothing to your team's board.

## E01-1 Install the app
**Both.** As a user, I want to install Lazyagile the way I install my other tools, so that I can start right away.
- It installs from a download, Homebrew and the AUR.
- The installed app needs nothing else on the computer. *(suggested)*
- `lazyagile --version` shows which version runs. *(suggested)*

## E01-2 Choose where the work is kept
**Both.** As a new user, I want to choose Jira or our own server at the first start, so that I see my team's real work.
- The first start asks one question at a time, and `q` goes one step back.
- The choice can be changed later.
- Nothing has to be installed or hosted for Jira.

## E01-3 Sign in to Jira
**Jira.** As a Jira user, I want to sign in with my own API token, so that I can do exactly what I can do in Jira.
- It asks for the site address, the Atlassian email, the token and until when the token works, because Jira doesn't tell. *(last one suggested)*
- The token is never shown while typing, or later.
- A wrong address, email or token gives a message that says which part is wrong, when Jira tells us. *(suggested)*

## E01-4 Connect the code
**Jira.** As a Jira user, I want to say where our code is, so that branches and pull requests work too.
- GitHub, GitLab and Forgejo can be chosen. GitLab and Forgejo ask for the address, with gitlab.com filled in for GitLab.
- I sign in there as myself, because approving, merging and commenting happen in my name. It also works over SSH. Where the provider needs an access token, it asks for that.
- The connection can be changed in the settings.
- A team without code can skip this and connect later. Until then nothing about code is shown.

## E01-5 Sign in to our server
**Own server.** As a team member, I want to sign in with an account I already have, so that there is no new password.
- It asks for the address of the server. `lazyagile login <address>` skips that question.
- GitHub, GitLab, Forgejo or single sign-on, whichever the server has connected.
- Only members of the company's organization or group there can sign in, or anyone the single sign-on lets through. Single sign-on is OpenID Connect.
- Signing in happens in the browser. Over SSH it shows an address to open on any computer.
- With single sign-on, a git provider can be connected right away or later. If Lazyagile knows that git account already, the two become one person with all their work.

## E01-6 Pick a team
**Both.** As someone in several teams, I want to pick the one I work in, so that Lazyagile opens there every time.
- The choice stays until I pick another, with `S` or `lazyagile teamselect`.
- In only one team, nothing is asked.
- On Jira a team is a board, shown with its columns and whether it uses sprints.
- Own server: a company without teams at its git provider gets one team for everyone. Once it has real teams, this one is treated like a team that disappeared, see [[16-teams-people-and-settings#E16-1 Get teams from the git provider|E16-1]]. *(second part suggested)*
- Own server: someone in no team is told so, and gets in as soon as an admin adds them.

## E01-7 Sign out or switch account
**Both.** As a user, I want to sign out, so that someone else can use this computer.
- `:signout`, or my own row in the settings.
- Afterwards no team data is visible, or left on the computer. *(second part suggested)*

## E01-8 Renew the token in time
**Jira.** As a Jira user, I want a warning before my token expires, so that I am never locked out by surprise.
- Two weeks before, it shows under Needs you, and enter asks for the new token and its date.
- The settings show until when the token works.
- The same goes for an access token of the git provider.

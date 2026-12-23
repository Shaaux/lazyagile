---
id: E13
title: "Branches and pull requests"
status: draft
applies_to: [Both]
date: 2026-12-23
tags: [requirements, epic]
---

# E13 Branches and pull requests

From item to merged code, on GitHub, GitLab and Forgejo. See [[0025-github-gitlab-and-forgejo|ADR-0025]]. Everything uses the provider's own words: a merge request on GitLab.

## E13-1 Create a branch from an item
**Both.** As a developer, I want a branch from the item, so that name and link are right by themselves.
- `b` lists repositories I can push to and searches as I type. First those used in the same epic, then the team's, then the rest.
- The branch is created at the provider, with the item's full number and title in its name, such as `feat/WEB-24-accept-invite`, and linked to the item.
- An item can have branches in several repositories, all with the same name.
- Without a connected provider, `b` asks to connect one.

## E13-2 Manage branches
**Both.** As a developer, I want to link, rename and unlink branches, so that the item stays right.
- A branch with the item's full number in its name, prefix included, links itself.
- `b` also links an existing branch, and renames one that has no open pull request. GitLab can't rename, so there Lazyagile makes a new branch and deletes the old one.
- A branch without a pull request shows as "branch only".

## E13-3 See pull requests by whose turn it is
**Both.** As a team member, I want all our open pull requests in one list, so that none is forgotten.
- Groups: waiting for a reviewer, waiting for the author, ready to merge. One that needs no approval is ready once its checks pass. Across all repositories, longest waiting first.
- Each shows its item, who it waits for and for how long.
- Updates from bots are folded into one row.

## E13-4 Judge a pull request
**Both.** As a reviewer, I want one page per pull request, so that I can decide without searching.
- Checks, size, conflicts, reviewer, comments and its item.
- `o` opens it in the browser. `b` checks it out in my local folder of that repository.
- Lazyagile finds the folder by its git address, below a folder I choose once. With unsaved changes there, it refuses and says so. *(suggested)*

## E13-5 Review
**Both.** As a reviewer, I want to approve or ask for changes, so that the author can go on.
- `A` approves. `R` asks for changes and needs a text.
- I can't approve my own.
- `w` chooses the reviewer.

## E13-6 Merge
**Both.** As a developer, I want to merge from Lazyagile, so that I don't need the browser.
- `M` asks once, because it can't be undone. It merges the way the repository is set up, and the question names it.
- It refuses with the reason when checks failed or still run, someone asked for changes, there are conflicts, or an approval that the repository requires is missing.

## E13-7 Move the item when its code is merged
**Both.** As a team, we want the card to move by itself, so that the board matches the code.
- When the last pull request merges and no branch is left without one, the item goes to Done. On Jira it makes one move: to Done, or else to the next column Jira allows.
- A merge never brings back a closed item, or one sent to another team.
- Own server: it also works while nobody has the app open. Jira: see [[02-jira-connection#E02-9 Catch up on merges|E02-9]].

## E13-8 Link a pull request to an item
**Both.** As a developer, I want to link a pull request made without an item, so that it counts.
- `e` links it to an item, makes a new task from it, or unlinks it.
- First the items with a branch in that repository, a similar title or the same person.

## E13-9 Nudge someone
**Both.** As an author, I want to remind a reviewer, so that my pull request doesn't lie still.
- `n` nudges whoever it waits for, once per person and pull request per day, whoever sends it.
- It goes away when they review, push or merge. No nudge while checks are running.
- Own server: it shows under their Needs you.
- Jira: it becomes a comment on the pull request that mentions them, and shows the text before sending. It reaches their Needs you as a mention.

## E13-10 Handle bot updates together
**Both.** As a developer, I want to merge dependency updates in one go, so that they don't pile up.
- The last row of the pull request list opens them.
- `A` merges all that passed their checks, `M` merges one. Both ask once.

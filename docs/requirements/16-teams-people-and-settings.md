---
id: E16
title: "Teams, people and settings"
status: draft
date: 2026-12-23
tags: [requirements]
---

# E16 Teams, people and settings

Who is in, what they may do, and how a team works.

## E16-1 Get teams from the git provider
**Own server.** As an admin, I want teams and people from GitHub, GitLab or Gitea, so that I set them up once.
- Changes there arrive by themselves.
- `:teams` lists every team. `x` hides one that is only there for access.

## E16-2 Make teams with single sign-on
**Own server.** As an admin, I want to make teams myself when our sign-in has none, so that we can still work in teams.
- By hand, or from a sign-in group. A team from a group follows the group.
- Everyone who signed in once can be added.
- A team can be renamed and hidden. Deleting needs its name typed, and only works when nothing in it is open.

## E16-3 Give people a role
**Own server.** As an admin, I want three roles, so that not everyone can change everything.
- Admin also changes settings, people and roles. Member plans and changes all work. Reader reads and comments, and gets no work.
- Maintainers at the git provider start as admins.
- Nobody can change their own role.
- The server checks the role on every change, not only the app. *(suggested)*

## E16-4 Use people and rights from Jira
**Jira.** As a Jira admin, I want Lazyagile to follow Jira's people and rights, so that there is nothing extra to manage.
- Lazyagile shows them, and says that they are changed in Jira.

## E16-5 Handle someone leaving
**Own server.** As an admin, I want the open work of someone who leaves to be visible, so that nothing is forgotten.
- Their open items go to nobody, and admins get the list under Needs you.
- Their history and comments stay. *(suggested)*

## E16-6 Manage everyone on the server
**Own server.** As a server admin, I want a list of all people, so that I control who gets in.
- `:everyone` shows their teams and when they were last here.
- Removing someone signs them out everywhere at once, and they can't sign in until let back in.
- Server admins can be added and removed. Nobody can remove themselves.

## E16-7 Change the team's settings
**Both.** As an admin, I want the few settings in one place, so that there is little to learn.
- `,` opens them: sprints or not, length of new sprints, limit per column, points to pick from, vulnerability deadlines.
- Everyone can see them. Only admins change them.
- On Jira, what the board decides is shown but changed in Jira.
- Notifications and my account are my own settings.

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
**Own server.** As a server admin, I want teams and people from GitHub, GitLab or Forgejo, so that I set them up once.
- Changes there arrive by themselves.
- `:teams` lists every team. `x` hides one that is only there for access.

## E16-2 Make teams with single sign-on
**Own server.** As a server admin, I want to make teams myself when our sign-in has none, so that we can still work in teams.
- By hand, or from a sign-in group. A team from a group follows the group.
- Everyone who signed in once can be added.
- A team can be renamed and hidden.

## E16-3 Give people a role
**Own server.** As an admin, I want three roles, so that not everyone can change everything.
- Admin also changes settings, people and roles. Member plans and changes all work. Reader reads and comments, and gets no work.
- Maintainers at the git provider start as admins. Forgejo has no maintainers, so there its admins do.
- Nobody can change their own role.
- Someone who becomes a Reader keeps their open items until they are given away. The admin sees how many.
- The server checks the role on every change, not only the app. *(suggested)*

## E16-4 Use people and rights from Jira
**Jira.** As a Jira admin, I want Lazyagile to follow Jira's people and rights, so that there is nothing extra to manage.
- Lazyagile shows them, and says that they are changed in Jira.

## E16-5 Handle someone leaving
**Own server.** As an admin, I want the open work of someone who leaves to be visible, so that nothing is forgotten.
- Their open items go to nobody, and admins get the list under Needs you.
- Their history and comments stay.

## E16-6 Manage everyone on the server
**Own server.** As a server admin, I want a list of all people, so that I control who gets in.
- A server admin looks after teams, people and sign-in for the whole server, next to the roles in a team. See [[0026-server-admins|ADR-0026]].
- `:everyone` shows everyone's teams and when they were last here.
- Removing someone signs them out everywhere at once, and they can't sign in until let back in.
- Server admins can be added and removed. Nobody can remove themselves.

## E16-7 Change the team's settings
**Both.** As an admin, I want the few settings in one place, so that there is little to learn.
- `,` opens them: sprints or not, length of new sprints, limit per column, points to pick from, vulnerability deadlines.
- Everyone can see them. Only admins change them.
- On Jira, columns, limits, sprints and the way of estimating come from the board, and are changed there.
- On Jira, whoever may change the board counts as admin for the rest. Others get a personal copy, see [[02-jira-connection#E02-10 Keep our settings on the board|E02-10]].
- Notifications and my account are my own settings.

## E16-8 Delete a team
**Own server.** As a server admin, I want to delete a team we made ourselves, so that old ones don't stay around.
- Its name has to be typed, and nothing in it may be open.

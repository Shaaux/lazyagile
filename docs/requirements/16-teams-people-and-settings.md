---
id: E16
title: "Teams, people and settings"
status: draft
applies_to: [Both, Jira, Own server]
date: 2026-12-23
tags: [requirements, epic]
---

# E16 Teams, people and settings

Who is in, what they may do, and how a team works.

## E16-1 Get teams from the git provider
**Own server.** As a server admin, I want teams and people from GitHub, GitLab or Forgejo, so that I set them up once.
- On GitLab a team is a subgroup that has direct members, and those are its people. Other subgroups are no teams.
- Changes there arrive by themselves, within a day where the provider doesn't report them. A team that disappears there is hidden and keeps its work. Server admins see it under Needs you, can open it to answer its Inbox and to send or close its items, and can delete it as in [[16-teams-people-and-settings#E16-8 Delete a team|E16-8]].
- `:teams` lists every team. `x` hides one that is only there for access, or the one for everyone.

## E16-2 Make teams with single sign-on
**Own server.** As a server admin, I want to make teams for people who sign in without a git account, so that they can work in teams too.
- By hand, or from a sign-in group. People join a group's team, or leave it, when their sign-in is checked, at least once a day.
- Everyone who signed in once can be added. Server admins see under Needs you when someone is in no team.
- With a git provider connected too, its teams stay as they are, and own teams come next to them.
- A team can be renamed and hidden.

## E16-3 Give people a role
**Own server.** As an admin, I want three roles, so that not everyone can change everything.
- Admin also changes settings, people and roles. Member plans and changes all work. Reader reads and comments, and gets no work.
- Maintainers at the git provider start as admins. Forgejo has no maintainers, so there the owners of the organization do. In other teams, whoever made the team does. In the one team for everyone, server admins do.
- Server admins can give roles in every team.
- Nobody can change their own role.
- Someone who becomes a Reader keeps their open items until they are given away. The admin sees how many.
- The server checks the role on every change, not only the app. *(suggested)*

## E16-4 Use people and rights from Jira
**Jira.** As a Jira admin, I want Lazyagile to follow Jira's people and rights, so that there is nothing extra to manage.
- Lazyagile shows them, and says that they are changed in Jira.

## E16-5 Handle someone leaving
**Own server.** As an admin, I want the open work of someone who leaves to be visible, so that nothing is forgotten.
- When someone is removed, or leaves a team but can still sign in, their open items go to nobody, and admins get the list under Needs you.
- Their history and comments stay.

## E16-6 Manage everyone on the server
**Own server.** As a server admin, I want a list of all people, so that I control who gets in.
- A server admin looks after teams, people and sign-in for the whole server, next to the roles in a team. See [[0026-server-admins|ADR-0026]].
- `:everyone` shows everyone's teams and when they were last here.
- Removing someone signs them out everywhere at once, and they can't sign in until let back in. Someone whose last way to sign in ends, at the git provider or in single sign-on, is signed out within a day, and gets in again when it is back. Until a server admin, who sees it under Needs you, removes them, they keep their work.
- Server admins can be added and removed. Nobody can remove themselves.

## E16-7 Change the team's settings
**Both.** As an admin, I want the few settings in one place, so that there is little to learn.
- `,` opens them: sprints or not, length of new sprints, limit per column, points to pick from, vulnerability deadlines.
- Everyone can see them. Only admins change them.
- On Jira, columns, limits, sprints and the way of estimating come from the board, and are changed there. The length of new sprints isn't a setting there.
- On Jira, whoever may change the board counts as admin for the rest. Others get a personal copy, see [[02-jira-connection#E02-10 Keep our settings on the board|E02-10]].
- Notifications and my account are my own settings.

## E16-8 Delete a team
**Own server.** As a server admin, I want to delete a team that we made ourselves, that is gone at the git provider, or that was the one for everyone, so that old ones don't stay around.
- Its name has to be typed. Nothing in it may be open, and nothing it sent or received may still wait for an answer.

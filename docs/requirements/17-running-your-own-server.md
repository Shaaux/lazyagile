---
id: E17
title: "Running your own server"
status: draft
applies_to: [Own server]
date: 2026-12-23
tags: [requirements, epic]
---

# E17 Running your own server

For whoever hosts Lazyagile. See [[0003-single-binary-with-postgres|ADR-0003]].

## E17-1 Start a server
**Own server.** As a host, I want one command to start it, so that I'm running within minutes.
- A ready-made Docker Compose file starts the server and Postgres.
- A host fills in only the address of the server and the database password. The guide explains both. *(suggested)*
- A wrong or missing setting stops the start with a clear message. *(suggested)*

## E17-2 Be the first admin
**Own server.** As a host, I want to set the server up from the app, so that nobody else can take it over.
- The server prints a code in its log. Whoever types it becomes the first server admin, and the code stops working.
- Then they connect a git provider, single sign-on or both. At least one is needed.

## E17-3 Connect the git provider
**Own server.** As a server admin, I want to connect GitHub, GitLab or Forgejo once, so that it works for everyone.
- The admin picks the organization or group. One server is for one company.
- On GitLab and Forgejo, the server gets an account of its own there, so that it keeps working when people leave.
- GitLab and Forgejo ask for the address, with gitlab.com filled in for GitLab.
- On GitHub it is a GitHub App. See [[0004-github-app-with-webhooks|ADR-0004]].
- The guide says which addresses the provider must reach. *(suggested)*
- Missed messages from the provider are caught up. *(suggested)*

## E17-4 See changes live
**Own server.** As a team member, I want to see changes from others at once, so that we work on the same board.
- They show within a second. *(suggested)*
- It works the same with several servers side by side.

## E17-5 Update without losing anything
**Own server.** As a host, I want to update by starting a newer version, so that it isn't a project.
- The database is brought up to date by itself. *(suggested)*
- With several servers side by side there is no downtime.
- A failed update leaves the data as it was. *(suggested)*

## E17-7 Back up and restore
**Own server.** As a host, I want a described and tested way to back up, so that I can sleep.
- The guide covers the database, the attachments and the key that protects stored tokens. *(suggested)*
- Restoring on an empty server is tested for every release. *(suggested)*

## E17-8 Choose where files are kept
**Own server.** As a host, I want attachments on disk or in S3-compatible storage, so that it fits what I have.
- Disk is the default. Several servers side by side need S3.
- There is a largest file size, and the host can change it. *(suggested)*

## E17-9 See that it is healthy
**Own server.** As a host, I want to see if the server works, so that I notice before the team does. *(suggested)*
- A health address for monitoring.
- Logs that say what went wrong, without secrets or item texts.

## E17-10 Be encrypted from the start
**Own server.** As a host, I want HTTPS without extra work, so that nobody runs it unprotected.
- The server gets a certificate and renews it by itself. See [[0027-certificate-by-itself|ADR-0027]].
- I can use my own certificate instead.

## E17-11 Repair the sign-in
**Own server.** As a server admin, I want to change how we sign in, so that an expired secret or a new address doesn't lock us out.
- The details of the git provider and single sign-on can be changed at any time.
- When nobody can sign in, or no server admin is left, a command on the server prints a new code, as in [[17-running-your-own-server#E17-2 Be the first admin|E17-2]].

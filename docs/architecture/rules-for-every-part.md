---
title: "Rules for every part"
status: draft
date: 2026-12-24
tags: [architecture]
---

# Rules for every part

Each story follows these, so its own design doesn't repeat them. The numbers point to [[quality|the quality requirements]].

## Errors
- Every error has a kind: no connection, not signed in, not allowed, changed by someone else, refused by a rule, or our own mistake. The app decides what to show from the kind, not from the text.
- A message says what happened and what you can do. What you typed is kept.
- The screen shows a change immediately. If saving fails, the app takes it back and shows a message.
- Changes to the same item are sent one after another. Quitting waits until everything is saved, or warns you if that fails.
- The app asks again after a failed read. It waits a little longer each time, and as long as Jira or the git provider asks for.
- The app gives each change an id. Our server saves each id with the change, so sending it again gives the same answer. Jira and the git providers have no such id, so after an unclear answer Lazyagile first looks whether the change arrived. A new item can take a while to show up in Jira's search. If the app can't find it, it asks you before it sends the item again.
- After a crash the app gives the terminal back in a working state (Q-16).

## Security
- The server checks the person, team and role on every request (Q-6). The app also hides what you may not do, but only to be helpful.
- Tokens are their own type in the code, which can't be printed or logged by accident (Q-4).
- The app keeps tokens in the keychain or a private file (Q-3). The server encrypts every token and secret that it has to read again, also its own, with a key that isn't in the database (Q-5). It stores only a hash of the session tokens it gives out.
- Many tokens stop working once they are renewed. Only one server, or one running app on a computer, renews a token at a time. It saves the new one before using it.
- Text from others is cleaned in one place before it reaches a screen (Q-8). Only `http` and `https` links open (Q-9).
- Messages from the git provider are checked before anything else reads them (Q-7).
- Everything between computers goes over HTTPS (Q-1). Our server only takes requests through Caddy, and its own port isn't open to the outside ([[0049-caddy-for-https|ADR-0049]]). It takes the visitor's address from Caddy and from nobody else.
- If Postgres runs on another computer, the server only connects with encryption, and checks the certificate and the name.
- Sign-in codes and the code for the first admin allow a limited number of tries.

## Two people at once
- Every change says which version it was based on. If the same thing changed in the meantime, the server refuses it and sends the newest version (Q-15). It checks this in the same transaction as the change.
- Jira has no such check. The app reads a text or setting again just before it saves, and looks afterwards whether its change is there. Each setting is saved separately, so two people only collide on the same one.
- A change first locks its items and then raises the team numbers, both in a fixed order, so that two changes can't block each other forever.

## Several servers
- Any server can get the next request. Whatever another server may need is in Postgres, such as a sign-in that isn't finished.

## Logs
- The server writes one line per event to its output, with a number that connects the lines of one request.
- The app only writes a log if you ask for it.
- Logs hold no tokens and no texts from items (Q-4, E17-9). The only exception is the one-time code for the first admin, which stops working after use (E17-2). Nothing is sent to us (Q-23).

## Time
- Times are stored in UTC and shown in your own time zone. Due dates and sprint dates are days without a time.

## Database changes
- The server updates the database when it starts. With several servers, one takes a lock in Postgres and does it, and the others wait.
- Each step is short and runs in one transaction. After a failed step the update stops, and the previous version still works with the database. Moving a lot of data happens afterwards, in small batches.
- During an update, old and new servers run together. Every step must therefore also work with the previous release. A column is only removed when the previous release no longer uses it either. The release that removes it first finishes moving its data.
- A host therefore updates one release at a time.

## Database queries
- Queries go through SeaORM. Our own SQL is only for a specific heavy task that we measured, or for something SeaORM can't express ([[0048-sea-orm|ADR-0048]]). Each such query has a test on a real Postgres.

## Dependencies between parts
- Rules knows nothing about screens, the network or the database, so it can be tested alone.
- Only the connections know what an answer from Jira or a git provider looks like. They translate it to our own types.

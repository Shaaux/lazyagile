---
title: "Architecture"
status: draft
date: 2026-12-24
tags: [architecture]
---

# Architecture

How Lazyagile is built, from the outside in. The [[xREADME|ADRs]] say why. Rules that every part follows are in [[rules-for-every-part]].

## The surroundings
Lazyagile keeps the work in Jira or on our own server, never in both at once.

![Who uses Lazyagile, and what does it connect to?](../x/Diagrams/c4/diagrams/context.svg)

## The programs and stores
There are two programs, both in Rust ([[0012-rust-for-app-and-server|ADR-0012]]) and in the same repository ([[0055-one-repository|ADR-0055]]). A team on Jira only uses the app. A team on our own server uses the app and the server.

![Which programs and stores is Lazyagile made of?](../x/Diagrams/c4/diagrams/containers.svg)

- **With Jira**, the app talks to Jira and the git provider itself, with your own tokens.
- **With our own server**, the app talks to the server for everything except git itself: when you check out a branch, your own git fetches it from the provider. The server talks to the git provider and keeps the tokens for that encrypted. You sign in with your browser, which the picture leaves out.

## Inside the app
All state is in one place, and messages change it ([[0041-one-state-with-messages|ADR-0041]]). Slow work runs in the background on tokio ([[0045-tokio-and-reqwest|ADR-0045]]).

![Which parts does the app have, and who does what?](../x/Diagrams/c4/diagrams/app.svg)

- The app has two interfaces. One is for the work, with Jira or our server behind it. The other is for code, with GitHub, GitLab, Forgejo or our server behind it. The rest of the app doesn't know which one is used, and only asks what it can do.
- Rules and Git connections are shared libraries. The server uses the same ones. The picture of the server leaves Rules out to stay readable.

## Inside the server
The server is one program with several parts. Several servers can run side by side. Requests arrive through [[0047-axum|axum]], and the data goes to Postgres through [[0048-sea-orm|SeaORM]]. In front of it, Caddy handles HTTPS ([[0049-caddy-for-https|ADR-0049]]). It only passes requests on, so the pictures leave it out until [[#What runs where]].

![Which parts does the server have, and who does what?](../x/Diagrams/c4/diagrams/server.svg)

- Work keeps the items, and also the pull requests, deployments and vulnerabilities that the git provider reports. Only Work changes them, and it writes the history with every change ([[0042-tables-with-a-history|ADR-0042]]).
- Live updates checks who is connected, just as API does. When someone is removed or changes teams, every server hears it and closes their connection. Sign-in and teams also reports it to Work, which makes their items unassigned. That line isn't in the picture.
- Every server runs Jobs. A lock in Postgres makes sure that only one server does each job, or handles each message.

## How it behaves

### Loading from Jira
The board comes first, the rest follows in the background ([[0043-jira-data-stays-in-memory|ADR-0043]]). Checks for changes start as soon as the board is there. Each check asks for changes since a little before the previous check started, because Jira's search can lag behind. A check also compares the item numbers on the board, because a deleted item doesn't count as a change. For the backlog and epics that happens every few minutes. For each item, the app ignores data that is older than what it already has, including your own saved change.

*What happens on screen while the work loads from Jira?*
![[load-jira.mmd]]

### Loading from our own server
Home and the board come first here too, in one request. The rest follows in the background. `lazyagile status` works the same as with Jira.

### Signing in to our own server
The browser can be on another computer, so signing in also works over SSH. You type a short code from the terminal in the browser, and the server only accepts the provider's answer in that same browser. This makes it harder for someone to trick you into signing in for them.

*How does someone sign in to our own server?*
![[sign-in.mmd]]

With single sign-on, the server keeps the provider's refresh token encrypted, and uses it daily to check that you still have access. It asks for offline access where the provider has it, because ordinary refresh tokens can end within an hour. Without a working refresh token, you sign in again after a day. That doesn't count as losing access, but server admins see it under Needs you if someone stays away. If the provider can't be reached, or refuses the server itself, nobody is signed out.

On Forgejo the server forgets this sign-in, and asks for a limited token the first time you change something there ([[0044-limited-token-for-forgejo|ADR-0044]]).

### Live updates
Each team counts its changes. The number goes up in the same transaction as the change, so an app can't miss one in between. If several teams see the change, the number of each goes up. Postgres tells the servers which team has a new number ([[0015-live-updates-through-postgres|ADR-0015]]). It also passes on what belongs to one person, such as a new line under Needs you, and who is online. After a lost connection, the app loads those again.

Postgres doesn't keep these messages for a server that lost its connection to it. When such a server is back, it compares the number of every team and checks if everyone connected still has access. It also has their apps load the personal messages again.

*How does a change reach everyone, also after a lost connection?*
![[live-updates.mmd]]

### A merged pull request
The server saves the message from the git provider before it answers, so that a crash doesn't lose it. It remembers which merges it handled, so a merge that is reported twice moves the item once. Git providers don't always send a lost message again, so the server also asks regularly what changed.

With Jira there is no server, so the app looks for merges when someone opens it, and regularly while it is open ([[E02-9-catch-up-on-merges|E02-9]]). It reads the item again, notes on it which move it is about to make, moves it, and then marks the note as finished. If the app stops halfway, the next one finds the note and checks whether the move still has to happen. If two apps do this at almost the same moment, the item can still move twice.

*How does an item move when its pull request is merged?*
![[merged.mmd]]

## What runs where
With Jira, the app on your computer is everything.

**One server** is the normal way to host it. Docker Compose starts everything ([[0003-single-binary-with-postgres|ADR-0003]]). Caddy receives every request, handles HTTPS and passes the request on to our server ([[0049-caddy-for-https|ADR-0049]]). The git provider must be able to reach the server, because it reports merges. The certificate issuer must reach it too, from the internet. Without that, provide your own certificate. Four things have to survive an update: the database, the attachments, the private folder with the key that protects the stored tokens, and Caddy's folder with the certificate.

*What runs where with one server of our own?*
![[one-server.mmd]]

**Several servers** keep working while one is updated. They need S3-compatible storage ([[0017-attachment-storage|ADR-0017]]) and a load balancer. Each server has its own Caddy. The host provides the certificates, and gives every server the same key.

*What runs where with several servers side by side?*
![[several-servers.mmd]]

## Changing the diagrams
- `x/Diagrams/c4/workspace.dsl` holds the C4 model ([[0040-write-the-c4-model-in-structurizr|ADR-0040]]). Run `node draw.mjs` in that folder to draw it again, or `node draw.mjs --check` to see if the pictures are up to date. It needs Docker.
- The UML diagrams are `.mmd` files in `x/Diagrams/architecture/`. Obsidian draws them itself ([[0056-one-file-per-diagram|ADR-0056]]), so there is nothing to draw again.

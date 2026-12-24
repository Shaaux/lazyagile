---
id: ADR-0049
title: "Caddy handles HTTPS for the server"
status: accepted
date: 2026-12-24
amends: ADR-0027
tags: [adr, hosting, security]
---

# ADR-0049: Caddy handles HTTPS for the server

**Decision: Caddy runs beside our server in the same Docker Compose file. It gets and renews the HTTPS certificate, or uses one the host provides.**

## Why
- Very well tested.
- We write no code for certificates.

## Rejected
| Option | Why not |
|---|---|
| rustls-acme | Works inside our server, but has few users and only suits one server |
| instant-acme | Mistakes in our own renewing code would take the server offline |

## Consequences
- Hosts run a third program, next to the server and Postgres. Our Compose file sets its version, so hosts need the new file with each update. A security fix in Caddy means a new release from us.
- Caddy passes requests on without encryption, inside Docker's private network on the same computer. The server's own port is never open to the outside.
- Caddy's folder must survive an update, because the certificate is in it.
- Caddy needs a public domain name, and port 80 or 443 reachable from the internet. Otherwise the host provides a certificate.
- Caddy doesn't notice when a provided certificate is replaced. Our guide has to explain how to load it.
- The server sees every request coming from Caddy, so it takes the visitor's address from what Caddy passes on.

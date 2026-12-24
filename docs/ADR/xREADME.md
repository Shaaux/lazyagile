# Lazyagile: Architecture Decision Records

Each file has one decision, why we made it and what we rejected. Template: `x/Templates/ADR.md`.

**Rules**
- Numbered in order, never renumbered.
- Never edit an accepted ADR's decision. Write a new ADR that supersedes it, and set the old one's `status: superseded` and `superseded_by`.
- Fixing typos and links, trimming and "as built" notes are fine.
- Keep it as short as possible, at most 250 words. Skip empty sections.

**Properties** (frontmatter): `id`, `status` (`proposed` · `accepted` · `superseded` · `deprecated`), `date`, and optionally `superseded`, `superseded_by`, `supersedes`, `amends`, `refines`, `status_note`. Tags: `adr`, plus `deferred`, `temporary` or `not-built` where they apply.

## Index

![[ADR Index.base#All]]

### Open conditions (deferred, temporary, not built)

![[ADR Index.base#Open conditions]]

Other views in [[ADR Index.base|ADR Index]]: *Accepted*, *Superseded*.

---
title: "Sign in and pick a board"
release: "[[v0.1]]"
order: 2
stories:
  - "[[E01-3-sign-in-to-jira|E01-3]]"
  - "[[E01-6-pick-a-team|E01-6]]"
  - "[[E16-4-use-people-and-rights-from-jira|E16-4]]"
status: draft
date: 2026-12-24
tags: [design, design-note]
---

# Sign in and pick a board

**Result:** I sign in to Jira once and pick a board. After that, `lazyagile` opens that board immediately.

## Diagrams
*Which screen opens when I start Lazyagile?*
![[first-screen.mmd]]

If Jira doesn't answer, or refuses the token, the app follows the connection diagram in [[load-and-check]] and then goes on here.

*How does someone sign in to Jira?*
![[sign-in-to-jira.mmd]]

## Design
- **Sign-in window**: asks one question at a time, and `esc` goes back one, because `q` can be part of the answer. It checks the address before asking for the token.
- **Computer**: keeps the token in the keychain, or in a private file after asking once ([[0046-tokens-in-the-keychain|ADR-0046]]). If I say no, I stay signed in until I quit, and next time only the token is missing. If saving fails, a message says why. The file says which site and account the token is for, and no other account gets it. A settings file holds the site, email, expiry date and board.
- **Board list**: opens with `S`, or with `lazyagile teamselect`, which starts the app as if no board was remembered. The names come first. Columns and sprints are filled in for the boards on screen, because Jira needs a request per board for them. `S` in the list asks for the names again. The last board is remembered until I pick another.
- **`,`** opens a window with the site, my account, when the token expires, and everyone who has work on the board. It says that people and rights are changed in Jira. The other settings come in v0.2.

### Interfaces
```rust
struct Token(/* can't be printed */);
struct Address(Url);                         // always https, and can still be anyone's
struct Site(Address);                        // may get my token: Atlassian's, or one I said yes to
struct Account { address: Address, email: String, expires: Date }

impl Address {
    fn read(typed: &str) -> Result<Address, SiteError>;
    async fn check_is_jira_cloud(&self) -> Result<(), SiteError>;             // sends no token
    fn atlassian(&self) -> Option<Site>;
    fn confirmed_by_user(self) -> Site;
}
impl Jira {
    async fn sign_in(site: Site, email: String, token: Token) -> Result<(Jira, Person), JiraError>;
    async fn boards(&self) -> Result<Vec<BoardName>, JiraError>;
    async fn board(&self, id: BoardId) -> Result<Board, JiraError>;
    async fn rights(&self, project: ProjectId) -> Result<Rights, JiraError>;
}
struct BoardName { id: BoardId, name: Text }
enum SiteError { NotAnAddress, NoAnswer, NotJiraCloud }     // the last one also for a redirect
```

- `acme.atlassian.net` is enough as address. The app adds `https://`, refuses `http://`, and doesn't follow a redirect to another site. If an address doesn't end in `.atlassian.net`, it shows the address and asks before it sends the token, because any site can claim to be Jira. The settings file holds only the address, so the app asks again at the next start.
- The expiry date must be in the future.

## When it goes wrong
- **Jira says "not signed in" later:** it sends the same error when I'm not allowed to change something. The app asks Jira who I am. If that works, it was a right I don't have. Otherwise the sign-in window opens with everything but the token filled in, and the board stays readable behind it. `esc` at the first question closes the window, and `S` opens it again. Any other trouble keeps the token, shows a message and tries again. Before the first board is there, `S` opens the window too, for when the site or account no longer exists. With the same site and account, waiting changes are sent afterwards. With another, the app says which changes are lost and starts again.
- **The app stops halfway:** the next start asks for what is missing.
- **Saving fails while I quit:** a line in the terminal says so.
- **The remembered board is gone:** the list opens with a message.
- **Changes are still being saved when I pick another board:** the app saves them first, as when quitting.

## Simpler option
Ask everything at once and check it at the end. Jira answers a wrong address and a wrong token in different ways, but I would have sent my token to the wrong site first.

## Tests
| Criterion or failure | Test | Level |
|---|---|---|
| Asks for address, email, token and date | Go through the window, also back with `esc`, and with a `q` in every answer | unit |
| The token is never shown | Screens while typing. Print and log a `Token` | unit |
| Says what is wrong | No such site, not Jira, refused, no connection | integration |
| The token isn't sent to another site | Address that isn't Jira, one that redirects, and one outside `atlassian.net`, typed or remembered | integration |
| Checks the account first | "Not signed in" on a change, with a valid and an invalid account | integration |
| No keychain | Yes, no, and a file that can't be written | integration |
| Starts without a connection | Message, then the board once Jira answers | integration |
| Signs in again | Same account with a waiting change, and another account | integration |
| Remembers the board | Start twice. Then with a board that is gone | integration |
| One board, or none | It opens, or a message shows | unit |
| Shows columns and sprints | List with both kinds of board | unit |
| People and rights come from Jira | The `,` window | unit |

## Questions and assumptions
1. **Tried on the test site:** the board's list of features tells whether a team-managed board uses sprints. A company-managed board has no such list. There, Jira refuses the request for its sprints if it has none.
2. **Tokens with limited scopes** need another address at Atlassian. v0.1 asks for an ordinary token and says so. *(suggested)*

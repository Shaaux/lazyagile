workspace "Lazyagile" {

    !identifiers hierarchical

    model {
        member = person "Team member" "Does the team's work"
        host = person "Host" "Runs our own server"

        jira = softwareSystem "Jira Cloud" "Keeps the work of teams that use Jira" "External"
        git = softwareSystem "Git provider" "GitHub, GitLab or Forgejo: code, pull requests and teams" "External"
        sso = softwareSystem "Single sign-on" "The company's own sign-in, through OpenID Connect" "External"

        lazyagile = softwareSystem "Lazyagile" "Manages a team's work from the terminal" {
            app = container "App" "Shows the team's work and changes it. Runs on each person's computer" "Rust, Ratatui" "Terminal" {
                screens = component "Screens" "Draws the state, and turns keys and commands into messages"
                state = component "State" "Holds everything the app knows. The only place that changes it, and that can undo"
                tasks = component "Tasks" "Does slow work in the background and sends the answer back as a message"
                rules = component "Rules" "Allowed moves, usual pace, expected end dates. Shared with the server" "" "Shared"
                jiraWork = component "Jira connection" "Reads and changes work in Jira, and checks for new changes" "" "Work connection"
                serverWork = component "Server connection" "Reads and changes work on our server, and receives live updates" "" "Work connection"
                gitCode = component "Git connections" "One for each of GitHub, GitLab and Forgejo. Shared with the server" "" "Shared"
                computer = component "Computer" "Keychain, clipboard, editor, browser, notifications and local git folders"
            }
            server = container "Server" "Keeps the work, checks everyone's rights and sends live updates" "Rust" "Own server" {
                jobs = component "Jobs" "Handles saved webhooks and daily checks, one server at a time"
                api = component "API" "Receives every request and checks the person, team and role"
                live = component "Live updates" "Tells every connected app what changed"
                webhooks = component "Webhooks" "Checks that a message is really from the git provider, then saves it for Jobs"
                signIn = component "Sign-in and teams" "Signs people in, and keeps teams and roles up to date"
                work = component "Work" "Keeps items, pull requests and deployments. Makes every change by the shared rules, with its history"
                rules = component "Rules" "Allowed moves, usual pace, expected end dates. Shared with the app" "" "Shared"
                gitCode = component "Git connections" "One for each of GitHub, GitLab and Forgejo. Shared with the app" "" "Shared"
            }
            database = container "Database" "Items, pull requests, history, people and settings. Passes updates between servers" "Postgres" "Own server,Storage"
            files = container "File storage" "Pictures and videos" "Disk or S3" "Own server,Storage"
        }

        // The system and its surroundings
        member -> lazyagile "Uses, from the keyboard"
        host -> lazyagile "Starts, updates and backs up the server"
        lazyagile -> jira "Reads and changes work" "HTTPS, JSON"
        lazyagile -> git "Teams, sign-in, branches, reviews and merges" "HTTPS"
        lazyagile -> sso "Signs people in" "HTTPS"
        git -> lazyagile "Reports pull requests and team changes" "Webhook"

        // Between the programs and stores. The outer levels come first, because
        // Structurizr otherwise makes them from the first arrow further in.
        member -> lazyagile.app "Uses, from the keyboard"
        member -> lazyagile.server "Signs in, with a browser" "HTTPS"
        lazyagile.app -> jira "Reads and changes work, without our server" "HTTPS, JSON"
        lazyagile.app -> git "Branches, reviews and merges, for teams on Jira" "HTTPS"
        lazyagile.app -> lazyagile.server "Sends changes, receives live updates" "HTTPS with JSON, websocket"
        lazyagile.server -> lazyagile.database "Reads, writes and listens for updates" "SQL"
        lazyagile.server -> lazyagile.files "Saves and reads files"
        lazyagile.server -> git "Teams, sign-in, branches, reviews and merges" "HTTPS"
        lazyagile.server -> sso "Signs people in" "HTTPS"
        git -> lazyagile.server "Reports pull requests and team changes" "Webhook"

        // Inside the app
        member -> lazyagile.app.screens "Uses, from the keyboard"
        lazyagile.app.screens -> lazyagile.app.state "Sends messages to, draws"
        lazyagile.app.state -> lazyagile.app.tasks "Asks for slow work"
        lazyagile.app.tasks -> lazyagile.app.state "Answers with a message"
        lazyagile.app.state -> lazyagile.app.rules "Applies"
        lazyagile.app.tasks -> lazyagile.app.jiraWork "Work on Jira"
        lazyagile.app.tasks -> lazyagile.app.serverWork "Work on our server"
        lazyagile.app.tasks -> lazyagile.app.gitCode "Code, with Jira"
        lazyagile.app.tasks -> lazyagile.app.computer "Uses"
        lazyagile.app.jiraWork -> jira "Reads and changes work, without our server" "HTTPS, JSON"
        lazyagile.app.serverWork -> lazyagile.server "Sends changes, receives live updates" "HTTPS with JSON, websocket"
        lazyagile.app.computer -> git "Fetches code with your own git" "HTTPS or SSH"
        lazyagile.app.gitCode -> git "Branches, reviews and merges, for teams on Jira" "HTTPS"

        // Inside the server
        lazyagile.app -> lazyagile.server.api "Sends changes, asks for work" "HTTPS with JSON"
        lazyagile.app -> lazyagile.server.live "Receives live updates" "Websocket"
        git -> lazyagile.server.webhooks "Reports pull requests and team changes" "Webhook"
        lazyagile.server.api -> lazyagile.server.signIn "Who is this, and what may they do?"
        lazyagile.server.signIn -> lazyagile.server.work "Reports who left"
        lazyagile.server.api -> lazyagile.server.work "Passes on changes"
        lazyagile.server.live -> lazyagile.server.signIn "Who is this, and which teams?"
        lazyagile.server.jobs -> lazyagile.server.work "Passes on merges and other news"
        lazyagile.server.jobs -> lazyagile.server.signIn "Updates teams daily"
        lazyagile.server.jobs -> lazyagile.server.gitCode "Catches up"
        lazyagile.server.api -> lazyagile.server.gitCode "Branches, reviews, merges"
        lazyagile.server.signIn -> lazyagile.server.gitCode "Asks for people and teams"
        lazyagile.server.work -> lazyagile.server.rules "Applies"
        lazyagile.server.signIn -> sso "Signs people in" "HTTPS"
        lazyagile.server.gitCode -> git "Teams, sign-in, branches, reviews and merges" "HTTPS"
        lazyagile.server.webhooks -> lazyagile.database "Saves messages" "SQL"
        lazyagile.server.jobs -> lazyagile.database "Picks up saved messages" "SQL"
        lazyagile.server.signIn -> lazyagile.database "People, teams, encrypted tokens" "SQL"
        lazyagile.server.work -> lazyagile.database "Saves each change with its history" "SQL"
        lazyagile.server.live -> lazyagile.database "Listens for updates" "SQL"
        lazyagile.server.work -> lazyagile.files "Saves and reads files"
    }

    views {
        systemContext lazyagile "context" "Who uses Lazyagile, and what does it connect to?" {
            include *
            autoLayout tb 250 250
        }

        container lazyagile "containers" "Which programs and stores is Lazyagile made of?" {
            include *
            exclude host
            exclude "member -> lazyagile.server"
            autoLayout tb 250 250
        }

        component lazyagile.app "app" "Which parts does the app have, and who does what?" {
            include *
            exclude lazyagile.server
            autoLayout tb 250 200
        }

        component lazyagile.server "server" "Which parts does the server have, and who does what?" {
            include *
            exclude lazyagile.server.rules
            exclude "lazyagile.app -> git"
            exclude "lazyagile.server.signIn -> lazyagile.server.work"
            autoLayout lr 300 200
        }

        styles {
            element "Element" {
                shape RoundedBox
                strokeWidth 3
            }
            element "Person" {
                shape Person
                width 560
            }
            element "Terminal" {
                shape Terminal
            }
            element "Storage" {
                shape Cylinder
            }
            element "External" {
                border Dashed
            }
            relationship "Relationship" {
                style Solid
                thickness 3
                width 280
            }

            light {
                element "Element" {
                    background #f3eee0
                    color #24211c
                    stroke #8d8574
                }
                element "External" {
                    background #fdfcf7
                }
                relationship "Relationship" {
                    color #24211c
                }
            }

            dark {
                element "Element" {
                    background #2b2924
                    color #e8e3d6
                    stroke #7d7667
                }
                element "External" {
                    background #1d1c19
                }
                relationship "Relationship" {
                    color #e8e3d6
                }
            }
        }

        properties {
            "structurizr.title" "false"
            "structurizr.description" "false"
            "structurizr.metadata" "false"
        }
    }
}

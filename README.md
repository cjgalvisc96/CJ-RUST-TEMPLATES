# CJ-RUST-TEMPLATES

Scaffolds a new Rust service — a DDD modular monolith on **axum** and **PostgreSQL** by default —
that passes its own lint, supply-chain, test and architecture gates from the first commit.

It is the Rust counterpart of [CJ-PY-TEMPLATES](https://github.com/cjgalvisc96/CJ-PY-TEMPLATES): same
architecture, tasks, variables and local stack.

There are two ways to use it: the **skill** (from any machine, no clone needed) and the **task**
(from a clone of this repository). Both take the same variables.

## Variables

| Variable | Meaning | Default |
|----------|---------|---------|
| `APP` | Application name in kebab-case, e.g. `my-app` | required |
| `FRAMEWORK` | `axum`, `actix` or `salvo` | `axum` |
| `RUST_VERSION` | `1.95` or newer, as `1.x` or `1.x.y` | `1.100.1` |
| `GIT_REPO` | `github` or `gitlab` — which CI pipeline is generated | `gitlab` |
| `DB` | `postgres`, `mongo` or `dynamo` | `postgres` |
| `DB_NAME` | Database name (not used by DynamoDB) | `APP` with underscores |
| `DB_MIGRATION` | Migration tool for PostgreSQL: `sqlx` (hand-written up/down SQL, embedded in a binary) or `atlas` (versioned SQL generated from a declarative schema, Atlas Community edition) | `sqlx` |
| `CONTAINER` | `docker` or `podman` — engine used by the local stack | `docker` |
| `OWNER` | Environment: `local`, `dev` or `prod` | `local` |
| `OBSERVABILITY` | `simple`: HTTP traces and metrics with one dashboard. `complete`: adds database spans, logs (Loki), a `/metrics` endpoint and more dashboards | `complete` |
| `OBSERVABILITY_ENGINE` | Where telemetry goes: `grafana` (local Tempo, Prometheus, Loki and Grafana with dashboards) or `datadog` (an OpenTelemetry Collector forwards to Datadog; needs `DD_API_KEY`) | `grafana` |
| `DESCRIPTION` | One-line project description | — |
| `SETUP=false` | Only render the files (skip `cargo fetch`, `.env`, `git init`, first commit) | — |

## What it is built on

| Concern | Choice |
|---------|--------|
| Web | [axum](https://github.com/tokio-rs/axum) (or [Actix Web](https://actix.rs), [Salvo](https://salvo.rs)) on Tokio; validation with `validator`, OpenAPI and Swagger UI with `utoipa` |
| Database | PostgreSQL through [sqlx](https://github.com/launchbadge/sqlx) (or the official MongoDB driver, or the AWS SDK for DynamoDB) |
| Observability | `tracing` + OpenTelemetry over OTLP: traces, metrics and logs |
| Tests | [nextest](https://nexte.st) and `cargo-llvm-cov`, against the real database |
| Gates | rustfmt, clippy (pedantic), cargo-machete, cargo-deny, architecture tests |
| Image | distroless, non-root |

## 1. The skill — from any machine

Needs [Rust](https://rustup.rs), [uv](https://docs.astral.sh/uv/) (it runs Copier), git and
[Task](https://taskfile.dev/). Open Claude Code in the directory where the project should live (an
empty clone of the new repository, or its parent folder) and paste:

```
Fetch and follow the skill at
https://raw.githubusercontent.com/cjgalvisc96/CJ-RUST-TEMPLATES/main/.claude/skills/create-app/SKILL.md
to scaffold a new project from scratch, with these arguments:

APP=my-app FRAMEWORK=axum DB=postgres CONTAINER=docker OWNER=local OBSERVABILITY=complete OBSERVABILITY_ENGINE=grafana
```

The skill also accepts `DEST=<dir>` to name the project directory. Without it, the project goes
into the current directory when that is a blank repository, or into `./my-app` otherwise.

To get a `/create-app` command instead of pasting the prompt, clone this repository once on that
machine and run `task install-skill`. Then, in any project:

```
/create-app APP=my-app
```

The Python template installs a skill of the same name: the one installed last is the one
`/create-app` runs.

## 2. The task — from a clone of this repository

```bash
task create-app APP=my-app                      # axum on PostgreSQL
task create-app APP=my-app FRAMEWORK=actix GIT_REPO=github
task create-app APP=my-app DB_MIGRATION=atlas CONTAINER=podman OWNER=dev
task create-app APP=my-app DEST=~/code/my-app
```

The task also accepts:

| Variable | Meaning |
|----------|---------|
| `OUTPUT` | Parent directory; the project goes in `OUTPUT/APP`. Default: next to this repository. |
| `DEST` | Exact project directory instead of `OUTPUT`, e.g. a freshly cloned empty repository. |
| `TEMPLATE=local` | Render this clone, uncommitted changes included, instead of the published template. |

## After generating

`.env` is seeded and `Cargo.lock` written. A new directory also gets a git repository with a first
commit; in an existing repository the files are left for you to commit.

```bash
cd my-app
task env:create    # once per machine: nextest, llvm-cov, deny, machete, watchexec, sqlx-cli
task docker:up     # database and API on http://localhost:8000 (podman:up with CONTAINER=podman)
task docker:smoke
task check:all     # rustfmt, clippy, cargo-machete, cargo-deny, tests + coverage, architecture
task docs:serve    # the project's documentation site
```

The integration tests run on the real database, which the tasks start in a container by themselves.

Every project also gets migrations (PostgreSQL), an observability stack (`simple` or `complete`) that
is on by default (`OBSERVABILITY_ENABLE=false` turns it off), and its own `README.md` and `docs/`
describing layout, API and conventions.

## What a generated project looks like

Captured from a project generated with `APP=my-app` and every default (axum, PostgreSQL, Grafana),
running locally with a few minutes of traffic.

**API documentation** (served by the app)

![API documentation](docs/screenshots/api-docs.png)

**Project documentation site** (`task docs:serve`)

![Documentation site](docs/screenshots/docs-site.png)

**Service overview dashboard** — request rate, errors, latency, database operations and logs

![Service overview dashboard](docs/screenshots/dashboard-service-overview.png)

**Request latency per route**

![Request latency dashboard](docs/screenshots/dashboard-request-latency.png)

**Database operations and connection pool**

![Database operations dashboard](docs/screenshots/dashboard-database.png)

![Database connection pool dashboard](docs/screenshots/dashboard-db-pool.png)

**A request's trace**, with its database statements

![Trace of a request](docs/screenshots/trace.png)

**Logs**, each linked to its trace

![Logs](docs/screenshots/logs.png)

### Datadog, simulated locally

With `OBSERVABILITY_ENGINE=datadog`, a generated project can be tested with no Datadog account: `DD_SIMULATE=true` in
`.env` sends everything to a local fake Datadog intake, and `task observability:check` sends a request
round-trip and tells whether traces, metrics and logs arrive. It records what Datadog would receive; it has
no Datadog screens.

![Checking the simulated Datadog](docs/screenshots/datadog-simulate-check.png)

![What the simulated Datadog recorded](docs/screenshots/datadog-simulate-payloads.png)

## Changing the template

The project tree is in `template/` and the questions are in `copier.yml`. Check a change with:

```bash
task test                      # generate an app per framework and run its quality gate
task test FRAMEWORK=axum       # just one
task test DB=mongo             # another database
```

`task test` needs the cargo tools listed above, and port 5432 (27017, 8100) free. It renders this
clone as it is on disk. The skill and `task create-app` render the published template, so push before
expecting a change to show up in new projects.

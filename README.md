# CJ-RUST-TEMPLATES

Creates a new Rust service that works from the first commit: an API with a database, tests, CI,
documentation and dashboards.

- **API**: axum, Actix Web or Salvo, organised as a modular monolith (DDD)
- **Database**: PostgreSQL, Aurora, MongoDB, ClickHouse, Oracle or SQL Server, one or several, with migrations
- **Quality**: linting, tests on the real database, architecture rules and security checks, in GitHub or GitLab CI
- **Observability**: traces, metrics and logs, to a local Grafana or Datadog
- **Optional**: login (JWT) and permissions (roles); AWS infrastructure; Kubernetes with Argo CD

## Create a project

You need [Rust](https://rustup.rs), [uv](https://docs.astral.sh/uv/) (it runs Copier), git,
[Task](https://taskfile.dev/) and Docker (or Podman).

```bash
git clone https://github.com/cjgalvisc96/CJ-RUST-TEMPLATES
cd CJ-RUST-TEMPLATES
task create-app APP=my-app
```

The project is created next to this folder, with a first commit. Run it:

```bash
cd ../my-app
task env:create    # once per machine: the cargo tools the checks use
task docker:up     # the API on http://localhost:8000, its documentation on /docs/
task check:all     # every quality check
task               # everything else it can do
```

The tests run on the real database, which the checks start in a container by themselves.

### More examples

```bash
task create-app APP=my-app FRAMEWORK=actix DB=mongo
task create-app APP=my-app GIT_REPO=github AUTH=true AUTHORIZATION=true
task create-app APP=my-app DEST=~/code/my-app      # in a folder of your choice
task create-app APP=my-app DB=postgres,clickhouse    # several databases
task create-app APP=my-app INFRA=true GITOPS=true    # AWS and Kubernetes
```

### With Claude Code

Run `task install-skill` once. Then, in any folder: `/create-app APP=my-app`. The
[Python template](https://github.com/cjgalvisc96/CJ-PY-TEMPLATES) installs a skill of the same name: the last one
installed is the one that runs.

<details>
<summary>Without cloning this repository</summary>

Open Claude Code where the project should live, and paste:

```
Fetch and follow the skill at
https://raw.githubusercontent.com/cjgalvisc96/CJ-RUST-TEMPLATES/main/.claude/skills/create-app/SKILL.md
to scaffold a new project from scratch, with these arguments:

APP=my-app
```

</details>

## Options

Only `APP` is required.

| Option | Default | Values | What it decides |
|---|---|---|---|
| `APP` | required | e.g. `my-app` | The name: lowercase, with dashes |
| `FRAMEWORK` | `axum` | `axum`, `actix`, `salvo` | The web framework |
| `DB` | `postgres` | `postgres`, `aurora`, `mongo`, `clickhouse`, `oracle`, `sqlserver` | The database. Several with commas: the first is the main one, the only one that is migrated |
| `DB_MIGRATION` | `sqlx` | `sqlx`, `atlas` | Hand-written SQL migrations, or generated from a schema file (PostgreSQL and Aurora only). Not used by MongoDB |
| `AUTH` | `false` | `false`, `true` | Users, registration and login |
| `AUTHORIZATION` | `false` | `false`, `true` | What each role may do. Needs `AUTH=true` |
| `INFRA` | `false` | `false`, `true` | AWS infrastructure for `dev` and `prod`, which also runs on your machine |
| `INFRA_ENGINE` | `terragrunt` | `terragrunt`, `opentofu` | The tool that manages it. Terragrunt runs Terraform |
| `GITOPS` | `false` | `false`, `true` | Kubernetes manifests, deployed by Argo CD |
| `GIT_REPO` | `gitlab` | `gitlab`, `github` | Which CI/CD pipeline to create |
| `OBSERVABILITY` | `complete` | `complete`, `simple` | Traces, metrics and logs; or only HTTP traces and metrics |
| `OBSERVABILITY_ENGINE` | `grafana` | `grafana`, `datadog` | Where they go. Datadog is simulated locally until you set an API key |

<details>
<summary>Less common options</summary>

| Option | Default | Values | What it decides |
|---|---|---|---|
| `RUST_VERSION` | `1.100.1` | `1.95` or newer | The Rust version |
| `CONTAINER` | `docker` | `docker`, `podman` | What runs the local stack |
| `OWNER` | `local` | `local`, `dev`, `prod` | The environment. Outside `local`, the app refuses to start with the default passwords |
| `DB_NAME` | `APP` with underscores | e.g. `my_app` | The database name |
| `DESCRIPTION` | — | text | One line about the project |
| `OUTPUT` | next to this folder | a folder | Create the project inside it, as `OUTPUT/APP` |
| `DEST` | `OUTPUT/APP` | a folder | Create the project exactly there, e.g. in an empty repository you just cloned |
| `SETUP` | `true` | `true`, `false` | `false` only writes the files: no dependencies, no `.env`, no first commit |
| `TEMPLATE` | the published template | `local` | What to create the project from. `local` is this clone, with your changes |
| `AUTH_ENGINE`, `AUTHORIZATION_ENGINE`, `GITOPS_ENGINE` | `jwt`, `rbac`, `argo` | the same | One choice each for now |

</details>

## What it is built on

| Concern | Choice |
|---------|--------|
| Web | [axum](https://github.com/tokio-rs/axum) (or [Actix Web](https://actix.rs), [Salvo](https://salvo.rs)) on Tokio; validation with `validator`, OpenAPI and Swagger UI with `utoipa` |
| Database | PostgreSQL and Aurora through [sqlx](https://github.com/launchbadge/sqlx). The official drivers of MongoDB and ClickHouse; [tiberius](https://github.com/prisma/tiberius) for SQL Server; [oracle](https://github.com/kubo/rust-oracle) for Oracle, which needs Oracle's own client library: the project downloads it, under Oracle's licence |
| Login | Argon2id ([argon2](https://docs.rs/argon2)) and [jsonwebtoken](https://docs.rs/jsonwebtoken) |
| Observability | `tracing` + OpenTelemetry over OTLP: traces, metrics and logs |
| Tests | [nextest](https://nexte.st) and `cargo-llvm-cov`, against the real database |
| Gates | rustfmt, clippy (pedantic), cargo-machete, cargo-deny, architecture tests, trivy |
| Image | distroless, non-root |

## Deployment

Every push to `main` of your project runs the checks, builds one image and publishes it. With `INFRA` or `GITOPS`
it also deploys that image to `dev`, and to `prod` after somebody approves it.

You can try it all on your machine, without an account anywhere:

```bash
task infra:up               # INFRA=true: the AWS stack, on a local AWS (floci)
task gitops:up              # GITOPS=true: the API on a local Kubernetes
task infra:cost ENV=prod    # what it would cost per month, roughly
```

The first real deployment needs some manual steps: each project explains them in `docs/deployment.md`.

## Update a project

Improvements made here can reach the projects already created. In a project:

```bash
task template:check     # is there a newer version?
task template:update    # get it, keeping your changes
```

If both changed the same lines, you get conflict markers to resolve, as with git. New options stay off until you
ask for them: `uvx copier update --trust -d auth=true`.

To publish a version, here on `main`: `task release VERSION=v1.0.0`. From the first release on, projects get the
latest release; until then, they get the latest commit of `main`.

## Screenshots

From projects running locally. There are more in [`docs/screenshots/dev/`](docs/screenshots/dev).

**The API, with login** (`AUTH=true AUTHORIZATION=true`). A padlock marks what needs a token

![API documentation with the auth endpoints](docs/screenshots/auth-api-docs.png)

**Permissions**: a `member` may not delete, an `admin` may

![A member's delete is refused](docs/screenshots/authorization-member-403.png)

**Argo CD** deploying the API (`GITOPS=true`)

![The application in Argo CD](docs/screenshots/dev/argocd-tree.png)

**The dashboard**

![Service overview dashboard](docs/screenshots/dashboard-service-overview.png)

<details>
<summary>More: the API without login, documentation, other dashboards, traces, logs and Datadog</summary>

**The API without login**, the default

![API documentation](docs/screenshots/api-docs.png)

**The project's documentation** (`task docs:serve`)

![Documentation site](docs/screenshots/docs-site.png)

**Request latency**

![Request latency dashboard](docs/screenshots/dashboard-request-latency.png)

**Database operations and connections**

![Database operations dashboard](docs/screenshots/dashboard-database.png)

![Database connection pool dashboard](docs/screenshots/dashboard-db-pool.png)

**One request**, with its database statements

![Trace of a request](docs/screenshots/trace.png)

**Logs**, linked to their request

![Logs](docs/screenshots/logs.png)

**Datadog, simulated locally**: `task observability:check` tells whether the data arrives. There are no Datadog screens

![Checking the simulated Datadog](docs/screenshots/datadog-simulate-check.png)

![What the simulated Datadog recorded](docs/screenshots/datadog-simulate-payloads.png)

</details>

## Change the template

The files of a project are in `template/`, and the options in `copier.yml`. Template expressions, in contents
and in file names, use `[= value =]`, `[% if ... %]` and `[# comment #]`. The usual `{{ }}` is left to Task, GitHub
Actions and Grafana, so it needs no escaping. Check a change with:

```bash
task test                          # create one project per framework and run its checks
task test DB=mongo AUTH=true       # with other options (needs the ports of its databases free)
task test:stack                    # run a project for real
task test:update                   # update an existing project
```

CI runs them on every push to `main` or `dev` and every pull request.

Some files are copies: [CJ-PY-TEMPLATES](https://github.com/cjgalvisc96/CJ-PY-TEMPLATES) owns those listed in its
`shared-files.txt`. Edit them there, then run `task sync:shared REF=main` here (`REF=dev` on `dev`). CI fails when a
copy differs from the version in `shared-ref.txt`.

## License

[MIT](LICENSE)

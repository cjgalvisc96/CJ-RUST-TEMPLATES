#!/usr/bin/env bash
# Scaffold a new application from this template. Driven by environment variables,
# which `task create-app` fills from its Task variables:
#
#   task create-app APP=my-app [FRAMEWORK=axum|actix|salvo]
#
# Every variable is described by `usage` below.
set -euo pipefail

TEMPLATE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TEMPLATE_URL="gh:cjgalvisc96/CJ-RUST-TEMPLATES"
FRAMEWORKS="axum actix salvo"
DATABASES="postgres aurora mongo clickhouse oracle sqlserver"
COPIER="${COPIER:-uvx --from copier>=9.5,<10 copier}"

app="${APP:-}"
framework="${FRAMEWORK:-axum}"
description="${DESCRIPTION:-}"
rust_version="${RUST_VERSION:-}"
db_name="${DB_NAME:-}"
# The published template by default; TEMPLATE=local renders this checkout as it
# is on disk (uncommitted changes included).
template="${TEMPLATE:-$TEMPLATE_URL}"
export SETUP="${SETUP:-true}"

usage() {
  cat <<USAGE
Usage: task create-app APP=<name> [VARIABLE=value ...]

  APP             Application name in kebab-case, e.g. my-app (required)
  FRAMEWORK       ${FRAMEWORKS// / | } (default: axum)
  RUST_VERSION    Rust version, 1.95 or newer, as 1.x or 1.x.y (default: 1.100.1)
  GIT_REPO        github | gitlab: which CI/CD pipelines to generate (default: gitlab)
  DB              postgres | aurora | mongo | clickhouse | oracle | sqlserver, or several
                  separated by commas, the main one first: DB=postgres,clickhouse
                  (default: postgres)
  DB_NAME         Database name (default: APP with underscores)
  DB_MIGRATION    sqlx | atlas: migration tool; atlas needs PostgreSQL or Aurora
                  (default: sqlx)
  AUTH            true | false: users, registration and login (default: false)
  AUTH_ENGINE     jwt (default: jwt)
  AUTHORIZATION   true | false: what each user may do; needs AUTH=true (default: false)
  AUTHORIZATION_ENGINE  rbac (default: rbac)
  CONTAINER       docker | podman: engine used by the local stack (default: docker)
  OWNER           local | dev | prod: the environment (default: local)
  OBSERVABILITY   simple | complete: HTTP traces and metrics, or also database spans,
                  logs, /metrics and more dashboards (default: complete)
  OBSERVABILITY_ENGINE  grafana | datadog: where telemetry goes (default: grafana)
  INFRA           true | false: AWS infrastructure as code in infra/ (default: false)
  INFRA_ENGINE    terragrunt | opentofu: Terragrunt running Terraform, or plain OpenTofu
                  (default: terragrunt)
  GITOPS          true | false: Kubernetes manifests in gitops/, synced by Argo CD
                  (default: false)
  GITOPS_ENGINE   argo (default: argo)
  OUTPUT          Parent directory; the project goes in OUTPUT/APP (default: next to this repo)
  DEST            Exact project directory instead, e.g. a freshly cloned empty repository
  DESCRIPTION     One-line project description
  SETUP=false     Only render the files: skip cargo fetch, .env, git init and the first commit
  TEMPLATE=local  Render this checkout (with uncommitted changes) instead of $TEMPLATE_URL
USAGE
}

die() { echo "create-app: $*" >&2; exit 1; }

[ $# -eq 0 ] || { usage >&2; die "arguments are not supported; pass variables, e.g. APP=my-app FRAMEWORK=actix"; }
[ -n "$app" ] || { usage >&2; die "APP is required"; }
[[ "$app" =~ ^[a-z][a-z0-9]*(-[a-z0-9]+)*$ ]] \
  || die "invalid app name '$app': use lowercase letters, digits and single dashes (e.g. my-app)"
case " $FRAMEWORKS " in
  *" $framework "*) ;;
  *) die "unknown framework '$framework' (choose one of: ${FRAMEWORKS// /, })" ;;
esac
[ -z "$rust_version" ] || [[ "$rust_version" =~ ^1\.(9[5-9]|[1-9][0-9][0-9])(\.[0-9]+)?$ ]] \
  || die "invalid RUST_VERSION '$rust_version': use 1.x or 1.x.y, 1.95 or newer (e.g. 1.100.1)"

answers=(-d "app_name=$app" -d "framework=$framework")

# choice <VARIABLE> <value>...: check an optional variable (any case) and answer its question.
choice() {
  local name=$1 value
  shift
  value="$(printf '%s' "${!name:-}" | tr '[:upper:]' '[:lower:]')"
  [ -n "$value" ] || return 0
  case " $* " in
    *" $value "*) answers+=(-d "$(printf '%s' "$name" | tr '[:upper:]' '[:lower:]')=$value") ;;
    *) die "unknown $name '$value' (choose one of: $(printf '%s' "$*" | sed 's/ /, /g'))" ;;
  esac
}
choice GIT_REPO github gitlab
choice DB_MIGRATION sqlx atlas
choice CONTAINER docker podman
choice OWNER local dev prod
choice OBSERVABILITY simple complete
choice OBSERVABILITY_ENGINE datadog grafana
choice AUTH true false
choice AUTH_ENGINE jwt
choice AUTHORIZATION true false
choice AUTHORIZATION_ENGINE rbac
choice INFRA true false
choice INFRA_ENGINE terragrunt opentofu
choice GITOPS true false
choice GITOPS_ENGINE argo

# DB=postgres,clickhouse: the first is the main database, the others are added next to it.
dbs=()
IFS=', ' read -r -a requested <<<"$(printf '%s' "${DB:-postgres}" | tr '[:upper:]' '[:lower:]')"
for db in "${requested[@]}"; do
  case "$db" in
    "") continue ;;
    postgresql) db=postgres ;;
    mongodb) db=mongo ;;
    mssql) db=sqlserver ;;
  esac
  case " $DATABASES " in
    *" $db "*) ;;
    *) die "unknown DB '$db' (choose from: ${DATABASES// /, })" ;;
  esac
  case " ${dbs[*]:-} " in *" $db "*) die "DB names $db twice" ;; esac
  dbs+=("$db")
done
[ "${#dbs[@]}" -gt 0 ] || die "DB is empty"
answers+=(-d "db=${dbs[0]}" -d "extra_dbs=[$(IFS=,; echo "${dbs[*]:1}")]")

lower() { printf '%s' "$1" | tr '[:upper:]' '[:lower:]'; }
if [ "$(lower "${DB_MIGRATION:-}")" = atlas ]; then
  case "${dbs[0]}" in
    postgres|aurora) ;;
    *) die "DB_MIGRATION=atlas needs PostgreSQL or Aurora as the main database: its free edition covers no other" ;;
  esac
fi
if [ "$(lower "${AUTH:-}")" != true ] && [ "$(lower "${AUTHORIZATION:-}")" = true ]; then
  die "AUTHORIZATION=true needs AUTH=true: permissions belong to a user"
fi
command -v uv >/dev/null 2>&1 \
  || die "uv is required: https://docs.astral.sh/uv/getting-started/installation/"
[ "$SETUP" = false ] || command -v cargo >/dev/null 2>&1 \
  || die "Rust is required: https://rustup.rs (or SETUP=false to only render the files)"
[ -z "${DEST:-}" ] || [ -z "${OUTPUT:-}" ] || die "give OUTPUT or DEST, not both"

if [ -n "${DEST:-}" ]; then
  mkdir -p "$DEST"
  dest="$(cd "$DEST" && pwd)"
else
  output="${OUTPUT:-$(dirname "$TEMPLATE_DIR")}"
  mkdir -p "$output"
  dest="$(cd "$output" && pwd)/$app"
fi

# An existing destination is fine only if it is a blank repository: nothing but
# what a fresh clone holds. Those few files are replaced by the template's.
if [ -d "$dest" ]; then
  extra="$(find "$dest" -mindepth 1 -maxdepth 1 \
    ! -name .git ! -name .gitignore ! -iname 'README*' ! -iname 'LICENSE*' -print -quit)"
  [ -z "$extra" ] || die "destination is not empty: $dest (found $(basename "$extra"))"
fi

source_args=("$template")
if [ "$template" = local ]; then
  # --vcs-ref HEAD: render the checkout as it is, not its latest tag.
  source_args=(--vcs-ref HEAD "$TEMPLATE_DIR")
fi

[ -z "$description" ] || answers+=(-d "description=$description")
[ -z "$rust_version" ] || answers+=(-d "rust_version=$rust_version")
[ -z "$db_name" ] || answers+=(-d "db_name=$db_name")
author_name="$(git config --get user.name 2>/dev/null || true)"
author_email="$(git config --get user.email 2>/dev/null || true)"
[ -z "$author_name" ] || answers+=(-d "author_name=$author_name")
[ -z "$author_email" ] || answers+=(-d "author_email=$author_email")

echo "==> Rendering $app ($framework, Rust ${rust_version:-1.100.1}) into $dest"
# --trust: the template formats and bootstraps the project (see _tasks in copier.yml).
$COPIER copy --trust --defaults --overwrite --quiet "${answers[@]}" "${source_args[@]}" "$dest"

echo
echo "Created $app ($framework) in $dest"
echo
echo "Next:"
echo "  cd $dest"
echo "  task env:create   # install the cargo tools (once per machine), dependencies and .env"
echo "  task check:all    # lint, types, dead code, security, tests + coverage, architecture"
case "$(lower "${OWNER:-local}")" in
  local) ;;
  *) echo "  # set real secrets in .env: OWNER=$OWNER refuses the development ones" ;;
esac
echo "  task $(lower "${CONTAINER:-docker}"):up    # the database and the API on http://localhost:8000"
echo "  task help"

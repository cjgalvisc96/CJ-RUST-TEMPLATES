#!/usr/bin/env bash
# Run the real stack of a generated app: build, migrate, start, smoke test, check the
# migrations and the production image, stop.
#
#   task test:stack [FRAMEWORK=actix] [DB=mongo,clickhouse] [CONTAINER=podman] ...
#
# It publishes ports 1xxxx (PORT_PREFIX=3 for 3xxxx), so it can run next to a real stack.
set -euo pipefail

TEMPLATE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
engine="${CONTAINER:-docker}"
app="stack-test-$$" # unique, so several can run at once
workdir="$(mktemp -d "${TMPDIR:-/tmp}/stack-test.XXXXXX")"
project="$workdir/$app"

cleanup() {
  status=$?
  if [ -d "$project" ]; then
    cd "$project"
    [ "$status" = 0 ] || "$engine" compose logs --tail 60 || true
    task "$engine:prune" >/dev/null 2>&1 || true
  fi
  cd /
  rm -rf "$workdir"
}
trap cleanup EXIT

APP="$app" OUTPUT="$workdir" OWNER=local TEMPLATE=local "$TEMPLATE_DIR/scripts/create-app.sh"
# The generator's variables are also settings of the generated app: keep them out of it.
unset APP FRAMEWORK RUST_VERSION GIT_REPO DB DB_NAME DB_MIGRATION AUTH AUTH_ENGINE AUTHORIZATION AUTHORIZATION_ENGINE CONTAINER OWNER OBSERVABILITY OBSERVABILITY_ENGINE INFRA INFRA_ENGINE GITOPS GITOPS_ENGINE

cd "$project"
sed -i -E "s/^((HOST_[A-Z_]+|DB|POSTGRES|AURORA|MONGO|CLICKHOUSE|ORACLE|SQLSERVER)_PORT)=[0-9]?([0-9]{4})\$/\1=${PORT_PREFIX:-1}\3/" .env

task "$engine:up"
task "$engine:smoke"
if grep -q '^  observability:check:' Taskfile.yml; then task observability:check; fi
if grep -q '^  atlas:check:' Taskfile.yml; then task atlas:check; fi
"$engine" build --file "$([ -f Dockerfile ] && echo Dockerfile || echo Containerfile)" --target prod --tag "local/$app:prod" .
user="$("$engine" image inspect --format '{{.Config.User}}' "local/$app:prod")"
[ "$user" = nonroot ] || { echo "test-stack: the production image runs as '$user'" >&2; exit 1; }
"$engine" rmi "local/$app:prod" >/dev/null

task "$engine:down"
left="$("$engine" ps --all --quiet --filter "name=$app")"
[ -z "$left" ] || { echo "test-stack: $engine:down left containers running" >&2; exit 1; }
echo "The stack builds, starts, answers and stops cleanly."

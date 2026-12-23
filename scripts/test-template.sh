#!/usr/bin/env bash
# Born-green check: generate an app per framework and run its own quality gate.
#
#   task test                      every framework
#   task test FRAMEWORK=actix      just one
#   task test RUST_VERSION=1.95    on another Rust version
#   task test OBSERVABILITY=simple     with the simple observability setup
#   task test OBSERVABILITY_ENGINE=datadog   with Datadog instead of the Grafana stack
#   task test DB_MIGRATION=atlas       with Atlas migrations instead of sqlx
#   task test AUTH=true AUTHORIZATION=true   with users and roles
#
# Each app needs its database: the gate starts it in a container, which is removed at the end.
set -euo pipefail

TEMPLATE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
read -r -a frameworks <<<"${FRAMEWORK:-axum actix salvo}"

workdir="$(mktemp -d "${TMPDIR:-/tmp}/template-test.XXXXXX")"
cleanup() {
  for app in "$workdir"/*/; do
    [ ! -f "$app/Taskfile.yml" ] || (cd "$app" && task "${CONTAINER:-docker}:prune" >/dev/null 2>&1) || true
  done
  rm -rf "$workdir"
}
trap cleanup EXIT

for framework in "${frameworks[@]}"; do
  echo "================ $framework ================"
  APP="demo-$framework" FRAMEWORK="$framework" OUTPUT="$workdir" TEMPLATE=local \
    "$TEMPLATE_DIR/scripts/create-app.sh"
  # The generator's variables (OWNER, DB_NAME...) are also settings of the generated
  # app, so they must not leak into its test run.
  (cd "$workdir/demo-$framework" &&
    env -u APP -u FRAMEWORK -u RUST_VERSION -u GIT_REPO -u DB -u DB_NAME -u DB_MIGRATION \
      -u AUTH -u AUTH_ENGINE -u AUTHORIZATION -u AUTHORIZATION_ENGINE -u CONTAINER \
      -u OWNER -u OBSERVABILITY -u OBSERVABILITY_ENGINE -u OUTPUT -u DEST -u DESCRIPTION -u SETUP -u TEMPLATE task check:all
    # The next app publishes its database on the same port.
    task "${CONTAINER:-docker}:down")
done
echo "All generated projects pass their quality gate: ${frameworks[*]}"

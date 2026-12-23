#!/usr/bin/env bash
# Born-green check: generate an app per framework and run its own quality gate.
#
#   task test                      every framework
#   task test FRAMEWORK=actix      just one
#   task test RUST_VERSION=1.95    on another Rust version
#   task test OBSERVABILITY=simple     with the simple observability setup
#   task test OBSERVABILITY_ENGINE=datadog   with Datadog instead of the Grafana stack
#   task test DB_MIGRATION=atlas       with Atlas migrations instead of sqlx
#   task test DB=postgres,clickhouse   with several databases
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
  (cd "$workdir/demo-$framework"
    engine="${CONTAINER:-docker}"
    unset APP FRAMEWORK RUST_VERSION GIT_REPO DB DB_NAME DB_MIGRATION AUTH AUTH_ENGINE AUTHORIZATION AUTHORIZATION_ENGINE CONTAINER OWNER OBSERVABILITY OBSERVABILITY_ENGINE INFRA INFRA_ENGINE GITOPS GITOPS_ENGINE OUTPUT DEST DESCRIPTION SETUP TEMPLATE
    task check:all
    # The next app publishes its database on the same port.
    task "$engine:down")
done
echo "All generated projects pass their quality gate: ${frameworks[*]}"

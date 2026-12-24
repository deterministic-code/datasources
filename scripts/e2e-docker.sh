#!/usr/bin/env bash
set -e -o pipefail
repo="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck disable=SC1091
. "$repo/scripts/e2e-fail-fast.sh"

samples="
samples/typescript/contacts-simple-cli
samples/typescript/contacts-crud-enriched-medium-rest
samples/typescript/complex-game-rest
samples/typescript/user-roles-simple-cli
samples/typescript/outliers
samples/csharp/contacts-simple-cli
samples/csharp/contacts-crud-enriched-medium-rest
samples/csharp/complex-game-rest
samples/csharp/user-roles-simple-cli
samples/csharp/outliers
samples/rust/contacts-simple-cli
samples/rust/contacts-crud-enriched-medium-rest
samples/rust/complex-game-rest
samples/rust/user-roles-simple-cli
samples/rust/outliers
"
quickstarts="
quick_starts/contacts_cli/typescript
quick_starts/contacts_cli/csharp
quick_starts/contacts_cli/rust
"

use_local=
if [ "${1:-}" = --local ]; then
  use_local=1
  shift
fi
if [ "${1:-}" = --quickstarts ]; then
  use_local=
  shift
  # shellcheck disable=SC2086
  set -- $quickstarts
elif [ $# -eq 0 ]; then
  # shellcheck disable=SC2086
  set -- $samples
else
  case "$1" in
    typescript|csharp|rust)
      out=""
      for language in "$@"; do
        for dir in $samples; do
          case "$dir" in
            samples/"$language"/*) out="$out $dir" ;;
          esac
        done
      done
      # shellcheck disable=SC2086
      set -- $out
      ;;
  esac
fi

build_image() {
  docker build -t "$1" -f "$repo/scripts/$2" "$repo/scripts"
}

ensure_image() {
  docker image inspect "$1" >/dev/null 2>&1 || build_image "$1" "$2"
}

ensure_from_image() {
  case "$1" in
    samples/typescript/*|quick_starts/contacts_cli/typescript)
      ensure_image datasources-e2e-node e2e-node.Dockerfile
      ;;
    samples/csharp/*|quick_starts/contacts_cli/csharp)
      ensure_image datasources-e2e-dotnet e2e-dotnet.Dockerfile
      ;;
    samples/rust/*|quick_starts/contacts_cli/rust)
      ensure_image datasources-e2e-rust e2e-rust.Dockerfile
      ;;
  esac
}

node= dotnet= rust=
for dir in "$@"; do
  case "$dir" in
    samples/typescript/*|quick_starts/contacts_cli/typescript) node=1 ;;
    samples/csharp/*|quick_starts/contacts_cli/csharp) dotnet=1 ;;
    samples/rust/*|quick_starts/contacts_cli/rust) rust=1 ;;
  esac
done
if [ -n "$node$dotnet$rust" ]; then build_image datasources-e2e-node e2e-node.Dockerfile; fi
if [ -n "$dotnet" ]; then build_image datasources-e2e-dotnet e2e-dotnet.Dockerfile; fi
if [ -n "$rust" ]; then build_image datasources-e2e-rust e2e-rust.Dockerfile; fi
if [ -n "$rust" ]; then docker volume create datasources-cargo-target >/dev/null; fi

mkdir -p "${HOME}/.cache/datasources-npm" "${HOME}/.cache/datasources-nuget" "${HOME}/.cache/datasources-cargo"

parallel=${E2E_PARALLEL:-3}

status_dir=$(mktemp -d "${TMPDIR:-/tmp}/e2e-docker.XXXXXX")
local_root=
running=""
projects=""
token=0

cleanup() {
  status=$?
  trap - EXIT
  set +e
  for entry in $projects; do
    rest=${entry#*:}
    project=${rest%%:*}
    dir=${rest#*:}
    (
      cd "$repo/$dir" || exit 0
      COMPOSE_PROJECT_NAME=$project docker compose down -v --remove-orphans -t 0
    )
  done
  for entry in $running; do
    rest=${entry#*:}
    pid=${rest%%:*}
    kill "$pid" 2>/dev/null
  done
  wait
  rm -rf "$status_dir" ${local_root:+"$local_root"}
  exit "$status"
}
trap cleanup EXIT

reap() {
  kept=""
  n=0
  rust_n=0
  for entry in $running; do
    token_n=${entry%%:*}
    rest=${entry#*:}
    pid=${rest%%:*}
    kind=${rest#*:}
    if [ -f "$status_dir/$token_n" ]; then
      wait "$pid" || true
      kept_projects=""
      for project_entry in $projects; do
        if [ "${project_entry%%:*}" != "$token_n" ]; then
          kept_projects="$kept_projects $project_entry"
        fi
      done
      projects=$kept_projects
    else
      kept="$kept $entry"
      n=$((n + 1))
      if [ "$kind" = rust ]; then
        rust_n=$((rust_n + 1))
      fi
    fi
  done
  running=$kept
}

await_slot() {
  waiting=$1
  while :; do
    reap
    case "$waiting" in
      samples/rust/*|quick_starts/contacts_cli/rust)
        [ "$rust_n" -eq 0 ] && [ "$n" -lt "$parallel" ] && return
        ;;
      *)
        [ "$n" -lt "$parallel" ] && return
        ;;
    esac
    sleep 1
  done
}

await_idle() {
  while :; do
    reap
    [ "$n" -eq 0 ] && return
    sleep 1
  done
}

run_scripts() {
  if [ -n "$use_local" ]; then
    docker compose run --rm --no-deps \
      -e DATASOURCES_REPO=/datasources \
      -e DATASOURCES_BUILD_ROOT=/tmp/datasources-build \
      -e DATASOURCES_TS_PREBUILT=1 \
      -v "$repo:/datasources:ro" \
      -v "$local_root/cli:/datasources/cli:ro" \
      -v "$local_root/typescript:/datasources/typescript:ro" \
      -v "$local_root/csharp:/datasources/csharp:ro" \
      app sh -c 'mkdir -p "$DATASOURCES_BUILD_ROOT" && ln -sf /datasources/cli/bin/datasources.mjs /usr/local/bin/datasources && sh sqlite.sh --local && sh mysql-postgres.sh --local'
  else
    docker compose run --rm --no-deps app sh -c 'sh sqlite.sh && sh mysql-postgres.sh'
  fi
}

if [ -n "$use_local" ]; then
  local_root=$(mktemp -d "${TMPDIR:-/tmp}/e2e-local-root.XXXXXX")
  mkdir -p "$local_root/cli" "$local_root/typescript" "$local_root/csharp"
  tar -C "$repo/cli" --exclude=coverage -cf - . | tar -C "$local_root/cli" -xf -
  tar -C "$repo/typescript" --exclude=node_modules --exclude=coverage --exclude=dist -cf - . | tar -C "$local_root/typescript" -xf -
  tar -C "$repo/csharp" --exclude=obj --exclude=bin --exclude=artifacts --exclude=TestResults -cf - . | tar -C "$local_root/csharp" -xf -
  docker run --rm \
    -e npm_config_cache=/npm-cache \
    -e npm_config_ignore_scripts=true \
    -v "${HOME}/.cache/datasources-npm:/npm-cache" \
    -v "$local_root:/datasources" \
    datasources-e2e-node \
    sh -c 'find /datasources/cli/node_modules -path "*/esbuild/install.js" -exec node {} \; && npm run prepare --prefix /datasources/cli && npm install --prefix /datasources/typescript --ignore-scripts && npm run build --prefix /datasources/typescript'
fi

for dir in "$@"; do
  await_slot "$dir"
  token=$((token + 1))
  project="e2e-$(printf '%s' "$dir" | tr '/_' '-')"
  projects="$projects $token:$project:$dir"
  kind=other
  case "$dir" in
    samples/rust/*|quick_starts/contacts_cli/rust) kind=rust ;;
  esac
  (
    trap - EXIT
    code=0
    (
      trap - EXIT
      cd "$repo/$dir"
      export COMPOSE_PROJECT_NAME=$project
      trap 'status=$?; trap - EXIT; docker compose down -v --remove-orphans -t 0 || true; exit "$status"' EXIT
      start=$(date +%s)
      printf 'e2e-docker: %s start %s\n' "$(date +%H:%M:%S)" "$dir"
      work_log=$(mktemp)
      set +e
      {
        ensure_from_image "$dir"
        COMPOSE_BAKE=false docker compose build --pull=false app &&
          docker compose up -d --wait mysql postgres &&
          run_scripts
      } >"$work_log" 2>&1
      run=$?
      set -e
      watch=0
      while IFS= read -r line || [ -n "$line" ]; do
        printf '%s\n' "$dir: $line"
      done < "$work_log" | e2e_watch || watch=$?
      rm -f "$work_log"
      code=$run
      [ "$watch" -eq 0 ] || code=$watch
      if [ "$code" -eq 0 ]; then
        printf 'e2e-docker: %s done %s %ss\n' "$(date +%H:%M:%S)" "$dir" "$(($(date +%s) - start))"
      fi
      exit "$code"
    ) || code=$?
    printf '%s\n' "$code" > "$status_dir/$token"
    exit "$code"
  ) &
  running="$running $token:$!:$kind"
done

await_idle
code=0
for f in "$status_dir"/*; do
  [ -f "$f" ] || continue
  read -r sample_code < "$f"
  [ "$sample_code" = 0 ] || code=1
done
exit "$code"

#!/usr/bin/env bash
set -e -o pipefail
repo="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck disable=SC1091
. "$repo/scripts/e2e-fail-fast.sh"

dirs="
performance/mapping_comparison/typescript
performance/mapping_comparison/csharp
performance/mapping_comparison/rust
"

use_local=
if [ "${1:-}" = --local ]; then
  use_local=1
  shift
fi
if [ $# -eq 0 ]; then
  # shellcheck disable=SC2086
  set -- $dirs
else
  case "$1" in
    typescript|csharp|rust)
      out=""
      for language in "$@"; do
        for dir in $dirs; do
          case "$dir" in
            */"$language") out="$out $dir" ;;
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
    */typescript)
      ensure_image datasources-e2e-node e2e-node.Dockerfile
      ;;
    */csharp)
      ensure_image datasources-e2e-dotnet e2e-dotnet.Dockerfile
      ;;
    */rust)
      ensure_image datasources-e2e-rust e2e-rust.Dockerfile
      ;;
  esac
}

node= dotnet= rust=
for dir in "$@"; do
  case "$dir" in
    */typescript) node=1 ;;
    */csharp) dotnet=1 ;;
    */rust) rust=1 ;;
  esac
done
if [ -n "$node$dotnet$rust" ]; then build_image datasources-e2e-node e2e-node.Dockerfile; fi
if [ -n "$dotnet" ]; then build_image datasources-e2e-dotnet e2e-dotnet.Dockerfile; fi
if [ -n "$rust" ]; then build_image datasources-e2e-rust e2e-rust.Dockerfile; fi
if [ -n "$rust" ]; then docker volume create datasources-cargo-target >/dev/null; fi

mkdir -p "${HOME}/.cache/datasources-npm" "${HOME}/.cache/datasources-nuget" "${HOME}/.cache/datasources-cargo"
reports_dir="$repo/performance/mapping_comparison/reports"
mkdir -p "$reports_dir"
jsonl="$reports_dir/mapping-comparison.jsonl"
: > "$jsonl"

parallel=${PERF_MAPPING_PARALLEL:-1}

status_dir=$(mktemp -d "${TMPDIR:-/tmp}/perf-mapping.XXXXXX")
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
      wait "$pid"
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
      */rust)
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
      -e PERF_ROWS="${PERF_ROWS:-25000}" \
      -v "$repo:/datasources:ro" \
      -v "$local_root/cli:/datasources/cli:ro" \
      -v "$local_root/typescript:/datasources/typescript:ro" \
      -v "$local_root/csharp:/datasources/csharp:ro" \
      app sh -c 'mkdir -p "$DATASOURCES_BUILD_ROOT" && ln -sf /datasources/cli/bin/datasources.mjs /usr/local/bin/datasources && sh sqlite.sh --local && sh mysql-postgres.sh --local'
  else
    docker compose run --rm --no-deps \
      -e PERF_ROWS="${PERF_ROWS:-25000}" \
      app sh -c 'sh sqlite.sh && sh mysql-postgres.sh'
  fi
}

if [ -n "$use_local" ]; then
  local_root=$(mktemp -d "${TMPDIR:-/tmp}/perf-mapping-local-root.XXXXXX")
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
  project="perf-map-$(printf '%s' "$dir" | tr '/_' '-')"
  projects="$projects $token:$project:$dir"
  kind=other
  case "$dir" in
    */rust) kind=rust ;;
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
      printf 'perf-mapping: %s start %s\n' "$(date +%H:%M:%S)" "$dir"
      code=0
      log="$status_dir/$token.log"
      {
        container_start=$(python3 -c 'import time; print(int(time.time() * 1000))')
        ensure_from_image "$dir"
        COMPOSE_BAKE=false docker compose build --pull never app || exit $?
        container_end=$(python3 -c 'import time; print(int(time.time() * 1000))')
        printf '{"phase":"container","language":"%s","containerBuildMs":%s}\n' "${dir##*/}" "$((container_end - container_start))"
        docker compose up -d --wait mysql postgres || exit $?
        run_scripts || exit $?
      } 2>&1 | tee "$log" | while IFS= read -r line || [ -n "$line" ]; do
        printf '%s\n' "$dir: $line"
      done | e2e_watch || code=$?
      grep -E '^\{' "$log" >> "$jsonl" || true
      if [ "$code" -eq 0 ]; then
        printf 'perf-mapping: %s done %s %ss\n' "$(date +%H:%M:%S)" "$dir" "$(($(date +%s) - start))"
      fi
      exit "$code"
    ) || code=$?
    printf '%s\n' "$code" > "$status_dir/$token"
    exit "$code"
  ) &
  running="$running $token:$!:$kind"
done

await_idle
node "$repo/scripts/perf-mapping-report.mjs" "$jsonl" "$reports_dir"


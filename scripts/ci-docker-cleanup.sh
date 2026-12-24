#!/usr/bin/env bash
set -euo pipefail

if ! command -v docker >/dev/null 2>&1; then
  printf 'docker is required for CI cleanup\n' >&2
  exit 1
fi

docker container prune -f
docker volume prune -af
docker image prune -f
docker network prune -f
docker builder prune -f
df -h /
docker system df

#!/usr/bin/env bash
set -euo pipefail

repo="deterministic-code/datasources"
repo_url="https://github.com/${repo}"
label="datasources"
runner_name="datasources-droplet"
runner_user="gha"

as_root() {
  if [ "$(id -u)" -eq 0 ]; then
    "$@"
  else
    sudo "$@"
  fi
}

as_runner() {
  as_root runuser -u "$runner_user" -- env HOME="/home/${runner_user}" "$@"
}

runner_dir() {
  printf '%s\n' "/home/${runner_user}/actions-runner"
}

have() { command -v "$1" >/dev/null 2>&1; }

ensure_runner_user() {
  if ! id "$runner_user" >/dev/null 2>&1; then
    as_root useradd --create-home --shell /bin/bash "$runner_user"
  fi
  if getent group docker >/dev/null 2>&1; then
    as_root usermod -aG docker "$runner_user" || true
  fi
}

install_packages() {
  as_root apt-get update -y
  as_root apt-get install -y ca-certificates curl gnupg lsb-release tar
  if ! have docker; then
    curl -fsSL https://get.docker.com | as_root sh
  fi
  if getent group docker >/dev/null 2>&1; then
    as_root usermod -aG docker "$runner_user" || true
  fi
  if ! have node; then
    curl -fsSL https://deb.nodesource.com/setup_22.x | as_root bash -
    as_root apt-get install -y nodejs
  fi
  if ! as_runner bash -lc 'command -v rustc >/dev/null 2>&1'; then
    as_runner bash -lc 'curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y'
  fi
  if ! have dotnet; then
    curl -fsSL https://packages.microsoft.com/config/ubuntu/"$(lsb_release -rs)"/packages-microsoft-prod.deb -o /tmp/packages-microsoft-prod.deb
    as_root dpkg -i /tmp/packages-microsoft-prod.deb
    rm -f /tmp/packages-microsoft-prod.deb
    as_root apt-get update -y
    as_root apt-get install -y dotnet-sdk-10.0
  fi
}

install_runner() {
  : "${RUNNER_TOKEN:?missing RUNNER_TOKEN}"
  dir=$(runner_dir)
  as_root mkdir -p "$dir"
  as_root chown "${runner_user}:${runner_user}" "$dir"
  tag=$(curl -fsSL https://api.github.com/repos/actions/runner/releases/latest | sed -n 's/.*"tag_name": *"\(v[^"]*\)".*/\1/p' | head -n 1)
  ver=${tag#v}
  tarball="actions-runner-linux-x64-${ver}.tar.gz"
  as_runner bash -lc "
    set -euo pipefail
    cd $(printf '%q' "$dir")
    if [ ! -f ./config.sh ]; then
      curl -fsSL -o $(printf '%q' "$tarball") $(printf '%q' "https://github.com/actions/runner/releases/download/${tag}/${tarball}")
      tar xzf $(printf '%q' "$tarball")
    fi
    if [ ! -f .runner ]; then
      ./config.sh --unattended --replace --url $(printf '%q' "$repo_url") --token $(printf '%q' "$RUNNER_TOKEN") --labels $(printf '%q' "$label") --name $(printf '%q' "$runner_name")
    fi
  "
  as_root bash -lc "cd $(printf '%q' "$dir") && ./svc.sh install $(printf '%q' "$runner_user") && ./svc.sh start"
}

status_runner() {
  dir=$(runner_dir)
  as_root bash -lc "cd $(printf '%q' "$dir") && ./svc.sh status"
}

uninstall_runner() {
  : "${RUNNER_TOKEN:?missing RUNNER_TOKEN}"
  dir=$(runner_dir)
  as_root bash -lc "cd $(printf '%q' "$dir") && ./svc.sh uninstall" || true
  as_runner env RUNNER_TOKEN="$RUNNER_TOKEN" bash -lc "
    set -euo pipefail
    cd $(printf '%q' "$dir")
    ./config.sh remove --token \"\$RUNNER_TOKEN\" || true
  "
}

on_droplet() {
  case "$1" in
    install)
      ensure_runner_user
      install_packages
      install_runner
      ;;
    status) status_runner ;;
    uninstall) uninstall_runner ;;
    *)
      printf 'unknown droplet command: %s\n' "$1" >&2
      exit 1
      ;;
  esac
}

if [ -n "${DROPLET_CMD:-}" ]; then
  on_droplet "$DROPLET_CMD"
  exit 0
fi

cmd=${1:-}
case "$cmd" in
  install | status | uninstall) ;;
  *)
    printf 'usage: DROPLET=user@host %s install|status|uninstall\n' "$0" >&2
    exit 1
    ;;
esac

: "${DROPLET:?set DROPLET to user@host}"

token=
if [ "$cmd" = install ]; then
  token=$(gh api -X POST "repos/${repo}/actions/runners/registration-token" --jq .token)
elif [ "$cmd" = uninstall ]; then
  token=$(gh api -X POST "repos/${repo}/actions/runners/remove-token" --jq .token)
fi

# shellcheck disable=SC2086
ssh ${DROPLET_SSH:-} "$DROPLET" env DROPLET_CMD="$cmd" RUNNER_TOKEN="$token" bash -s < "$0"

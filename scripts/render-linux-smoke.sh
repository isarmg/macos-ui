#!/usr/bin/env bash
# The screenshots come from the running Rust applications; never substitute HTML previews.
set -euo pipefail

mkdir -p screenshots
unset WAYLAND_DISPLAY GPUI_HEADLESS
export XDG_SESSION_TYPE=x11
export XDG_RUNTIME_DIR="${RUNNER_TEMP:-/tmp}/macos-ui-runtime"
mkdir -p "$XDG_RUNTIME_DIR"
chmod 700 "$XDG_RUNTIME_DIR"

openbox --sm-disable >screenshots/window-manager.log 2>&1 &
wm_pid=$!
app_pid=""
cleanup() {
  if [[ -n "$app_pid" ]]; then kill "$app_pid" 2>/dev/null || true; fi
  kill "$wm_pid" 2>/dev/null || true
}
trap cleanup EXIT

capture() {
  local binary="$1" window_name="$2" filename="$3"
  "./target/debug/$binary" >"screenshots/${filename}.log" 2>&1 &
  app_pid=$!
  local window_id=""
  for _ in $(seq 1 60); do
    if ! kill -0 "$app_pid" 2>/dev/null; then
      cat "screenshots/${filename}.log"
      return 1
    fi
    window_id="$(xdotool search --onlyvisible --name "$window_name" 2>/dev/null | head -n 1 || true)"
    [[ -n "$window_id" ]] && break
    sleep 1
  done
  if [[ -z "$window_id" ]]; then
    cat "screenshots/${filename}.log"
    echo "No visible native GPUI window for $binary" >&2
    return 1
  fi
  xdotool windowactivate --sync "$window_id"
  sleep 4
  import -window "$window_id" "screenshots/${filename}.png"
  identify "screenshots/${filename}.png"
  # Fail on an empty / uniform screenshot instead of presenting it as UI evidence.
  local colors
  colors="$(identify -format '%k' "screenshots/${filename}.png")"
  [[ "$colors" -gt 16 ]]
  kill "$app_pid"
  wait "$app_pid" || true
  app_pid=""
}
capture gallery "macOS HIG Gallery" gallery
capture demo "Focus Desk" focus-desk

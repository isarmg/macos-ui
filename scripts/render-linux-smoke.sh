#!/usr/bin/env bash
# Capture real, unscaled GPUI X11 windows in explicitly selected themes and DPI.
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
  local binary="$1" window_name="$2" label="$3" theme="$4" scale="$5" width="$6" height="$7"
  local dpi=96
  if [[ "$scale" == "1.5" ]]; then dpi=144; fi
  printf 'Xft.dpi: %s\n' "$dpi" | xrdb -merge
  GPUI_X11_SCALE_FACTOR="$scale" "./target/debug/$binary" "--appearance=$theme" >"screenshots/${label}.log" 2>&1 &
  app_pid=$!
  local window_id=""
  for _ in $(seq 1 60); do
    if ! kill -0 "$app_pid" 2>/dev/null; then
      cat "screenshots/${label}.log"
      return 1
    fi
    window_id="$(xdotool search --onlyvisible --name "$window_name" 2>/dev/null | head -n 1 || true)"
    [[ -n "$window_id" ]] && break
    sleep 1
  done
  if [[ -z "$window_id" ]]; then
    cat "screenshots/${label}.log"
    echo "No visible native GPUI window for $binary" >&2
    return 1
  fi
  xdotool windowactivate --sync "$window_id"
  if [[ "$width" != "auto" ]]; then
    xdotool windowsize --sync "$window_id" "$width" "$height"
  fi
  sleep 3
  import -window "$window_id" "screenshots/${label}.png"
  local colors geometry
  geometry="$(identify -format '%wx%h' "screenshots/${label}.png")"
  colors="$(identify -format '%k' "screenshots/${label}.png")"
  echo "$label theme=$theme requested_scale=$scale Xft.dpi=$dpi physical_pixels=$geometry distinct_colors=$colors" | tee -a screenshots/capture-report.txt
  [[ "$colors" -gt 16 ]]
  if [[ "$label" == "focus-desk-light-100" ]]; then
    # This is a real click on the quiet Delete affordance, not a test-only render.
    xdotool mousemove --window "$window_id" 1020 664 click 1
    sleep 2
    import -window "$window_id" screenshots/focus-desk-delete-confirmation-light-100.png
    local changed
    changed="$(compare -metric AE "screenshots/${label}.png" screenshots/focus-desk-delete-confirmation-light-100.png null: 2>&1 || true)"
    # ImageMagick 7 may append a normalized fraction, e.g. "1234 (0.01)".
    changed="${changed%% *}"
    echo "delete_confirmation_changed_pixels=$changed" | tee -a screenshots/capture-report.txt
    [[ "$changed" =~ ^[0-9]+$ && "$changed" -gt 1000 ]]
    xdotool key Escape
  fi
  kill "$app_pid"
  wait "$app_pid" || true
  app_pid=""
}

capture gallery "macOS HIG Gallery" gallery-light-100 light 1.0 auto auto
capture demo "Focus Desk" focus-desk-light-100 light 1.0 auto auto
capture gallery "macOS HIG Gallery" gallery-dark-150 dark 1.5 auto auto
capture demo "Focus Desk" focus-desk-dark-150 dark 1.5 auto auto
capture gallery "macOS HIG Gallery" gallery-compact-light-100 light 1.0 960 620
capture demo "Focus Desk" focus-desk-compact-light-100 light 1.0 960 620

# Confirm that high DPI was actually applied by GPUI, not merely requested or
# post-processed in ImageMagick. The same logical launch size yields 1.5x pixels.
for prefix in gallery focus-desk; do
  w1="$(identify -format '%w' "screenshots/$prefix-light-100.png")"
  h1="$(identify -format '%h' "screenshots/$prefix-light-100.png")"
  w2="$(identify -format '%w' "screenshots/$prefix-dark-150.png")"
  h2="$(identify -format '%h' "screenshots/$prefix-dark-150.png")"
  awk -v w1="$w1" -v h1="$h1" -v w2="$w2" -v h2="$h2" 'BEGIN { if (w2/w1<1.45 || w2/w1>1.55 || h2/h1<1.45 || h2/h1>1.55) exit 1; }'
done

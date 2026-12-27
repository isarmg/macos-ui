#!/usr/bin/env bash
# Capture only the visible WindowServer surface of the running GPUI application.
set -euo pipefail
mkdir -p native-screenshots
app_pid=""
cleanup() {
  if [[ -n "$app_pid" ]]; then kill "$app_pid" 2>/dev/null || true; fi
}
trap cleanup EXIT
cat >"${RUNNER_TEMP:-/tmp}/gpui-window-probe.swift" <<'SWIFT'
import Cocoa
import CoreGraphics
let pid = Int(CommandLine.arguments[1])!
if let app = NSRunningApplication(processIdentifier: pid_t(pid)), !app.isActive {
    _ = app.activate(options: [.activateIgnoringOtherApps, .activateAllWindows])
    Thread.sleep(forTimeInterval: 0.4)
    FileHandle.standardError.write(Data("application_active=\(app.isActive)\n".utf8))
}
let entries = CGWindowListCopyWindowInfo([.optionOnScreenOnly,.excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] ?? []
for entry in entries {
    guard (entry[kCGWindowOwnerPID as String] as? Int) == pid,
          (entry[kCGWindowLayer as String] as? Int) == 0,
          let windowID = entry[kCGWindowNumber as String] as? Int else { continue }
    if let bounds = entry[kCGWindowBounds as String] as? [String: Any] {
        FileHandle.standardError.write(Data("WindowServer_logical_bounds=\(bounds)\n".utf8))
    }
    print(windowID)
    break
}
SWIFT
cat >"${RUNNER_TEMP:-/tmp}/gpui-pixels-probe.swift" <<'SWIFT'
import Cocoa
guard let data = try? Data(contentsOf: URL(fileURLWithPath: CommandLine.arguments[1])),
      let bitmap = NSBitmapImageRep(data: data) else { exit(1) }
var colors = Set<String>()
for y in stride(from: 0, to: bitmap.pixelsHigh, by: max(1,bitmap.pixelsHigh / 40)) {
    for x in stride(from: 0, to: bitmap.pixelsWide, by: max(1,bitmap.pixelsWide / 40)) {
        if let color = bitmap.colorAt(x:x,y:y) { colors.insert(color.description) }
    }
}
print("physical_pixels=\(bitmap.pixelsWide)x\(bitmap.pixelsHigh) sampled_colors=\(colors.count)")
if bitmap.pixelsWide < 500 || bitmap.pixelsHigh < 350 || colors.count < 16 { exit(1) }
SWIFT
capture() {
  local binary="$1" theme="$2" label="$3"
  shift 3
  local audit=0
  [[ "$label" == capsule-audit* ]] && audit=1
  MACOS_UI_CAPSULE_AUDIT="$audit" "./target/debug/$binary" "--appearance=$theme" --compare-window "$@" >"native-screenshots/$label.log" 2>&1 &
  app_pid=$!
  local window_id=""
  for _ in $(seq 1 15); do
    kill -0 "$app_pid" 2>/dev/null || { cat "native-screenshots/$label.log"; return 1; }
    window_id="$(swift "${RUNNER_TEMP:-/tmp}/gpui-window-probe.swift" "$app_pid" 2>>"native-screenshots/$label.log" | head -n 1 || true)"
    [[ -n "$window_id" ]] && break
    sleep 1
  done
  if [[ -z "$window_id" ]]; then
    echo "CAPTURE_UNAVAILABLE: No visible WindowServer application window for $binary (runner may lack an interactive desktop or Screen Recording access)."
    return 1
  fi
  sleep 2
  if ! screencapture -x -o -l "$window_id" "native-screenshots/$label.png"; then
    echo "CAPTURE_UNAVAILABLE: macOS screen capture failed for window $window_id."
    return 1
  fi
  if ! swift "${RUNNER_TEMP:-/tmp}/gpui-pixels-probe.swift" "native-screenshots/$label.png"; then
    rm -f "native-screenshots/$label.png"
    echo "CAPTURE_UNAVAILABLE: blank or undersized capture rejected."
    return 1
  fi
  echo "CAPTURE_SUCCESS: $label, PID=$app_pid, WindowServer=$window_id"
  kill "$app_pid"
  wait "$app_pid" || true
  app_pid=""
}
capture gallery light gallery-macos-light
capture demo dark focus-desk-macos-dark
capture gallery light capsule-audit-macos --capsule-audit --audit-heights=15,40
capture gallery light capsule-audit-custom-large-macos --capsule-audit --audit-heights=45,50
capture gallery dark capsule-audit-custom-large-large-dark-macos --capsule-audit --audit-heights=45,50 --audit-text=large
capture gallery light capsule-audit-short-macos --capsule-audit --audit-heights=15,40 --audit-short
capture gallery light capsule-audit-custom-large-short-macos --capsule-audit --audit-short --audit-heights=45,50

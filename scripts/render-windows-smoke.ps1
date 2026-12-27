# Only capture a real foreground native client window. Reject unavailable or
# uniform framebuffers instead of publishing a misleading screenshot.
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class NativeWindow {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr hWnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr hWnd, ref POINT point);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr hWnd);
}
"@

function Capture-App([string]$Binary, [string]$Theme, [string]$Label, [string[]]$Extra = @()) {
    $env:MACOS_UI_CAPSULE_AUDIT = if ($Label -like "capsule-audit*") { "1" } else { "0" }
    $startArgs = @("--appearance=$Theme", "--compare-window")
    if ($Extra) { $startArgs += $Extra }
    $proc = Start-Process -FilePath "./target/debug/$Binary.exe" -ArgumentList $startArgs -PassThru -RedirectStandardError "native-screenshots/$Label.stderr.log" -RedirectStandardOutput "native-screenshots/$Label.stdout.log"
    try {
        $handle = [IntPtr]::Zero
        for ($i = 0; $i -lt 45; $i++) {
            $proc.Refresh()
            if ($proc.HasExited) { throw "CAPTURE_UNAVAILABLE: $Binary exited: $($proc.ExitCode)" }
            $handle = $proc.MainWindowHandle
            if ($handle -ne [IntPtr]::Zero -and [NativeWindow]::IsWindowVisible($handle)) { break }
            Start-Sleep -Seconds 1
        }
        if ($handle -eq [IntPtr]::Zero -or -not [NativeWindow]::IsWindowVisible($handle)) {
            throw "CAPTURE_UNAVAILABLE: no visible native HWND (runner may not have an interactive desktop)."
        }
        $screen = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
        if ($screen.Width -lt 900 -or $screen.Height -lt 600) { throw "CAPTURE_UNAVAILABLE: desktop is too small ($screen)" }
        [void][NativeWindow]::SetForegroundWindow($handle)
        Start-Sleep -Seconds 3
        if ([NativeWindow]::GetForegroundWindow() -ne $handle) { throw "CAPTURE_UNAVAILABLE: cannot put HWND in foreground." }
        $rect = New-Object NativeWindow+RECT
        if (-not [NativeWindow]::GetClientRect($handle, [ref]$rect)) { throw "CAPTURE_UNAVAILABLE: no client bounds." }
        $point = New-Object NativeWindow+POINT
        if (-not [NativeWindow]::ClientToScreen($handle, [ref]$point)) { throw "CAPTURE_UNAVAILABLE: no screen coordinates." }
        $width = $rect.Right - $rect.Left; $height = $rect.Bottom - $rect.Top
        $dpi = [NativeWindow]::GetDpiForWindow($handle)
        if ($dpi -eq 0) { throw "CAPTURE_UNAVAILABLE: no window DPI." }
        $logicalWidth = [Math]::Round($width * 96.0 / $dpi, 1)
        $logicalHeight = [Math]::Round($height * 96.0 / $dpi, 1)
        if ($width -lt 500 -or $height -lt 350) { throw "CAPTURE_UNAVAILABLE: client too small." }
        $bitmap = New-Object System.Drawing.Bitmap($width, $height)
        $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
        try {
            $graphics.CopyFromScreen($point.X, $point.Y, 0, 0, $bitmap.Size)
            $colors = New-Object 'System.Collections.Generic.HashSet[int]'
            for ($y = 0; $y -lt $height; $y += [Math]::Max(1,[int]($height/40))) {
                for ($x = 0; $x -lt $width; $x += [Math]::Max(1,[int]($width/40))) {
                    [void]$colors.Add($bitmap.GetPixel($x,$y).ToArgb())
                }
            }
            if ($colors.Count -lt 16) { throw "CAPTURE_UNAVAILABLE: uniform framebuffer rejected." }
            $bitmap.Save("native-screenshots/$Label.png",[System.Drawing.Imaging.ImageFormat]::Png)
            Write-Output "CAPTURE_SUCCESS: $Label, PID=$($proc.Id), HWND=$handle, physical_pixels=${width}x${height}, dpi=$dpi, logical_client=${logicalWidth}x${logicalHeight}, sampled_colors=$($colors.Count)"
        } finally { $graphics.Dispose(); $bitmap.Dispose() }
    } finally {
        if (-not $proc.HasExited) { Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue }
    }
}

try {
    Capture-App "gallery" "light" "gallery-windows-light"
    Capture-App "demo" "dark" "focus-desk-windows-dark"
    Capture-App "gallery" "light" "capsule-audit-windows" @("--capsule-audit", "--audit-heights=15,40")
    Capture-App "gallery" "light" "capsule-audit-custom-large-windows" @("--capsule-audit", "--audit-heights=45,50")
    Capture-App "gallery" "dark" "capsule-audit-custom-large-large-dark-windows" @("--capsule-audit", "--audit-heights=45,50", "--audit-text=large")
    Capture-App "gallery" "light" "capsule-audit-short-windows" @("--capsule-audit", "--audit-heights=15,40", "--audit-short")
    Capture-App "gallery" "light" "capsule-audit-custom-large-short-windows" @("--capsule-audit", "--audit-short", "--audit-heights=45,50")
} catch {
    Write-Output $_.Exception.Message
    exit 1
}
exit 0

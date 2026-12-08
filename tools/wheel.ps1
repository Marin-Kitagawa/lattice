param(
    [int]$X = 0,
    [int]$Y = 0,
    [int]$Clicks = 3,
    [int]$Dir = -1,
    [switch]$Horizontal
)
Add-Type -AssemblyName System.Windows.Forms
Add-Type @"
using System;
using System.Runtime.InteropServices;
public class W {
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int X, int Y);
    [DllImport("user32.dll")] public static extern void mouse_event(int dwFlags, int dx, int dy, int dwData, int dwExtraInfo);
}
"@
$win = Get-Process lattice | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
if (-not $win) { throw "lattice window not found" }
Add-Type @"
using System;
using System.Runtime.InteropServices;
public class R {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);
}
"@
$r = New-Object R+RECT
[R]::GetWindowRect($win.MainWindowHandle, [ref]$r) | Out-Null
[W]::SetCursorPos($r.Left + $X, $r.Top + $Y) | Out-Null
Start-Sleep -Milliseconds 120
for ($i = 0; $i -lt $Clicks; $i++) {
    if ($Horizontal) {
        [W]::mouse_event(0x01000, 0, 0, (120 * $Dir), 0)
    } else {
        [W]::mouse_event(0x0800, 0, 0, (120 * $Dir), 0)
    }
    Start-Sleep -Milliseconds 80
}
Write-Output "wheel $Dir x$Clicks at $($r.Left + $X),$($r.Top + $Y)"

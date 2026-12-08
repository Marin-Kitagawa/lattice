param(
    [int]$X1,
    [int]$Y1,
    [int]$X2,
    [int]$Y2,
    [string]$ProcessName = "lattice"
)
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public class Dragger {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint dx, uint dy, uint d, UIntPtr e);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int cmd);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int w, int hh, uint flags);
}
"@
[Dragger]::SetProcessDPIAware() | Out-Null
$p = Get-Process -Name $ProcessName -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
if (-not $p) { Write-Error "no window"; exit 1 }
$h = $p.MainWindowHandle
[Dragger]::ShowWindow($h, 9) | Out-Null
[Dragger]::SetWindowPos($h, [IntPtr](-1), 0, 0, 0, 0, 0x0001 -bor 0x0002) | Out-Null
$shell = New-Object -ComObject WScript.Shell
$ok = $shell.AppActivate($p.Id)
Start-Sleep -Milliseconds 350
$r = New-Object Dragger+RECT
[Dragger]::GetWindowRect($h, [ref]$r) | Out-Null
$sx = $r.Left + $X1
$sy = $r.Top + $Y1
$ex = $r.Left + $X2
$ey = $r.Top + $Y2
[Dragger]::SetCursorPos($sx, $sy) | Out-Null
Start-Sleep -Milliseconds 160
[Dragger]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero)
Start-Sleep -Milliseconds 140
for ($i = 1; $i -le 12; $i++) {
    $nx = [int]($sx + ($ex - $sx) * $i / 12)
    $ny = [int]($sy + ($ey - $sy) * $i / 12)
    [Dragger]::SetCursorPos($nx, $ny) | Out-Null
    Start-Sleep -Milliseconds 45
}
Start-Sleep -Milliseconds 120
[Dragger]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)
Write-Output ("drag {0},{1} -> {2},{3}" -f $sx, $sy, $ex, $ey)

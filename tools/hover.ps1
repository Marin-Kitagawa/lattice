param([int]$X, [int]$Y, [string]$ProcessName = "lattice")
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public class Hoverer {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
}
"@
[Hoverer]::SetProcessDPIAware() | Out-Null
$p = Get-Process -Name $ProcessName -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
if (-not $p) { Write-Error "no window"; exit 1 }
$h = $p.MainWindowHandle
$r = New-Object Hoverer+RECT
[Hoverer]::GetWindowRect($h, [ref]$r) | Out-Null
$sx = $r.Left + $X
$sy = $r.Top + $Y
[Hoverer]::SetCursorPos($sx, $sy) | Out-Null
Write-Output ("hover {0},{1}" -f $sx, $sy)

param([int]$X, [int]$Y, [string]$ProcessName = "lattice")
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public class Clicker2 {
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
[Clicker2]::SetProcessDPIAware() | Out-Null
$p = Get-Process -Name $ProcessName -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
if (-not $p) { Write-Error "no window"; exit 1 }
$h = $p.MainWindowHandle
[Clicker2]::ShowWindow($h, 9) | Out-Null
[Clicker2]::SetWindowPos($h, [IntPtr](-1), 0, 0, 0, 0, 0x0001 -bor 0x0002) | Out-Null
$shell = New-Object -ComObject WScript.Shell
$ok = $shell.AppActivate($p.Id)
Start-Sleep -Milliseconds 350
$fg = [Clicker2]::GetForegroundWindow()
$r = New-Object Clicker2+RECT
[Clicker2]::GetWindowRect($h, [ref]$r) | Out-Null
$sx = $r.Left + $X
$sy = $r.Top + $Y
[Clicker2]::SetCursorPos($sx, $sy) | Out-Null
Start-Sleep -Milliseconds 150
[Clicker2]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero)
Start-Sleep -Milliseconds 60
[Clicker2]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)
Write-Output ("activate={0} fg_is_target={1} click {2},{3}" -f $ok, ($fg -eq $h), $sx, $sy)

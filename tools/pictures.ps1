# Takes real pictures of the running program: pictures.ps1 plumedeck.exe out-folder
param([string]$Exe, [string]$Out)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -Namespace Plume -Name Shot -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)] public struct R { public int L, T, Rr, B; }
[DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr w, uint m, IntPtr a, IntPtr b);
[DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr w, out R r);
[DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr w, IntPtr dc, uint flags);
[DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr w, int x, int y, int cx, int cy, bool p);
'@
New-Item -ItemType Directory -Force $Out | Out-Null
$file = Join-Path $env:TEMP "plumedeck-$PID.dat"
$p = Start-Process $Exe -ArgumentList $file -PassThru
Start-Sleep 2; $p.Refresh()
$w = $p.MainWindowHandle
function Shot($name) {
    $r = New-Object Plume.Shot+R
    [void][Plume.Shot]::GetWindowRect($w, [ref]$r)
    $b = New-Object System.Drawing.Bitmap ($r.Rr - $r.L), ($r.B - $r.T)
    $g = [System.Drawing.Graphics]::FromImage($b)
    $dc = $g.GetHdc(); [void][Plume.Shot]::PrintWindow($w, $dc, 2); $g.ReleaseHdc($dc)
    $b.Save((Join-Path $Out "$name.png"))
}
function Key($k, $wait = 200) { [void][Plume.Shot]::PostMessageW($w, 0x0100, [IntPtr]$k, [IntPtr]0); Start-Sleep -Milliseconds $wait }
[void][Plume.Shot]::MoveWindow($w, 0, 0, 1000, 720, $true); Start-Sleep 1
Shot 'home'
$i = 0
foreach ($n in 'solitaire', 'spider', 'freecell', 'mines', 'mahjong') {
    Key (0x31 + $i) 1500; Key 0x44 600; Key 0x44 600; Shot $n; Key 0x1B 300; $i++
}
# It must close by itself, keep its games, and open them again.
if (-not $p.CloseMainWindow()) { throw 'it did not take the close' }
if (-not $p.WaitForExit(5000)) { throw 'it did not close' }
if ($p.ExitCode -ne 0) { throw "exit code $($p.ExitCode)" }
if ((Get-Item $file).Length -lt 400) { throw 'nothing was saved' }
$p = Start-Process $Exe -ArgumentList $file -PassThru
Start-Sleep 2; $p.Refresh(); $w = $p.MainWindowHandle
Shot 'again'
if ($p.HasExited) { throw 'it did not open its own file' }
$p.CloseMainWindow() | Out-Null; $p.WaitForExit(5000) | Out-Null
# The icon Windows shows for the file.
$icon = [System.Drawing.Icon]::ExtractAssociatedIcon($Exe)
$icon.ToBitmap().Save((Join-Path $Out 'icon.png'))

# The work Plumedeck is weighed at (see onemeg.json): opens every game, deals
# many times, plays by keyboard and mouse, fills the screen, and goes back to
# the start. onemeg passes the program's id in ONEMEG_PID.
$ErrorActionPreference = 'Stop'
Add-Type -Namespace Plume -Name Win -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr w, uint m, IntPtr a, IntPtr b);
[DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr w, int how);
'@
$w = (Get-Process -Id $env:ONEMEG_PID).MainWindowHandle
if ($w -eq [IntPtr]::Zero) { throw 'no window' }
function Key([int]$code, [int]$wait = 60) {
    [void][Plume.Win]::PostMessageW($w, 0x0100, [IntPtr]$code, [IntPtr]0)
    Start-Sleep -Milliseconds $wait
}
function Click([int]$x, [int]$y) {
    $at = [IntPtr](($y -shl 16) -bor $x)
    [void][Plume.Win]::PostMessageW($w, 0x0201, [IntPtr]1, $at)
    [void][Plume.Win]::PostMessageW($w, 0x0202, [IntPtr]0, $at)
    Start-Sleep -Milliseconds 40
}
[void][Plume.Win]::ShowWindow($w, 3)
foreach ($game in 0x31..0x35) {
    Key $game 900
    foreach ($round in 1..3) {
        foreach ($i in 1..8) { Key 0x44 }              # D: deal
        foreach ($i in 1..6) { Key 0x48 }              # H: hint
        foreach ($x in 200, 340, 480, 620, 760) { Click $x 420 }
        foreach ($k in 0x28, 0x27, 0x27, 0x0D, 0x26, 0x20, 0x1B, 0x25) { if ($k -ne 0x1B) { Key $k } }
        foreach ($i in 1..4) { Key 0x55 }              # U: undo
        Key 0x4E 900                                   # N: new game
    }
    Key 0x1B 300                                       # Esc: all games
}
[void][Plume.Win]::ShowWindow($w, 1)
Start-Sleep -Milliseconds 2500

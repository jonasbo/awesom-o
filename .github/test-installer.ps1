# Installs AWESOM-O, updates it from the tray menu and at a start, and uninstalls it. It uses the
# real folders of the account it runs in, so it only runs on GitHub.
param(
    [Parameter(Mandatory)] [string] $Setup,
    # Two versions above the one in the setup, and a folder to pack them in.
    [Parameter(Mandatory)] [string[]] $Newer,
    [Parameter(Mandatory)] [string] $Work
)
$ErrorActionPreference = 'Stop'
if (-not $env:GITHUB_ACTIONS) { throw 'This test removes an installed AWESOM-O. It only runs on GitHub.' }

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms, System.Drawing
Add-Type -Namespace Native -Name User -MemberDefinition @'
[DllImport("user32.dll", CharSet = CharSet.Unicode)]
public static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string name, string title);
[DllImport("user32.dll")]
public static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
[DllImport("user32.dll")]
public static extern bool PostMessage(IntPtr window, uint message, IntPtr w, IntPtr l);
'@

$app = "$env:LOCALAPPDATA\AwesomoApp"
$exe = "$app\current\awesomo-native.exe"
$preferences = "$env:LOCALAPPDATA\Awesomo3000\rust-preview.json"
$run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$name = 'AWESOM-O 3000 Rust'
New-Item $Work -ItemType Directory -Force | Out-Null

function Wait-Until([string] $What, [scriptblock] $Condition) {
    foreach ($i in 1..60) {
        $result = & $Condition
        if ($result) { Write-Host "OK $What"; return $result }
        Start-Sleep 1
    }
    $area = [System.Windows.Forms.SystemInformation]::VirtualScreen
    $image = [System.Drawing.Bitmap]::new($area.Width, $area.Height)
    [System.Drawing.Graphics]::FromImage($image).CopyFromScreen($area.Location, [System.Drawing.Point]::Empty, $area.Size)
    $image.Save("$Work\failure.png")
    Get-Process awesomo-native, Update -ErrorAction Ignore | Format-Table Id, ProcessName, MainWindowTitle | Out-Host
    foreach ($process in Get-Process awesomo-native -ErrorAction Ignore | Where-Object MainWindowTitle) {
        # The words of an error message.
        [System.Windows.Automation.AutomationElement]::FromHandle($process.MainWindowHandle).FindAll(
            [System.Windows.Automation.TreeScope]::Subtree, [System.Windows.Automation.Condition]::TrueCondition).Current.Name | Out-Host
    }
    Get-ChildItem $app -Recurse -ErrorAction Ignore | Select-Object -ExpandProperty FullName | Out-Host
    Get-Content "$app\velopack.log", "$env:LOCALAPPDATA\velopack\velopack.log" -Tail 60 -ErrorAction Ignore | Out-Host
    throw "timed out: $What"
}

# The robot's window in one process.
function Get-Robot([int] $Process) {
    $window = [IntPtr]::Zero
    while (($window = [Native.User]::FindWindowEx([IntPtr]::Zero, $window, 'AwesomoGpuPreview', [NullString]::Value)) -ne [IntPtr]::Zero) {
        $owner = [uint32]0
        [Native.User]::GetWindowThreadProcessId($window, [ref] $owner) | Out-Null
        if ($owner -eq $Process) { return $window }
    }
}

function Start-Robot {
    $process = Start-Process $exe -PassThru
    Wait-Until 'the robot opens' { Get-Robot $process.Id } | Out-Null
    $process
}

function Test-Version([string] $Version) {
    $file = "$app\current\sq.version"
    (Test-Path $file) -and ([xml](Get-Content $file -Raw)).package.metadata.version -eq $Version
}

function Wait-Download([string] $Version) {
    Wait-Until "$Version is downloaded" { Test-Path "$app\packages\AwesomoApp-$Version-*full.nupkg" } | Out-Null
}

function Stop-Robots {
    Get-Process awesomo-native -ErrorAction Ignore | ForEach-Object { $_.Kill(); $_.WaitForExit() }
}

New-Item (Split-Path $preferences) -ItemType Directory -Force | Out-Null
Set-Content $preferences '{"Size":140,"HideMinutes":0}'

$process = Start-Process $Setup '--silent' -Wait -PassThru
if ($process.ExitCode) { throw "setup failed: $($process.ExitCode)" }
if (-not (Get-ChildItem "$env:APPDATA\Microsoft\Windows\Start Menu\Programs" -Recurse -Filter 'AWESOM-O 3000.lnk')) {
    throw 'no Start menu shortcut'
}
Stop-Robots

# What the settings and the agent panel write, to see that updates keep and uninstalling removes it.
# A new Windows account may not have this key yet.
if (-not (Test-Path $run)) { New-Item $run | Out-Null }
New-ItemProperty $run $name -Value "`"$exe`"" -Force | Out-Null
$env:CLAUDE_CONFIG_DIR = "$Work\claude"
$env:CODEX_HOME = "$Work\codex"
$hooks = "$Work\claude\settings.json", "$Work\codex\hooks.json"
foreach ($agent in 'Claude', 'Codex') { Start-Process $exe $agent, 'connect' -Wait }
foreach ($file in $hooks) { if ((Get-Content $file -Raw) -notmatch 'AwesomoApp') { throw "no hooks in $file" } }

# From the tray menu.
& "$PSScriptRoot\pack.ps1" $Newer[0] "$Work\first"
$env:AWESOMO_UPDATES = "$Work\first"
$old = Start-Robot
Wait-Download $Newer[0]
$label = "Restart to update to $($Newer[0])"
$item = Wait-Until "the menu has '$label'" {
    $window = Get-Robot $old.Id
    # Close the menu of the last try, then right-click the tray icon.
    [Native.User]::PostMessage($window, 0x001F, 0, 0) | Out-Null
    [Native.User]::PostMessage($window, 0x800A, 0, 0x0205) | Out-Null
    Start-Sleep 1
    $byName = [System.Windows.Automation.PropertyCondition]::new(
        [System.Windows.Automation.AutomationElement]::NameProperty, $label)
    [System.Windows.Automation.AutomationElement]::RootElement.FindFirst(
        [System.Windows.Automation.TreeScope]::Descendants, $byName)
}
$item.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
Wait-Until 'the old version closes' { $old.HasExited } | Out-Null
Wait-Until "$($Newer[0]) opens" {
    (Test-Version $Newer[0]) -and (Get-Process awesomo-native -ErrorAction Ignore | Where-Object { Get-Robot $_.Id })
} | Out-Null
Stop-Robots

# At a start, but never while a companion is running.
& "$PSScriptRoot\pack.ps1" $Newer[1] "$Work\second"
$env:AWESOMO_UPDATES = "$Work\second"
$first = Start-Robot
Wait-Download $Newer[1]
Start-Robot | Out-Null
Start-Sleep 5
if ($first.HasExited -or -not (Test-Version $Newer[0])) { throw 'a second start disturbed the companion' }
Stop-Robots
Start-Process $exe
Wait-Until "the next start installs $($Newer[1])" {
    (Test-Version $Newer[1]) -and (Get-Process awesomo-native -ErrorAction Ignore | Where-Object { Get-Robot $_.Id })
} | Out-Null

if ((Get-ItemPropertyValue $run $name) -ne "`"$exe`"") { throw 'the update changed the startup entry' }
foreach ($file in $hooks) { if ((Get-Content $file -Raw) -notmatch 'AwesomoApp') { throw "the update removed the hooks in $file" } }

Start-Process "$app\Update.exe" 'uninstall', '--silent' -Wait
Wait-Until 'the app is uninstalled' { -not (Test-Path $exe) } | Out-Null
if ((Get-Item $run).GetValue($name)) { throw 'uninstalling left the startup entry' }
foreach ($file in $hooks) { if ((Get-Content $file -Raw) -match 'awesomo') { throw "uninstalling left hooks in $file" } }
if ((Get-Content $preferences -Raw | ConvertFrom-Json).Size -ne 140) { throw 'the preferences are gone' }
Write-Host 'OK uninstalling removes the startup entry and hooks, and keeps the preferences'

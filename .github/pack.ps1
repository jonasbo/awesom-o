# Packs the release build as an installer and an update package.
param(
    [Parameter(Mandatory)] [string] $Version,
    [Parameter(Mandatory)] [string] $Output
)
$ErrorActionPreference = 'Stop'
$source = Join-Path $PSScriptRoot '..\native-gpu'

# Everything in this folder is installed.
$folder = Join-Path $source 'target\package'
New-Item $folder -ItemType Directory -Force | Out-Null
Copy-Item "$source\target\release\awesomo-gpu.exe" "$folder\awesomo-native.exe"
Copy-Item "$source\Microsoft365.ps1" $folder

# Never use the ID Awesomo3000: Velopack empties %LOCALAPPDATA%\<ID>, and the preferences are in
# %LOCALAPPDATA%\Awesomo3000.
vpk pack --packId AwesomoApp --packTitle 'AWESOM-O 3000' --packAuthors jonasbo `
    --runtime win-x64 --packVersion $Version --packDir $folder --mainExe awesomo-native.exe --outputDir $Output `
    --icon "$source\assets\robot.ico" --shortcuts StartMenuRoot --delta None --noPortable --skip-updates
if ($LASTEXITCODE) { throw "vpk failed: $LASTEXITCODE" }

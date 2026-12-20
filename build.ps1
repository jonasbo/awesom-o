param([switch]$TestBuild,[switch]$Stage)
$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
$dest=if($TestBuild){'checks\test-build'}elseif($Stage){'checks\release\AWESOM-O-3000'}else{'AWESOM-O-3000'}
$env:DOTNET_CLI_HOME=Join-Path $PSScriptRoot 'obj\cli'
$env:DOTNET_CLI_TELEMETRY_OPTOUT='1'
$env:DOTNET_NOLOGO='1'
$env:DOTNET_CLI_USE_MSBUILD_SERVER='0'
foreach ($role in 'Desktop','Setup','Hook') {
    dotnet build Awesomo.csproj --disable-build-servers --configuration Release --output $dest "-p:Role=$role" "-p:BaseIntermediateOutputPath=obj/$role/" --verbosity quiet
    if($LASTEXITCODE){throw "$role build failed"}
}
New-Item -ItemType Directory -Force "$dest\app" | Out-Null
Copy-Item -Path index.html,awesomo3000.js,reactions.js,companion.js,workshop.js,cardboard.js,awesomo3000-parts.png,AWESOM-O-3000-cardboard-feet.png -Destination "$dest\app"
Copy-Item -Path lib\LICENSE.txt,lib\NOTICE.txt,README.md,Microsoft365.ps1 -Destination $dest
if(!$TestBuild){Compress-Archive -Path $dest -DestinationPath AWESOM-O-3000-Windows-x64.zip -Force}

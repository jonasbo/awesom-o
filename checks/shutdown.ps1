param([string]$Directory='checks\test-build')
$ErrorActionPreference='Stop'
$exe=(Resolve-Path (Join-Path $Directory "AWESOM-O 3000.exe")).Path
function Get-TestChildren {
 Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Where-Object { $_.CommandLine -match 'Awesomo3000Smoke' }
}
if(Get-TestChildren){throw 'An existing test profile is active'}
foreach($mode in '--test --exit-hidden','--test'){
 $child=Start-Process -FilePath $exe -ArgumentList $mode -WindowStyle Hidden -PassThru
 $seen=@{}
 $watch=[Diagnostics.Stopwatch]::StartNew()
 while(!$child.WaitForExit(250)){
  if($watch.Elapsed.TotalSeconds -gt 55){throw "Timeout in $mode"}
  foreach($proc in Get-TestChildren){$seen[$proc.ProcessId]=$true}
 }
 if($child.ExitCode -ne 0){Get-Content smoke.txt;throw "Exit $($child.ExitCode) in $mode"}
 if(!$seen.Count){throw "No renderer observed in $mode"}
 $survivors=@(Get-TestChildren)
 $others=@(Get-Process -Id ($seen.Keys + $child.Id) -ErrorAction SilentlyContinue)
 if($survivors.Count -or $others.Count){throw "Remaining processes in $mode $($survivors.ProcessId) $($others.Id)"}
 Write-Output "Passed $mode in $($watch.Elapsed.TotalSeconds)s. Host $($child.Id) and $($seen.Count) WebView2 processes exited."
}
Get-Content smoke.txt

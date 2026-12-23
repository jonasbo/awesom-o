# Optional user-started bridge. The companion itself never signs in or stores Graph tokens.
[CmdletBinding()]
param(
    [switch]$Mail,
    [switch]$Calendar,
    [switch]$Meetings,
    [switch]$Teams,
    [ValidateRange(60,900)][int]$IntervalSeconds=90,
    [switch]$SelfTest
)
$ErrorActionPreference='Stop'
$setup=Join-Path $PSScriptRoot 'awesomo-native.exe'
function Get-AwesomoNotice($Source,$Data,$Seen,[datetime]$Now){
    switch($Source){
        'Teams' {
            $activity=$Data.activity
            if($activity -ne $Seen.Activity){
                $Seen['Activity']=$activity
                if($activity -eq 'InACall'){return 'Teams Call'}
                if($activity -eq 'InAMeeting'){return 'Teams InMeeting'}
            }
        }
        'Mail' {
            foreach($item in $Data.value){
                if($item.importance -eq 'high' -and !$item.isRead -and $Seen.TryAdd($item.id,$Now)){'Outlook Mail'}
            }
        }
    }
}
function Get-AwesomoStarts($Data,[datetime]$Now,[bool]$TeamsOnly){
    foreach($item in $Data.value){
        if($item.isCancelled -or $item.isAllDay -or !$item.start.dateTime){continue}
        if($TeamsOnly -and $item.onlineMeetingProvider -ne 'teamsForBusiness'){continue}
        $starts=[datetimeoffset]::Parse($item.start.dateTime,[cultureinfo]::InvariantCulture,[Globalization.DateTimeStyles]::AssumeUniversal)
        if($starts.UtcDateTime -gt $Now){$starts.UtcTicks}
    }
}
$seen=[System.Collections.Generic.Dictionary[string,object]]::new()
if($SelfTest){
    $now=[datetime]::UtcNow
    $samples=@(
        @('Mail',@{value=@(@{id='a';importance='high';isRead=$false},@{id='b';importance='normal'})},'Outlook Mail'),
        @('Teams',@{activity='InACall'},'Teams Call'),
        @('Teams',@{activity='InAMeeting'},'Teams InMeeting')
    )
    foreach($sample in $samples){
        $result=@(Get-AwesomoNotice $sample[0] $sample[1] $seen $now)
        if($result.Count -ne 1 -or $result[0] -ne $sample[2]){throw "Failed $($sample[0])"}
        if(Get-AwesomoNotice $sample[0] $sample[1] $seen $now){throw "Duplicate $($sample[0])"}
    }
    $calendarData=@{value=@(
        @{onlineMeetingProvider='teamsForBusiness';start=@{dateTime=$now.AddMinutes(20).ToString('o')}},
        @{onlineMeetingProvider='teamsForBusiness';isCancelled=$true;start=@{dateTime=$now.AddMinutes(6).ToString('o')}},
        @{start=@{dateTime=$now.AddMinutes(10).ToString('o')}},
        @{start=@{dateTime=$now.AddMinutes(-5).ToString('o')}}
    )}
    $times=@(Get-AwesomoStarts $calendarData $now $true)
    if($times.Count -ne 1 -or $times[0] -ne $now.AddMinutes(20).Ticks -or @(Get-AwesomoStarts $calendarData $now $false).Count -ne 2){throw 'Calendar filtering failed'}
    'Offline Microsoft 365 checks passed.'
    return
}
if(!$Mail -and !$Calendar -and !$Teams -and !$Meetings){throw 'Choose -Mail, -Calendar, -Meetings, -Teams or a combination.'}
if(!(Get-Module -ListAvailable Microsoft.Graph.Authentication)){throw 'Install Microsoft.Graph.Authentication in PowerShell 7 before using this optional script.'}
if(!(Get-Process -Name 'awesomo-native' -ErrorAction SilentlyContinue)){throw 'Start the companion first and enable the desired sources in Desktop alerts.'}
Import-Module Microsoft.Graph.Authentication
$scopes=@()
if($Mail){$scopes+='Mail.ReadBasic'}
if($Calendar -or $Meetings){$scopes+='Calendars.ReadBasic'}
if($Teams){$scopes+='Presence.Read'}
Connect-MgGraph -Scopes $scopes -ContextScope Process -NoWelcome
$last=[datetime]::UtcNow
try{
    while(Get-Process -Name 'awesomo-native' -ErrorAction SilentlyContinue){
        $now=[datetime]::UtcNow
        foreach($key in @($seen.Keys)){if($key -ne 'Activity' -and $seen[$key] -lt $now.AddHours(-2)){$seen.Remove($key)}}
        $from=$now.ToString('yyyy-MM-ddTHH:mm:ssZ')
        # The rest of the day for the morning briefing, and at least two hours for the reminders.
        $until=@($now.AddMinutes(120).AddSeconds($IntervalSeconds),[datetime]::Today.AddDays(1).ToUniversalTime())|Sort-Object|Select-Object -Last 1
        $to=$until.ToString('yyyy-MM-ddTHH:mm:ssZ')
        $after=$last.ToString('yyyy-MM-ddTHH:mm:ssZ')
        $queries=[ordered]@{}
        if($Calendar -or $Meetings){$queries.Calendar="calendarView?startDateTime=$from&endDateTime=$to&`$select=start,isCancelled,isAllDay,onlineMeetingProvider&`$top=100"}
        if($Mail){$queries.Mail="mailFolders/inbox/messages?`$filter=receivedDateTime%20ge%20$after&`$select=id,importance,isRead&`$top=50"}
        if($Teams){$queries.Teams='presence'}
        foreach($source in $queries.Keys){
            try{
                $data=Invoke-MgGraphRequest -Method GET -Uri ("https://graph.microsoft.com/v1.0/me/"+$queries[$source]) -OutputType Hashtable
                if($source -eq 'Calendar'){
                    foreach($app in @('Teams','Outlook')){
                        if(($app -eq 'Teams' -and !$Meetings) -or ($app -eq 'Outlook' -and !$Calendar)){continue}
                        $times=@(Get-AwesomoStarts $data $now ($app -eq 'Teams') | Sort-Object -Unique)
                        $snapshot=if($times.Count){$times -join ','}else{'none'}
                        & $setup calendar $app $snapshot | Out-Null
                    }
                    continue
                }
                if($source -eq 'Mail'){$last=$now}
                $events=@(Get-AwesomoNotice $source $data $seen $now)
                if($events.Count){
                    $app,$eventName=$events[0].Split(' ')
                    & $setup emit $app $eventName | Out-Null
                }
            }catch{Write-Warning "Could not retrieve $source or reach the companion. Retrying after the interval."}
        }
        Start-Sleep -Seconds $IntervalSeconds
    }
}finally{Disconnect-MgGraph | Out-Null}

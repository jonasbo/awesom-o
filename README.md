# AWESOM-O 3000

## Windows companion

Extract the entire Windows x64 ZIP and open **AWESOM-O 3000.exe** inside the **AWESOM-O-3000** folder. Keep the two helper executables, DLLs and app folder beside the companion. Choose a stable location before connecting agents. The app uses .NET 11 Desktop Runtime for Windows x64 and the Microsoft Edge WebView2 Runtime. Startup with Windows is optional and off by default. The local build is unsigned.

Right-click the AWESOM-O 3000 icon in the Windows notification area to choose an action, enable sound, toggle Always on top, reset his position or exit. If he has walked away, use **Back to idle** in the notification area. Drag him to move him. The app remembers where you dropped him in %LOCALAPPDATA%\Awesomo3000. It stores WebView2 runtime data in the same folder. **Mechanical sounds** starts off. Enable it for pitch-bent beeps, clacks and short motor sounds. The sound, size and behaviour preferences persist in preferences.json beside position.txt.

**Settings** includes height, quiet idle, test celebrations, request notifications, the optional active application badge and startup. The badge checks only the foreground process name once per second while free. Startup adds or removes a current-user Run entry only when changed. The per-application script sources start disabled. The dedicated local mail input starts enabled.

The desktop normally uses a [WebView2 shared pixel buffer](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/javascript/sharedbufferreceivedevent) and a reusable transparent Windows bitmap. It targets 60 frames per second in motion, 6 during settled breathing, 3 with quiet idle selected, 24 while following the cursor at idle and 2 asleep. Fetch, Goodbye and Hide assistant unload WebView2 and release frame buffers when fully off-screen. A continuous round trip keeps the renderer for the immediate walk back. Gestures and pointer interaction bring the frame rate back up. Older WebView2 installations may use PNG transfer.

### Tray, sleep and hiding

The tray and executable use the same cardboard robot icon. **Exit AWESOM-O 3000** removes the tray icon immediately, stops monitoring, closes the activity panel and shuts down the dedicated WebView2 processes. **Hide assistant** keeps the tray and event listener available. Windows may put it in the hidden icons overflow. The desktop robot no longer opens a right-click menu. Right-click the tray icon for **Hide assistant**, **Show assistant**, **Actions**, **Idle gestures**, **Settings**, **Reminders, health and idle** and **Exit**. Double-click to show an absent or sleeping assistant or to open agent activity while awake.

**Fetch**, **Hide assistant** and automatic hiding use the nearer left or right edge of the current monitor. The right edge wins a tie. **Show assistant** walks in from the edge closest to the saved position. Drag the assistant to change that position.

Open **Reminders, health and idle** for these timers. Both measure the same period of inactivity. Set either to zero to disable it.

- Sleep is off by default. To see the sleeping animation, set a delay shorter than the hide delay. A sleeping robot is visible and can be clicked to wake up.
- After 15 idle minutes by default, he walks away. The app closes WebView2, releases the frame buffers and stops the animation timers. A tray process and local event listener stay available. Enabled health checks and meeting timers continue. An incoming event or a tray action starts the renderer again, which can take a few seconds. To stop the companion entirely choose **Exit**. Stop a separately running Microsoft 365 script with Ctrl+C.
- Idle gestures such as reading a paper, oiling a hinge and polishing the visor play every 15–40 seconds between gestures. Quiet idle spaces them 60–160 seconds apart. Reduced motion suppresses automatic gestures. Passive cursor tracking and gestures do not restart the hide countdown.

### Mail from another application

A mail application, rule or script can run the following command on receipt. The example runs from the project root. For a mail rule, use the full path to your installed helper. For integrations with separate program and arguments fields, select AwesomoSetup.exe and supply the single argument **mail**.

```powershell
& '.\AWESOM-O-3000\AwesomoSetup.exe' mail
```

The desktop companion must be running in the same Windows session. No account, mailbox access, sender or message text is required. This works while the robot is hidden. Repeated mail events during one reaction are combined. Disable **Accept mail notifications from local apps** to turn this input off. The sender application needs a rule or callback that invokes the command.

### Health alarm

Health monitoring is off on new installations. To enable it, open **Reminders, health and idle**, add your HTTPS endpoints and select **Monitor these HTTPS endpoints**. The default interval is 60 seconds. Enter one address per line. URLs are saved in plain text in local preferences. Use endpoints without secrets. The app sends read-only GET requests without cookies or redirects and times out after eight seconds.

Healthy responses must have a 2xx status and a recognized body such as Healthy, OK or UP. The app also accepts JSON status or healthy fields. Degraded, unreachable, HTTP errors, unrecognized responses and oversized bodies trigger an alarm. Each endpoint alerts once per incident and rearms after a healthy response. Check the tray health item for the latest status of each address. An unreachable result can also indicate a network problem on this machine. The alarm is independent of paused agent reactions. **Preview alarm** plays the animation without changing the service status.

### Codex and Claude Code

1. Start AWESOM-O 3000. Right-click his tray icon and choose **Agent activity**.
2. Select **Connect** for each agent you want to follow. Skip this step if the agent already says **Installed**. This changes that agent's user settings across projects. Each agent can be connected or removed independently.
3. In Codex, review the entries that run `AwesomoHook.exe Codex` under **Settings → Hooks** or use `/hooks` in the CLI. Trust the commands you recognize. **Installed** means the entries are present. Only Codex can show their trust status. See [Codex hook review](https://learn.chatgpt.com/docs/hooks).
4. Start a fresh session in the connected agent. Ask it to read a project file, edit a comment or run a test. Keep AWESOM-O 3000 running in the same Windows session. The **Test animation** button plays a local clap and does not check hook delivery.

| Reported activity | Robot reaction |
| --- | --- |
| New prompt or working between tools | Thinks |
| Reading or searching | Scans or uses binoculars |
| Editing | Retrieves the keyboard and types |
| Shell commands, builds or tests | Opens the terminal, assembles parts or runs a test bench |
| Explicit zero or nonzero test exit status | Green lights and claps, or red lights and smoke |
| Web lookup or download | Drives off and returns, carrying a parcel for downloads |
| Helper starts or returns | Deploys a small robot or accepts its report |
| Debugging or tool issue | Hunts a tiny bug with a magnifying glass |
| Compaction or longer task | Packs papers or watches a monitor and takes an oil break |
| Approval or input request | Jumps for attention, then waits |
| Reported tool issue or failed turn | Looks confused or shows an error |
| End of turn | Presents a paper without assuming success |

The chest badge identifies Codex in mint and Claude Code in amber. Hover over the tray icon for the latest activity. The panel groups sessions by source and shows the project folder, activity and a short session identifier. Activity is inferred from the events each agent emits. Brief gestures may finish after the corresponding tool returns. A pending request takes priority over routine work. After seven quiet seconds between tools he rests. Open tools time out after 30–75 seconds without another event. Pending requests stop animating after 90 seconds even if unanswered. A real long-running operation can outlast these visual timeouts. The source app remains authoritative. Claude idle prompts do not count as questions.

Click the robot while he waits, click a notification or double-click a session row to try switching to the agent app. This works best with one visible app window. For terminals, multiple windows or a particular thread, switch manually. All decisions stay in the agent app. **Pause reactions** silences animations and alerts while the panel keeps updating. Pause lasts until you quit. The notification choice is saved.

**Privacy and removal**

The helper reads hook JSON locally, classifies it and sends only the source, project folder name, event type, activity category, time and hashed identifiers through a Windows named pipe for your account and desktop session. It does not forward prompts, commands, full paths or tool results to the companion. Activity stays in memory. There is no network listener. Events received while the companion is closed are discarded. The helper does not approve, deny or edit agent actions.

The helper path is absolute. Use **Remove hooks** before moving or deleting the folder, then reconnect from the new location. The settings editor preserves unrelated entries and backs up an existing file beside it before replacing it. The defaults are `%USERPROFILE%\.codex\hooks.json` and `%USERPROFILE%\.claude\settings.json`. The app respects `CODEX_HOME` and `CLAUDE_CONFIG_DIR`. For [Claude Code](https://code.claude.com/docs/en/hooks), use a version supporting command hooks with an argument array.

From the executable directory, run `.\AwesomoSetup.exe Codex status` or `.\AwesomoSetup.exe Claude status` to check configuration. Replace `status` with `connect` or `remove` to change it.

### Optional Excel connection

Open a workbook in the Windows desktop version of Excel. Right-click the tray icon, then choose **Connect to running Excel**. This attaches to one running Excel instance for the session. Use **Disconnect Excel** before closing that instance. To reconnect, start Excel and choose Connect again.

| Excel activity | AWESOM-O 3000 |
| --- | --- |
| Change cells | Types for three seconds after the last edit |
| Open another workbook | Scans for three seconds |
| Sheet recalculates | Calculates when another Excel reaction is not playing |
| Finish a save | Shows success or error according to Excel's event |
| Choose Point to selected Excel cell | Moves beside the active cell and points left |

Active agent reactions take priority over automatic Excel reactions. Pointing uses the active pane's screen coordinates. Keep the selected cell visible with space on its right. Zoom, frozen panes and mixed display scaling can affect placement. The Excel connection is optional and requires local Excel automation support. The app does not edit workbook data or install an add-in. The Excel connection has not been tested with a live workbook.

## Optional Outlook and Teams bridge

For a reminder **five minutes before a Teams meeting**, enable **Teams** under **Settings**. Change the lead time from 1 to 120 minutes in **Reminders, health and idle**, or set it to 0 to disable scheduling. Start the bridge in PowerShell 7 from the companion folder after installing the module described below.

```powershell
.\Microsoft365.ps1 -Meetings
```

The **-Meetings** switch uses the signed-in user's Microsoft 365 calendar. It requests Calendars.ReadBasic and filters by the [Teams meeting provider](https://learn.microsoft.com/en-us/graph/api/resources/event?view=graph-rest-1.0). Meetings with only a pasted Teams link may be omitted. For all timed appointments enable the Outlook source and use **-Calendar** instead. **-Teams** alone watches presence. You may combine switches.

The bridge sends snapshots of upcoming UTC start times. The desktop schedules reminders locally, including while hidden. It skips past, cancelled and all-day events and combines events with the same start time. A new snapshot replaces the previous schedule, so changes are reflected after the next successful poll. Already scheduled reminders may still fire after the bridge stops. Disable scheduling to cancel them. No meeting subject or attendee details are sent to the robot.

The Windows companion has no Microsoft account access by default. The separate Microsoft365.ps1 process uses Microsoft Graph over HTTPS. In **Settings**, allow Outlook or Teams first. Enabling the source alone does not grant account access. Test a reaction locally from the companion folder with the commands below.

```powershell
.\AwesomoSetup.exe emit Outlook Mail
.\AwesomoSetup.exe emit Teams Call
.\Microsoft365.ps1 -SelfTest
```

For live use, open PowerShell 7 from that folder. Install the optional Microsoft.Graph.Authentication module if missing. Choose only the switches that you want. Run the bridge while the desktop companion is open, then sign in and review the requested delegated permissions. Organisation policies may require administrator consent.

```powershell
Install-Module Microsoft.Graph.Authentication -Scope CurrentUser
.\Microsoft365.ps1 -Mail -Calendar -Teams
```

- **-Mail** uses [Mail.ReadBasic](https://learn.microsoft.com/en-us/graph/api/user-list-messages?view=graph-rest-1.0) for high-importance unread mail arriving in the inbox since startup. It selects IDs, importance and read status.
- **-Calendar** uses [Calendars.ReadBasic](https://learn.microsoft.com/en-us/graph/api/calendar-list-calendarview?view=graph-rest-1.0) for upcoming appointments. It excludes all-day and cancelled events.
- **-Teams** uses [Presence.Read](https://learn.microsoft.com/en-us/graph/api/presence-get?view=graph-rest-1.0) on a work or school account for changes to InACall or InAMeeting. Presence can lag. Incoming ringing and chat mentions require different triggers. A separate Teams automation can emit a Mention event without sending chat text to the robot.

The script samples every 90 seconds by default. Set -IntervalSeconds between 60 and 900. Each poll considers up to 50 messages and 100 calendar events and combines simultaneous notices of the same kind. Short events can be missed. The bridge sends only source, event name and scheduled start times to the companion. Stop with Ctrl+C or close the robot. Authentication is scoped to the script process. To remove an existing consent grant use your Microsoft account or organisation settings.

## Other local event triggers

Enable each desired source in **Settings**, then call the included executable from that application's task, build, macro or automation. These are opt-in triggers. The companion does not scan your repositories, watch the clipboard, or install editor extensions or Git hooks. Active agent activity takes priority. Each local signal lasts at most five seconds.

```powershell
.\AwesomoSetup.exe emit VisualStudio Build
.\AwesomoSetup.exe emit VSCode Debug
.\AwesomoSetup.exe emit Git Commit
.\AwesomoSetup.exe emit Teams Mention
.\AwesomoSetup.exe emit Browser Download
.\AwesomoSetup.exe emit Windows LowBattery
.\AwesomoSetup.exe emit PowerShell Complete
.\AwesomoSetup.exe emit Docker Build
.\AwesomoSetup.exe emit Excel Calculate
```

The supported event names are Mail, Meeting, Call, Mention, Build, Debug, Test, Passed, Failed, Download, Command, Conflict, Commit, Merge, LowBattery, Complete, Error, Calculate and Idle. Use a fixed event name and keep private content out of the command line. The Windows source also listens for power status changes and warns once per drop to 15% battery or lower when unplugged.

For example, run this from a PowerShell build script in a project with tests. Adjust the helper path to match your installation. The script keeps the test exit code.

```powershell
$robot = '.\AWESOM-O-3000\AwesomoSetup.exe'
& $robot emit PowerShell Test
dotnet test
$result = $LASTEXITCODE
if ($result -eq 0) { & $robot emit PowerShell Passed } else { & $robot emit PowerShell Failed }
exit $result
```

## Browser preview

Open [index.html](index.html) in a modern browser. Keep awesomo3000.js, cardboard.js, workshop.js, companion.js, reactions.js, awesomo3000-parts.png and AWESOM-O-3000-cardboard-feet.png beside it.

Choose **Walk** or **Run** to cross the stage and turn around at each end. Turn on **Sound** for alternating foot taps. Choose **Idle** to walk back to the middle. **Fetch**, **Return** and the **Attention** lap use the same feet.

## Try it

- Choose **Grip** to watch the mittens open and close. Choose **Clap** for five claps with optional sound. Both are under Reaction in the preview and Actions on the desktop.
- Set Expression to Automatic to let actions control the eyes. Selecting a specific expression overrides the automatic eye shapes. Playing a reaction resets the expression to Automatic.
- Move the pointer around the stage while AWESOM-O 3000 is idle. Drag him up by the head and release. Double-click him for a salute.
- Choose Fetch. Once he leaves, choose Carrying under Reaction and press Play. He returns with a document. Select Presenting to show a sample chart.
- Choose Waiting to see reminders that gradually quiet down. Click AWESOM-O 3000 to acknowledge. In the standalone browser, Idle and Waiting each lead to sleep after five minutes. The desktop uses its own settings. Click him or send another task to wake him.
- The idle gesture menu previews individual gestures. During normal idle time, AWESOM-O 3000 randomly chooses a gesture every 15–40 seconds.

## Connect a browser app

The controller is available on the window containing the preview. It accepts case-insensitive action names. Calls return true for a recognized action and false otherwise. A request can be queued while AWESOM-O 3000 finishes a lap or returns from offscreen.

```js
window.awesomo3000.setState('scanning')
console.log(window.awesomo3000.getState())
console.log(window.awesomo3000.states)
```

A host can also use same-window events. The notification reports the start of a state, including its transition. It does not signal that a real task has finished.

```js
window.addEventListener('awesomo3000:state', event => {
  console.log('AWESOM-O 3000 entered', event.detail.state)
})

window.dispatchEvent(new CustomEvent('awesomo3000:action', {
  detail: { state: 'thinking' }
}))
```

### Action lifecycle

| Behavior | Actions |
| --- | --- |
| Continue until changed | Typing, Thinking, Attention, Scanning, Calculating, Warning, Carrying, Presenting, Sleep, Coding, Terminal, Welding, Wiring, Building, Searching, Debugging, Testing, Monitoring, Packing |
| Settle into sleep | Idle, Waiting |
| Play once and return to idle | Success, Error, Confused, Idea, Celebrating, Pointing, Salute, Wake, Peek, Catch, Grip, Clap, Passed, Failed, Deploy, Report, Package, Results, Brake, Farewell, Mail, Meeting, Alarm |
| Leave the stage and stay away | Fetch, Goodbye |
| Return to center | Return |

When away, any normal task brings AWESOM-O 3000 back before it begins. The preview suspends its animation loop and reports Fetch while parked off-screen. The desktop keeps its tray and event listener available. A pending agent fetch uses a single wake timer for the next animation change. A completion event can bring him back earlier. Return from center previews the entire trip.

In the standalone browser preview, pointer tracking and dragging are limited to the stage. The document, chart and calculations are illustrative. Excel and agent connections require the Windows companion.

## Building from source

Run `.\build.ps1` in PowerShell on Windows with the .NET 11 SDK installed. The first build of a fresh checkout restores the pinned WebView2 and Excel interop packages from NuGet. An existing complete offline dependency set under `lib` is also supported. The build produces the `AWESOM-O-3000` folder and the Windows ZIP.

Git includes source, runtime artwork, tests and third-party notices. Generated releases, local settings, captures and dependency binaries stay out of version control. Review `git status --short` and `git diff --cached` before committing. When adding new project files, check the allowlist in `.gitignore`. Keep personal endpoints in the tray settings.

## Source checks

Run the checks sequentially in PowerShell from the source workspace. The build uses the .NET 11 SDK, System.Text.Json, WebView2 1.0.2903.40 and embedded Excel interop types from the 15.0.4795.1001 package. Exit the desktop copy before rebuilding or use .\build.ps1 -TestBuild to build under checks\test-build. Use --benchmark instead of --test to measure frame delivery and a five-second off-screen Fetch in benchmark.txt.

```powershell
node test.cjs
.\build.ps1
.\AWESOM-O-3000\AwesomoSetup.exe --self-test
.\checks\shutdown.ps1 -Directory AWESOM-O-3000
```

Run `.\icon.ps1` after editing IconArt.cs to regenerate the multi-size icon and the preview in checks/icon-preview.png. The shutdown check briefly registers a test tray icon, exercises the Exit command while hidden and again with the activity panel open, and checks for surviving processes after each run.

The helper test uses temporary settings and simulated agent events. The offscreen test exercises native rendering, travel, sleep, wake and both agents through the real helper and an isolated pipe. It also checks WebView2 shutdown and restart through the mail command, calendar scheduling and alarm recovery with simulated inputs. No endpoint requests are made in test mode. It writes smoke.txt, desktop-check.png and, when the checks folder exists, checks/agent-panel.png. Neither test installs hooks.

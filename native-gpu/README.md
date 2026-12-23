# AWESOM-O 3000 for Windows, native Rust build

## Controls

Install AWESOM-O as the [parent README](../README.md#install) describes, or copy your own target/release/awesomo-gpu.exe to awesomo-native.exe. It needs Windows x64 with hardware Direct3D 11. Drag with the left button. Right-click cycles the actions. The tray menu groups the reactions, offers Fetch and Return under Travel and has the newer acts under Shows. Fetch walks to the nearest edge and parks. Choose another action to bring the robot back. Return from home runs a full round trip. Requests during a departure wait until the robot reaches the edge. Attention finishes its current arc before switching. Keys 1 through 4 select an action when focused. Middle-click or Escape exits.

Right-click the tray robot to select an action, change height, toggle always-on-top, quiet idle, optional synthesized sound or pause, reset position, hide, restore or exit. The app imports compatible preferences and position from the original once and writes only its own rust-preview.json in the same local app data folder. The window region follows the painted shapes with a small margin around edges, so empty corners pass clicks through. Dragging triggers lift and landing poses. A double-click salutes and a tap wakes a sleeping robot. Idle eyes track nearby cursor movement. Use Idle gestures to preview any of the 7 gestures. Sleep after and Hide after use one inactivity clock. Neither passive tracking nor automatic gestures reset it. The renderer drops its material atlas while parked. Several prop effects use simplified artwork or motion. The keyboard travels from behind the torso and can reverse direction during a state change. Rust samples the joint targets, secondary motion and footwork in real time. Direct2D draws onto a Direct3D 11 swap chain via DirectComposition. The shared 2048 × 3840 BGRA material texture uses 30 MiB. Memory and power savings have not been established.

## Idle and usage

Awake idle targets 30 fps. Quiet idle reduces gesture frequency. Coding and Terminal use a side-facing laptop. Typing keeps the separate keyboard. Mechanical repair gestures, welding and wiring are excluded from normal use.

Every 30 seconds the listening companion checks recent local Codex session files under CODEX_HOME or the default user .codex folder for token_count rate limits. It reads up to 512 KiB from each of four recent files when the latest file changes. It keeps only the used percentages and reset times in memory and sends nothing. At 5% or less remaining in a five-hour or weekly window of Codex or Claude he looks tired until reset or a newer reading clears it. Missing records can delay changes. Preview and smoke modes do not read session files.

## Speech, shows and the working day

He explains himself in a speech bubble that lets clicks through. Choose Robot, Plain or Off under **Voice** in the tray menu. Agent questions stay in the bubble until they are answered. He speaks up about finished turns of 20 seconds or more, and about test results when they change. If an approval stays open he reminds you after 30 seconds, knocks on the glass after one minute and holds up a sign after two. Quiet idle turns that off. A question lapses after five minutes.

Click him while an agent waits, or in the 20 seconds after it finished, to go to its window. The hooks send the window of the terminal and the process ids of the agent's parents for that. An editor with several windows opens the one that has the project folder in its title. Windows Terminal opens the right window, but not the right tab. Without a match he looks for a single window of an app called Claude or Codex, as before.

The needle on his chest shows the fullest 5-hour or weekly limit of Codex and Claude, and the red part starts at 80%. He warns at 80% and 95%. Codex limits need nothing. For Claude, choose **Show Claude limits on his gauge** in the tray menu. That adds a status line to Claude Code, because only a status line receives the limits. It works in the terminal, for Claude subscriptions, and leaves a status line of your own alone. In that case let your script pass its input to `awesomo-native.exe --statusline`. The buttons light up red for a failed turn or test run, yellow for a waiting agent and green for a finished turn.

**Focus timer** puts him to work beside you. Until it ends he only mentions waiting agents, limits and alerts. Then he rings, and complains if you do not take a break. **Daily report** counts turns, test runs, waiting time and focus minutes. It appears at 17:00 or a time you pick, once you are at the computer. The counts are in `today.json` next to the preferences and start over every day. That file also keeps the project names of unfinished agent work, for the morning briefing.

Double-click him, or choose **Ask a question…** in the tray menu, to ask him something. [Claude Code](https://code.claude.com/docs) must be installed and signed in, because it answers with your own subscription. The answer appears in his bubble, in at most about 50 words, also when his voice is off. Every question is a new `claude -p` call with a short prompt of its own, without your CLAUDE.md, hooks, plugins or MCP servers. It carries only the last three questions and answers, cut at 500 characters each, and he forgets them after 15 minutes of silence. So the context cannot grow, and nothing is saved. Web search is the only tool that Claude gets there: it cannot read files or run commands.

**Morning briefing** appears once a day between 05:00 and 12:00, when you are at the computer. It tells three things, and stays away if there is nothing to tell:

- Today's meetings. He reads them from classic Outlook if it is open. The new Outlook does not allow that. Microsoft365.ps1 with -Calendar or -Meetings also works if its source is on under Desktop alerts, but it only passes the times.
- Your open pull requests, and how many wait for your review. He asks the [GitHub CLI](https://cli.github.com), so install `gh` and run `gh auth login` once. He does not see or store its token.
- Agents that waited for you, stopped with an error, left failing tests or did not finish. He tells it on one morning only and forgets it after five working days.

**Show now** repeats it at any time, and says which source is missing.

**Calls and screen sharing** has two choices, which are both on:

- **Step aside during calls**: he walks off the screen and makes no sound or notification while an app uses the microphone or camera for longer than ten seconds, during a PowerPoint slide show, and in the presentation mode of Windows. He returns about 20 seconds after it ends and sums up what he kept to himself. Windows records which app uses the microphone, and he looks at that record every two seconds. He never opens the microphone. If an app listens all day, mark it in the same menu as not a call. **Show assistant** brings him back during a call. A call that you join without a microphone or camera goes unnoticed.
- **Stay out of shared screens and screenshots**: you see him and his bubble, but shared screens, recordings and your own screenshots do not. Turn it off to take his picture. It needs Windows 10 version 2004 or newer. The tray menu and the settings windows are not covered.

Three failed test runs in a row in one project earn a funeral. 10, 25 and every 50 passes in a row earn a cape. Poke him five times in four seconds and his head comes loose. When he is bored for 45 to 90 minutes he pitches a movie, never during a focus timer, a full-screen app or while agents work. **Outfit** follows the season: a Santa hat from 6 to 26 December, a party hat at New Year, bunny ears at Easter and a witch hat before Halloween.

## Settings and monitoring

Open Settings from the tray to enter a height from 100 to 200 pixels, set idle timers up to 1440 minutes and meeting reminders up to 120 minutes, or change appearance, notifications and event sources. Start with Windows manages a separate current-user Run value named AWESOM-O 3000 Rust. Only one companion can own the agent pipe.

Health monitoring starts disabled. Enter up to 32 HTTPS URLs, one per line, enable monitoring and save. Use endpoints without credentials, secrets or fragments. URLs are saved in the local preferences file. Checks run only in the listening companion, never in preview, smoke or benchmark mode. The interval is 15 to 3600 seconds. A new failure triggers Alarm even while agent reactions are paused. An endpoint must recover before it can trigger another alarm. Click the balloon or open Settings to inspect results. Preview alarm only plays the reaction.

The monitor uses Windows WinHTTP with certificate validation, no automatic authentication, no cookies and no redirects. Responses are limited to 64 KiB with an eight-second report deadline. Success requires HTTP 2xx and a healthy text or JSON value such as OK, healthy, up, true or pass. The test suite checks the transport against a local HTTP fixture in the test build only. Release checks always require HTTPS.

## Excel

Open a workbook in Windows desktop Excel. Right-click the tray robot and choose Connect to running Excel. Disconnect Excel ends the subscription. This connection lasts for the session and is independent of the Excel script signal setting. The app attaches to one running Excel instance through Windows COM. It does not start Excel, change workbook contents, save a file or install an add-in.

Worksheet edits trigger Typing, opening a workbook triggers Scanning, and a completed save triggers Success or Error. Recalculation triggers Calculating when the previous reaction has finished. Active agents take precedence. Choose Point to selected Excel cell to position the robot beside a visible cell. This uses the active pane and scales the pointing offset to the robot height. Leave space on the right of the cell.

The automated tests use simulated COM callbacks and cell geometry. Live desktop Excel, frozen panes and mixed-DPI displays still need verification.

## Desktop alerts

Use Desktop alerts in the tray to enable individual sources. Local mail starts enabled. Meeting reminders default to five minutes before the start. Choose Off to disable reminders. Windows also watches for a change to battery power at 15% or less. The app combines repeated mail and meeting requests. Pending agent requests have priority.

Run these examples from the folder of the executable with the companion listening. Enable Git and Teams for those examples.

    .\awesomo-native.exe mail
    .\awesomo-native.exe emit Git Commit
    .\awesomo-native.exe emit Teams Call
    .\awesomo-native.exe calendar Teams none

Use the source and signal names in the parent README. Each calendar command replaces one Teams or Outlook snapshot with up to 100 comma-separated UTC ticks (100 ns since 0001-01-01) or none. The optional Microsoft365.ps1 in this folder uses the Rust executable for delivery. Run .\Microsoft365.ps1 -SelfTest for offline checks. The optional live bridge requires PowerShell 7, Microsoft.Graph.Authentication and user sign-in. Use -Meetings for Teams meetings or -Calendar for all timed Outlook appointments. Enable the corresponding source first. The companion does not need the bridge for local events.

## Sound effects

Turn on Sound effects in the tray menu. Rust synthesizes the action cues, alternating footsteps, contact clicks and landing chime on a background thread. Overlapping sounds share a 48 kHz mono PCM stream. The device closes after the queue drains. The score test compares the 47 original states with the mechanism calls recorded from companion.js in src/audio.json. Oscillator harmonics and the noise texture can differ from Web Audio. The ignored silent_output test needs a Windows playback device.

## Event compatibility

Normal launch listens on the current Windows user and session pipe. If another instance already owns it, Rust runs in preview mode. Use --preview to run without listening, or --agents to require ownership. Double-click the tray icon to open Agent activity. Inspect requests and child sessions, switch to an agent, pause reactions or configure notifications, test celebrations and active app badges. Approvals stay in the agent app.

Launching the companion leaves hook files alone. Connect replaces recognized AwesomoHook.exe entries for that agent with calls to this executable. Existing settings are backed up alongside the file. Remove Rust hooks removes the Rust entries only. Keep the executable in place after connecting. For the command line use awesomo-native.exe Codex status, connect or remove. Substitute Claude for Codex to manage Claude Code. The same binary accepts --hook Codex or --hook Claude with JSON on stdin. Add --test on both sides for an isolated test pipe. The board tracks requests, tool completion, subagents and expiry. Research, downloads and generic tools use the silent Phone animation. It can also be previewed under Results and helpers. Download completion shows Package. Other tools keep their dedicated animations. Agent work stays on screen. Only the idle hide timer triggers automatic departure. Goodbye waves in place. Manual Hide, Fetch and Return are still available. Use --panel-test for a synthetic offscreen panel capture.

Run --smoke for a short desktop test without loading or saving preferences.
## Build and test

Use stable Rust on Windows x64. Keep the executable at the configured path after connecting agent hooks.

    cargo build --release --locked
    $env:AWESOMO_NATIVE = (Resolve-Path .\target\release\awesomo-gpu.exe).Path
    cargo test --release --locked -- --include-ignored
    Start-Process $env:AWESOMO_NATIVE -ArgumentList '--smoke --capture' -Wait

The optional tests need a free test pipe, local loopback and an audio device. The smoke run exercises the four height presets and verifies the projected window mask against GPU readbacks. Use --benchmark for presentation timing. The optional Microsoft 365 bridge has separate PowerShell requirements.

## Release

Raise `version` in Cargo.toml, run a build so Cargo.lock follows, and merge that into main. The Windows workflow tests the installer and two updates, and publishes a [GitHub release](https://github.com/jonasbo/awesom-o/releases) if that version has none yet. Installed copies update to it.

[Velopack](https://velopack.io) makes the installer and the update package in .github/pack.ps1. Its package ID is `AwesomoApp` and must not become `Awesomo3000`: Velopack installs into `%LOCALAPPDATA%\<package ID>` and empties that folder when it installs or uninstalls, and `%LOCALAPPDATA%\Awesomo3000` holds the preferences.

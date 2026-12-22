# AWESOM-O 3000

The Windows companion is a standalone Rust application using Direct3D 11 and DirectComposition. See the [controls, integrations and build instructions](native-gpu/README.md).

## Install

Download [the installer](https://github.com/jonasbo/awesom-o/releases/latest/download/AwesomoApp-win-Setup.exe) from the [releases](https://github.com/jonasbo/awesom-o/releases) and run it. It installs AWESOM-O for your Windows user and needs no administrator rights. The installer is not signed, so Windows may warn about an unknown publisher: choose **More info → Run anyway**.

AWESOM-O asks GitHub for a new version when it starts and every four hours, and downloads it in the background. Choose **Restart to update** in the tray menu, or it is installed the next time AWESOM-O starts. The tray menu shows the installed version.

If you ran a copied awesomo-native.exe before, exit it first. The installed app keeps its preferences. Turn on **Start with Windows** again, and press Connect again for each agent in **Agent activity**, so both use the installed copy. A copied or self-built exe never updates itself.

Uninstall it in Windows Settings. That also removes the startup entry and the agent hooks of the installed copy. Your preferences stay in `%LOCALAPPDATA%\Awesomo3000`.

The original cardboard artwork and icon are preserved here. Rust embeds its textures and icon at build time.

Run the following examples from `%LOCALAPPDATA%\AwesomoApp\current`, or from native-gpu with your own build.

## Other local event triggers

Enable each desired source in **Settings**, then call the included executable from that application's task, build, macro or automation. These are opt-in triggers. The companion does not scan your repositories, watch the clipboard, or install editor extensions or Git hooks. Active agent activity takes priority. Each local signal lasts at most five seconds.

```powershell
.\awesomo-native.exe emit VisualStudio Build
.\awesomo-native.exe emit VSCode Debug
.\awesomo-native.exe emit Git Commit
.\awesomo-native.exe emit Teams Mention
.\awesomo-native.exe emit Browser Download
.\awesomo-native.exe emit Windows LowBattery
.\awesomo-native.exe emit PowerShell Complete
.\awesomo-native.exe emit Docker Build
.\awesomo-native.exe emit Excel Calculate
```

The supported event names are Mail, Meeting, Call, Mention, Build, Debug, Test, Passed, Failed, Download, Command, Conflict, Commit, Merge, LowBattery, Complete, Error, Calculate and Idle. Use a fixed event name and keep private content out of the command line. The Windows source also listens for power status changes and warns once per drop to 15% battery or lower when unplugged.

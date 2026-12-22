# AWESOM-O 3000

The Windows companion is a standalone Rust application using Direct3D 11 and DirectComposition. Run native-gpu/awesomo-native.exe or see the [controls, integrations and build instructions](native-gpu/README.md).

The original cardboard artwork and icon are preserved here. Rust embeds its textures and icon at build time.

Run the following examples from native-gpu.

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

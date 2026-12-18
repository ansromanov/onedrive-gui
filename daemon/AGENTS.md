# daemon

See the [project guide](../AGENT-GUIDE.md).

- `daemon/` (Rust) — runs one `onedrive --monitor --confdir <account>` per account, parses its output, serves status on D-Bus (`org.onedrivegui.Daemon`).
- `app/` (C++/Qt6/QML) — tray icon, flyout, settings, notifications; talks only to the daemon.

Use the verification commands in the linked guide. Follow the project testing rules for behavior changes.

# daemon

Подробные общие правила находятся в [руководстве](../AGENT-GUIDE.md).

- `daemon/` (Rust) — runs one `onedrive --monitor --confdir <account>` per account, parses its output, serves status on D-Bus (`org.onedrivegui.Daemon`).
- `app/` (C++/Qt6/QML) — tray icon, flyout, settings, notifications; talks only to the daemon.

Проверяй изменения командой из раздела Gate в руководстве. Для изменения поведения соблюдай правила тестирования проекта.

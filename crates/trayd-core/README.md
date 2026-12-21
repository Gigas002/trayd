# trayd-core

The StatusNotifier tray host over D-Bus: it registers as the watcher (or uses the one
running), follows the items as they come and go, reads their properties, icons and
DBusMenus, and calls them (activate, scroll, a menu row). No IPC, no command line.

May depend on: no workspace crate; restricted libraries: `zbus`
([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `host` | `TrayHost`: the items, their menus and icons, and the calls on them |
| `dbus` | The D-Bus interfaces: the watcher, an item, a DBusMenu |
| `model` | The items, menus, icons and scroll orientation as plain types |
| `error` | `TrayError` |

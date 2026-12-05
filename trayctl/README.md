# trayctl

One-shot tray commands over trayd's socket: list or follow the items, activate, scroll or
middle-click one, or walk its menu through a dmenu-style picker (tofi, rofi, fuzzel).

May depend on: `trayd-app`; restricted libraries: `clap`, `tracing-subscriber`
([docs/CRATES.md](../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `cli` | The flags and subcommands, and running them |
| `dmenu` | The picker: menu rows in, the chosen row out |
| `ipc` | The socket client |
| `logger`, `error` | Logging; the binary's errors |

# tray-tui

The tray in a terminal, over trayd's socket (`trayd-app`'s client): the items, their menus and submenus,
activation; it follows the tray as items come and go.

May depend on: `trayd-app`, `trayd-tui-ui`; restricted libraries: `clap`, `ratatui`,
`toml`, `tracing-subscriber` ([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `config`, `logger` | The config file; logging, paused while the screen is drawn |
| `ui` | The loop over its ports (the input, the daemon's news, the terminal, the `Tray`); `input`: the terminal's keys |
| `screens::tray` | The screen: state (items, cursor, the menu stack, status), `view_model`, `view` |
| `widgets` | The item list, a menu, the status line |
| `app` | Start-up: the first snapshot, the subscription, the terminal, the socket as the `Tray` port |
| `error` | The binary's errors |

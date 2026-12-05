# tray-tui

The tray in a terminal, over trayd's socket (`trayd-app`'s client): the items, their menus and submenus,
activation; it follows the tray as items come and go.

May depend on: `trayd-app`, `trayd-tui-ui`; restricted libraries: `clap`, `ratatui`,
`toml`, `tracing-subscriber` ([docs/CRATES.md](../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `config`, `logger` | The config file; logging, paused while the screen is drawn |
| `app` | The terminal, the loop, the items and menu views |
| `error` | The binary's errors |

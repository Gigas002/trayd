# trayd

The tray daemon: hosts the tray with `trayd-core` and serves it on a Unix socket
([docs/IPC.md](../../docs/IPC.md)); `trayd ping` asks a running daemon if it answers.

May depend on: `trayd-core`, `trayd-app`; restricted libraries: `clap`, `toml`,
`tracing-subscriber` ([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `cli`, `config`, `logger` | The flags, the config file, logging |
| `daemon` | Runs the host and the socket server until a signal |
| `ipc` | The socket server (on `trayd-app`'s protocol and codec), and `ping` |
| `error` | The binary's errors |

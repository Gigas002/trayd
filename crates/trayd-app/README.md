# trayd-app

What trayd's frontends share: the IPC protocol ([docs/IPC.md](../../docs/IPC.md)), its line
codec, the socket client, and the items as trayctl prints them. The daemon's server stays
in `trayd`.

May depend on: `trayd-core`; restricted libraries: `serde_json`
([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `protocol` | The requests, responses and events |
| `codec` | One JSON line per message; the request size limit |
| `client` | `IpcClient`: ping, items, menus, activate, scroll, the context menu, subscribe |
| `output` | The items as JSON for scripts (`trayctl items`, `trayctl subscribe`) |

# The crates

Every crate of trayd, what it may depend on and what it owns. **This structure is a
rule**: a change to it needs a reason, the user's agreement, and lands here first. The
template's `scripts/check_crates.py` (the `crates` gate) checks every manifest against the
table and the diagram below. The layers and why they exist are in
[ARCHITECTURE.md](ARCHITECTURE.md) §1 and §14; what the code doesn't follow yet is in its
§0, "Migration pending".

The crates sit at the repository root, each in the folder of its name (planned ones
included), not in `crates/`.

## The graph

Arrows point from a crate to what it may depend on. Dependencies point down only.

```mermaid
flowchart TD
    subgraph l0 [Frontends: binaries]
        trayd[trayd]
        trayctl[trayctl]
        tray_tui[tray-tui]
    end
    subgraph l1 [Design system: no domain logic]
        trayd_tui_ui[trayd-tui-ui: planned]
    end
    subgraph l2 [Use cases]
        trayd_app[trayd-app: planned]
    end
    subgraph l3 [Domain and its IO]
        libtrayd[libtrayd]
    end

    trayd_app --> libtrayd
    trayd --> libtrayd
    trayd --> trayd_app
    trayctl --> trayd_app
    tray_tui --> trayd_app
    tray_tui --> trayd_tui_ui
```

## The rules

<!-- crates:begin -->
| Crate | Depends on | Tests also use | Restricted dependencies |
| ----- | ---------- | -------------- | ----------------------- |
| `libtrayd` |  |  | `zbus` |
| `trayd-app` | `libtrayd` |  | `serde_json` |
| `trayd-tui-ui` |  |  | `ratatui` |
| `trayd` | `libtrayd`, `trayd-app` |  | `clap`, `toml`, `tracing-subscriber` |
| `trayctl` | `trayd-app` |  | `clap`, `tracing-subscriber` |
| `tray-tui` | `trayd-app`, `trayd-tui-ui` |  | `clap`, `ratatui`, `toml`, `tracing-subscriber` |
<!-- crates:end -->

- **Depends on**: the workspace crates a crate may use; **Tests also use**: the workspace
  crates and restricted libraries its tests may add (`[dev-dependencies]`: a live test
  driving a compositor or a bus). Anything else is an error.
- **Restricted dependencies** are the libraries that decide a terminal, a toolkit, a
  display protocol, a command line, a file format or a backend. Each may appear only in the
  crates that list it; every other library is free to use by the rules of ARCHITECTURE.md
  §10. The restricted libraries:
  <!-- restricted:begin -->
  `clap`, `crossterm`, `dirs`, `ratatui`, `serde_json`, `toml`, `tracing-subscriber`, `zbus`
  <!-- restricted:end -->
- A table lists what is **allowed**, not what is used: an edge can be added here before
  its first use.

## Who owns what

| Crate | Layer | Owns | Never |
| ----- | ----- | ---- | ----- |
| `libtrayd` | Domain and its IO | The StatusNotifier tray host over D-Bus: items, menus, the model | argument parsing, the IPC wire |
| `trayd-app` (planned) | Use cases | The IPC protocol trayd, trayctl and tray-tui share: its messages and the socket client, so each stops carrying its own copy (each binary's `ipc/`) | drawing, argument parsing |
| `trayd-tui-ui` (planned) | Design system | The terminal's look: `tokens/` (the theme), `atoms/`, `molecules/`, from plain values | domain types; it never depends on a workspace crate |
| `trayd` | Frontend | The tray daemon and its CLI: cli, config, logger, the daemon | the wire format's code |
| `trayctl` | Frontend | The one-shot menu orchestrator: cli, logger, the dmenu bridge | the wire format's code |
| `tray-tui` | Frontend | The terminal UI: config, logger, screens (state, view model, view) and widgets | the wire format's code |

**Headless first**: everything trayd does runs without a UI, so every frontend and the
tests share it and behave the same; a frontend only reads input and draws.

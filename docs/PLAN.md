# Plan: trayd

## Goal

Bring trayd onto the layered architecture of [ARCHITECTURE.md](ARCHITECTURE.md) (§0,
"Migration pending") without changing anything a user sees: the same daemon, the same
wire protocol byte for byte, the same trayctl and tray-tui behavior, screens cell for cell
and style for style, the same config, flags and exit codes. Done when §0 lists no pending
item and `scripts/gates.sh`, with the `crates` gate, passes.

## Decisions

Asked (the user, 2026-12-05, QA selector): the full migration, not boundaries only;
dependencies to their latest versions, majors included; dependabot groups all updates
into one pull request.

Chosen (details in [DECISIONS.md](DECISIONS.md)):

- `trayd-app` holds the IPC protocol (messages, the line codec) and the socket client;
  the daemon's server stays in `trayd`. trayctl and tray-tui drop their own copies of the
  wire types, and no binary depends on `serde_json` any more.
- The clients decode the daemon's error code as the protocol's `ErrorCode`, not a string:
  the daemon and its clients ship together.
- tray-tui's loop takes its ports: an inbox of events (keys, the daemon's updates), the
  terminal, and a `Tray` port for the requests (items, a menu, activate), which the
  socket client implements and the tests fake.
- One screen, the tray, in two views (the items, a menu with its submenus), as it is
  today.

## Interface

Unchanged: [README.md](../README.md), [docs/IPC.md](IPC.md).

## Architecture

| Crate | Module | Responsibility |
| ----- | ------ | -------------- |
| libtrayd | as today | The StatusNotifier host over D-Bus |
| trayd-app | `protocol/` | The messages (from `trayd/src/ipc/protocol.rs`) |
| trayd-app | `codec/` | One JSON line per message, the request size limit |
| trayd-app | `client/` | The socket client: ping, items, a menu, activate, the other SNI calls, subscribe |
| trayd-tui-ui | `tokens/` | The styles by role (dim, error, warning, highlight, selected) |
| trayd-tui-ui | `atoms/` | A status line, a check mark, a shortcut, an aside, a separator |
| trayd-tui-ui | `molecules/` | A titled list with a highlighted row |
| trayd | `ipc/server/`, `daemon/`, `cli/`, `config/`, `logger/` | As today, on `trayd-app`'s protocol |
| trayctl | `cli/`, `dmenu/`, `logger/` | As today, on `trayd-app`'s client |
| tray-tui | `ui/` | The loop over its ports; `input/`: the terminal's keys |
| tray-tui | `screens/tray/` | State (items, cursor, the menu stack, status); `view_model/`; `view/` |
| tray-tui | `widgets/` | The item list, the menu, the status bar |
| tray-tui | `app/` | Terminal setup and restore, the subscription task, the client as the `Tray` port |

**Crate rules**: [CRATES.md](../crates/README.md) as agreed; no change.

**Screens**: one, the tray: the items, or a menu (`Esc` back up the submenus).

## Risks and unknowns

| Risk | Check | Decides |
| ---- | ----- | ------- |
| The shared protocol changes the wire | Every request trayctl and tray-tui send and every response the daemon sends, as JSON lines, before and after | Nothing ships until they're identical |
| The split changes what tray-tui draws or asks | Scripted tray-tui sessions (keys, the daemon's updates, a fake daemon's menus; 3 terminal sizes): every frame's cells and styles and every request, before and after | Same |

## Milestones and steps

### 1. The layered architecture

- [x] 1.1 Dependencies updated, dependabot grouped (8d57f1a).
- [x] 1.2 Workspace lints; public items documented; module folders (`error/`).
- [x] 1.3 `trayd-app`: protocol, codec, client; the binaries use it. Done when the wire
      golden is identical.
- [x] 1.4 `trayd-tui-ui`: tokens, atoms, molecules; tray-tui draws with them.
- [x] 1.5 tray-tui: the loop with its ports, `screens/tray` as state + view model + view,
      `widgets/`. Done when the tray-tui sessions are identical.
- [x] 1.6 The template's scripts and the `crates` gate in CI; AGENTS.md's commands; §0's
      Migration pending emptied.

## Progress

- 1.1 8d57f1a.
- 1.2: the lints moved from each crate's attribute to the workspace; `error.rs` and
  libtrayd's `dbus/` files became module folders; each crate has a README.
- 1.3: the wire golden (every request trayctl and tray-tui send, their results and errors,
  trayctl's printed JSON; every response the daemon writes and how it parses requests) is
  identical, except one error text: an invalid line from the daemon is reported as
  `untagged enum IpcResponse` (was `Response`), as `trayd ping` already did. The binaries'
  tests of their private wire copies went with the copies; trayd-app's client is tested
  against a fake daemon.
- 1.4: tray-tui's drawing uses the roles, atoms and the list; 33 scripted sessions (11
  scripts: navigation, activation, menus and submenus, disabled rows, errors, the
  daemon's updates and absence, an empty tray, quitting; 3 sizes) are identical, every
  frame and every request.
- 1.5: tray-tui's loop takes the terminal's input, the daemon's news, the terminal and a
  `Tray` port (the socket client in the binary, a scripted fake in the tests); keys come
  as tray-tui's own `Key`; the screen returns what to ask the daemon and takes the answer.
  The 33 sessions of 1.4, now through the screen, the real socket `Tray` and the view, are
  identical to the ones before 1.4. Tests: 51, each layer on its own; 40 runs and 20 in
  parallel without a failure.
- 1.6: the template's scripts; CI's `crates` job; release builds stripped. `stress.sh 20`
  first hung: two libtrayd live tests lost the first change after registration under
  load, a bug older than this plan (fixed in 111afa2, with a regression test); then 20
  runs of 7 binaries, 0 failures. The release tray-tui in a pseudo-terminal against a
  real trayd on a private bus (an empty tray, the keys, quitting) draws what the binary
  from before 1.4 draws, and exits 0.

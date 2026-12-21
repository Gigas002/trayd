# trayd-tui-ui

tray-tui's look, from plain values: the styles by role, a few atoms and a titled list. It
knows nothing of the tray.

May depend on: no workspace crate; restricted libraries: `ratatui`
([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `tokens` | `Role` (dim, error, warning, highlight, selected) and its `style` |
| `atoms` | A status line, a check mark, a shortcut, an aside, a separator |
| `molecules::list` | A bordered, titled list with its selected row marked |

# vinoPilot TUI

Terminal UI for [vinoPilot](https://github.com/karanshukla/vinopilot), built over `vinopilot --json`. If `vinopilot` is not installed yet, the startup screen offers to install it from the latest release.

## Install

```sh
uv tool install vinopilot
vinopilot-tui
```

`pipx install vinopilot` also works. The binary is named `vinopilot-tui` to avoid colliding with the Rust `vinopilot` binary in `~/.local/bin`.

## Keybindings

| Key | Action |
|---|---|
| `c` | Check for updates (online) |
| `i` | Install selected app |
| `u` | Update selected app |
| `a` | Update all apps with available updates, including `vinoPilot` |
| `p` | Check for, update, or restart into a new `vinoPilot` release |
| `x` | Uninstall selected app (prompts for confirmation) |
| `d` | Delete the models and cache that the selected app's uninstalled Flatpak left (prompts for confirmation) |
| `s` | Preview action shell script without running it |
| `r` | Change source checkout directory |
| `Esc` | Stop running action |
| `q` | Quit |

The table refreshes automatically after each action.

## Notes

- `vinoAuthFace` runs via `pkexec` and needs a desktop polkit agent (fails over plain SSH).
- Pressing `Esc` stops `vinopilot`, though an already-running `pkexec` child continues until it finishes.
- Set `VINOPILOT_BIN=/path/to/vinopilot` to use a specific CLI binary.

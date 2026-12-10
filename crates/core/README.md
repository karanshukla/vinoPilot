# vinopilot-core

Non-UI core library for [vinoPilot](https://github.com/karanshukla/vinopilot):

- `catalog`: install, update, and uninstall steps per channel
- `detect`: local installation detection
- `remote`: version checks from GitHub releases, PyPI, crates.io, and git
- `job`: background step runner with streaming output

Used by `vinopilot` and `vinopilot-gui`. External frontends should invoke `vinopilot --json` instead; see [docs/json-api.md](https://github.com/karanshukla/vinopilot/blob/main/docs/json-api.md).

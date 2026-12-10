# vinoPilot

Install, update, and uninstall the [vinoPilot](https://vinopilot.ca/) apps from one place. It detects existing installs on disk, checks the matching source for updates, and runs each app's installer. It stays offline until you run **Check for updates** or `vinopilot check`.

![vinoPilot window in dark theme](docs/images/window-dark.png)

## Managed components

| Component | Release | Source | Package |
|---|---|---|---|
| [vinoWhisper](https://github.com/karanshukla/vinoWhisper) | Yes, or Flatpak | Yes | [PyPI](https://pypi.org/project/vinowhisper/) |
| [vinoAuthFace](https://github.com/karanshukla/vinoAuthFace) | Yes (`pkexec`) | Yes | |
| [vinoOpenEffects](https://github.com/karanshukla/vinoOpenEffects) | Yes | Yes | |
| [vinoPop](https://github.com/karanshukla/vinoPop) | Yes | Yes | |
| [vinoSpeak](https://github.com/karanshukla/vinoSpeak) | Yes | Yes | [PyPI](https://pypi.org/project/vinospeak/) |
| [vinoSearch](https://github.com/karanshukla/vinoSearch) | Yes, or Flatpak | Yes | |
| [vinoWatch](https://github.com/karanshukla/vinoWatch) | Yes | Yes | |
| [ovfetch](https://github.com/karanshukla/ovfetch) | Yes | Yes | [crates.io](https://crates.io/crates/ovfetch) |
| [vinoUserInterface](https://github.com/karanshukla/vinoUserInterface) | | Checkout | Library |
| vinoPilot itself | Yes | Yes | [crates.io](https://crates.io/crates/vinopilot) |

Release runs each app's `SHA256SUMS`-verified installer. Source clones into your source directory and builds locally. Package uses `uv tool` (PyPI) or `cargo install` (crates.io). See [docs/how-it-works.md](docs/how-it-works.md).

## Install

Download the Flatpak, `.deb`, or `.rpm` from the [latest release](https://github.com/karanshukla/vinopilot/releases/latest) (Linux `x86_64` only). Each package includes `vinopilot`, `vinopilot-gui`, and an app menu entry.

```sh
# Flatpak (any distro, including rpm-ostree)
curl -fsSLO https://github.com/karanshukla/vinopilot/releases/latest/download/vinopilot-x86_64.flatpak
flatpak install --user ./vinopilot-x86_64.flatpak

# Debian, Ubuntu, Mint
curl -fsSLO https://github.com/karanshukla/vinopilot/releases/latest/download/vinopilot-x86_64.deb
sudo apt install ./vinopilot-x86_64.deb

# Fedora
sudo dnf install https://github.com/karanshukla/vinopilot/releases/latest/download/vinopilot-x86_64.rpm
```

See [docs/install.md](docs/install.md) for the non-root installer, crates.io, building from source, Flatpak permissions, updating, and uninstalling.

## Desktop window

`vinopilot-gui` shows a grid of cards with **All**, **Installed**, and **Updates** filters, a **Developer & runtime** section for `ovfetch` and `vinoUserInterface`, and an installer log panel at the bottom. Update `vinoPilot` from its own card, then click **Restart to use …**. `vinoAuthFace` runs via `pkexec` (or `--via deb` / `--via rpm`).

<p align="center">
  <img src="docs/images/window-light.png" width="64%" alt="vinoPilot window in light theme">
  <img src="docs/images/narrow-dark.png" width="27%" alt="vinoPilot window at narrow width">
</p>

## Command line

```sh
vinopilot list                    # installed apps and install methods (offline)
vinopilot check                   # also check for updates (online)
vinopilot install whisper --via pypi
vinopilot update --all
vinopilot uninstall pop
vinopilot steps search install    # print the shell script without running it
```

App names work with or without the `vino` prefix. `--via` accepts `release` (default), `source`, `pypi`, `crates`, `flatpak` (`vinoWhisper`, `vinoSearch`), and `deb` or `rpm` (`vinoAuthFace`). Exit codes: `0` ok, `1` failed, `2` usage error.

Pass `--json` for machine-readable output (`list` and `check` print one JSON object; actions stream JSON lines). See [docs/json-api.md](docs/json-api.md).

For a terminal UI over `vinopilot --json`, install with `uv tool install vinopilot` and run `vinopilot-tui`. See [tui/README.md](tui/README.md).

## Limitations

Uninstalling an app deletes its downloaded models while keeping user data and settings, and moves clean source checkouts to the trash. Manual install detection is best-effort, and installers run non-interactively. See [docs/how-it-works.md](docs/how-it-works.md#limits).

## Repository layout

- `crates/core`: catalog, local detection, remote checks, and job runner
- `crates/cli`: `vinopilot` CLI and `--json` API
- `crates/gui`: `vinopilot-gui` desktop window
- `tui/`: `vinopilot-tui` Python Textual frontend
- `install.sh` & `packaging/`: release/source installer and `.deb`/`.rpm`/Flatpak builds

See [CONTRIBUTING.md](CONTRIBUTING.md) to contribute, or [vinopilot.ca](https://vinopilot.ca/) for the app suite.

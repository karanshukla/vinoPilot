<p align="center"><img src="crates/gui/data/io.github.karanshukla.vinopilot.svg" width="96" height="96" alt="vinoPilot logo"></p>

<h1 align="center">vinoPilot</h1>

<p align="center">Install, update and remove the vino apps from one window.</p>

<p align="center"><img src="docs/images/window-dark.png" width="800" alt="The vinoPilot window: a card for each vino app with its version and Update and Uninstall buttons"></p>

[The vino apps](https://vinopilot.ca/) bring Copilot+ PC features to Linux, running locally on an Intel NPU. vinoPilot finds the ones you have, checks for updates when you ask, and runs each app's own installer. It stays offline until you click **Check for updates**.

## What it manages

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

**Release** runs the app's own installer, checked against its `SHA256SUMS`. **Source** clones the repo and builds it. **Package** uses `uv tool` or `cargo install`. [How it works](docs/how-it-works.md) has the details.

## Install

Pick one. Each has the window and the `vinopilot` command.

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

[Installing](docs/install.md) covers the installer that needs no root, crates.io, building from source, and uninstalling.

## Requirements

- Linux on `x86_64`.

## Usage

Open **vinoPilot** from your app menu, or use the terminal:

```sh
vinopilot list                    # what's installed (offline)
vinopilot check                   # look for updates (online)
vinopilot install whisper --via pypi
vinopilot install search --no-gui # only the terminal commands
vinopilot update --all
vinopilot uninstall pop
vinopilot clean                   # delete models an uninstalled Flatpak left
vinopilot steps search install    # print the script without running it
```

You can leave the `vino` off app names. `--via` takes `release` (the default), `source`, `pypi`, `crates`, `flatpak` (vinoWhisper and vinoSearch), and `deb` or `rpm` (vinoAuthFace). Add `--no-gui` to an install for the terminal commands alone, with no window or tray (not for vinoPop, which is its window). Add `--json` for scripts ([format](docs/json-api.md)). It exits `0` when it worked, `1` when it failed and `2` when the command was wrong.

Prefer a terminal UI? `uv tool install vinopilot`, then run [`vinopilot-tui`](tui/README.md).

## Limits

- **Uninstalling deletes the app's downloaded models.** Your data and settings stay, and a clean source checkout goes to the trash.
- **Apps you installed by hand may not be detected.**
- **Installers run without asking questions.** Read what they do first with `vinopilot steps`.

[More on the limits](docs/how-it-works.md#limits).

## Docs

[Installing](docs/install.md) · [How it works](docs/how-it-works.md) · [JSON output](docs/json-api.md) · [Terminal UI](tui/README.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [Changelog](CHANGELOG.md)

## License

[MIT](LICENSE).

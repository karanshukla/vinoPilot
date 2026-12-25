# Installing, updating, and uninstalling vinoPilot

See [README.md](../README.md#install) for the Flatpak, `.deb`, and `.rpm` packages (Linux `x86_64` only). Each includes `vinopilot`, `vinopilot-gui`, and an app menu entry. You can also open a `.flatpak` bundle in Discover or GNOME Software.

## Flatpak host permissions

Because `vinoPilot` invokes host tools (`bash`, `git`, `uv`, `cargo`, `flatpak`, `pkexec`), the Flatpak is not sandboxed. Its permission is host execution (`org.freedesktop.Flatpak`), so both the GUI and `flatpak run --command=vinopilot io.github.karanshukla.vinopilot` run on the host and install apps into your home directory or as user Flatpaks.

## Other install methods

### One-line installer (no sudo)

Installs `vinopilot` and `vinopilot-gui` into `~/.local/bin`:

```sh
curl -fsSL https://github.com/karanshukla/vinopilot/releases/latest/download/install.sh | bash
```

- `| bash -s -- --no-gui` — install the CLI only. Upgrades keep it that way; `vinopilot-upgrade --gui` adds the window
- `| bash -s -- --uninstall` — uninstall `vinoPilot`

### crates.io or source checkout

```sh
cargo install --locked vinopilot vinopilot-gui && vinopilot-gui --install-desktop
./install.sh                     # inside a Git checkout
```

`--install-desktop` adds the app menu entry and icon (`install.sh` runs this automatically); `--uninstall-desktop` removes them.

### Terminal UI (PyPI)

Install `vinopilot-tui` with `uv tool install vinopilot`. If the `vinopilot` CLI is missing, `vinopilot-tui` offers to install it, and updating or uninstalling `vinoPilot` keeps `vinopilot-tui` in sync. See [tui/README.md](../tui/README.md).

## Updating

`vinoPilot` updates itself using whichever method installed it. Update from its card in the GUI (then click **Restart to use …**) or run `vinopilot update vinopilot`. `.deb` and `.rpm` updates prompt for your password.

`vinoAuthFace` can also be installed and updated via `--via deb` or `--via rpm`; its release provides `vinoauthface`, `vinoauthface-tray`, and optional `vinoauthface-settings` packages.

Because these packages have no hosted APT, DNF, or Flatpak repository, your system updater will not notify you of new releases automatically.

## Uninstalling

The GUI does not offer an Uninstall button for `vinoPilot` itself. Remove it with the command matching how you installed it, or from your software center:

```sh
flatpak uninstall --user io.github.karanshukla.vinopilot                       # Flatpak
sudo apt remove vinopilot                                                      # .deb
sudo dnf remove vinopilot                                                      # .rpm
vinopilot-gui --uninstall-desktop && cargo uninstall vinopilot vinopilot-gui   # crates.io
./install.sh --uninstall                                                       # Git checkout
```

`vinopilot uninstall vinopilot` also works for any install method (or `flatpak run --command=vinopilot io.github.karanshukla.vinopilot uninstall vinopilot` for the Flatpak). Apps installed by `vinoPilot` stay installed unless you uninstall them first.

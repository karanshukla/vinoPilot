# How vinoPilot works

`vinoPilot` detects how each app is installed, checks the matching source for updates, and runs that app's installer.

## Installation methods

| Method | Install | Update | `--via` |
|---|---|---|---|
| Release | Runs the app's release installer (`SHA256SUMS` verified) | Runs the local `<app>-upgrade` script | `release` |
| Source | Clones into your source folder and runs the checkout's install script | Runs `git pull --ff-only`, then the install script | `source` |
| Package | Installs with `uv tool` (PyPI) or `cargo install` (crates.io) | Upgrades with the same tool | `pypi`, `crates` |
| Flatpak (`vinoWhisper`, `vinoSearch`) | Verifies checksum and runs `flatpak install --user` | Installs the newer bundle over it | `flatpak` |

The default source folder is `~/Development` if it exists, otherwise `~/src`. Change it in GUI settings or with `vinopilot config source_root DIR`. A checkout there is found whatever the case of its folder name, so `vinoPilot` and `vinopilot` are the same one.

Uninstalling a Flatpak deletes its downloaded models and cache while keeping user data and settings in `~/.var/app`.

### Build settings

Source installs of `ovfetch`, `vinoPilot`, `vinoWatch` and `vinoWhisper` are built without full LTO, through `CARGO_PROFILE_RELEASE_*`. Rebuilds are much quicker and the programs a little bigger. Releases and crates.io installs use each app's own settings.

### Checkouts on another branch

`vinoPilot` never pulls a checkout that is not on its default branch:

- Most apps check out the default branch into a temporary worktree at `~/.local/share/vinopilot/worktrees/<repo>`, install from it, and remove it afterward, keeping its cargo build cache beside it as `<repo>.target` so the next update only compiles what changed (uninstalling the source install deletes it), recording the installed commit in `refs/vinopilot/installed` so `check` counts commits behind from there. With no recorded commit, it counts from the checkout's current commit. Either way it counts to the default branch on origin.
- `vinoWhisper`, `vinoPop`, and `vinoUserInterface` execute directly from their checkout, so `vinoPilot` stashes uncommitted changes, switches the checkout to its default branch, and logs how to switch back.

## Detection

`vinoPilot` inspects the system directly instead of maintaining a private database, so manual installs are recognized:

- `<app>-upgrade` scripts in `~/.local/bin`
- `uv` tool receipts
- `~/.cargo/.crates.toml` (`[v1]` table keys; unparseable files are treated as empty)
- Binary `--version` output

Home installs (and `/usr/local` for `vinoAuthFace`) take precedence over `.deb`/`.rpm` packages and Flatpaks. Flatpak versions are read from AppStream metainfo.

## Network access

The window checks for updates when it opens and when you click **Check for updates**. With **Remind me about updates** on, it also checks once a day while it stays open. The `vinopilot` command and the terminal UI check only when you ask (`vinopilot check`, or `c`). A check queries GitHub, PyPI, and crates.io and runs `git fetch` in local checkouts.

## Limits

- Uninstalling an app deletes its downloaded models while keeping user data and settings (such as transcripts, search indexes, and face templates). Shared directories like `~/.cache/huggingface` and `ovfetch` runtimes stay in place.
- For older `vinoWhisper` releases without `vinowhisper-upgrade --uninstall`, `vinoPilot` removes the `uv` tool, systemd units, desktop files, and models under `~/.local/share/vinowhisper/models` and `~/.cache/vinowhisper`, keeping transcripts, sessions, and settings.
- `vinoSpeak` installed from PyPI keeps its models in `~/.cache/vinospeak` on uninstall.
- Uninstalling a source install moves its checkout to the trash (`gio`, `kioclient`, or `trash-put`), unless it has uncommitted changes, unpushed commits, or stashed work. Stale binaries in `~/.cargo/bin` are also removed.
- Detection for manually installed apps is best-effort: a binary in `~/.local/bin` with no `-upgrade` script, `uv` receipt, or Cargo record is reported as a source install.
- A binary reporting version `dev` is always treated as a source build regardless of adjacent markers and is not offered release updates. `cargo install vinopilot` from crates.io counts as a release.
- Installers run without a terminal using non-interactive defaults (`vinoWhisper` and `vinoSpeak` run with `--gui`).
- `vinopilot install APP --no-gui` passes `--no-gui` to the app's installer, which then installs its commands alone. Updates keep whatever is installed, and `<app>-upgrade --gui` adds the rest to a release install. Distro packages, Flatpaks and vinoPop have no such install, so it is refused there (pinned by `catalog::tests::an_install_without_the_gui_says_so_to_every_installer`).

## The steps

Every action is a sequence of shell scripts run via `bash -c`, either as the user or as root via `pkexec`. Inspect any action with `vinopilot steps APP ACTION`.

| File | Contents |
|---|---|
| `crates/core/src/catalog.rs` | Component definitions, channels, and uninstall notes |
| `crates/core/src/catalog/scripts.rs` | Shared shell prelude and reusable scripts |
| `crates/core/src/catalog/steps.rs` | Per-`(component, channel, action)` scripts |
| `crates/core/src/catalog/steps.snapshot` | Snapshot pinning generated script text |

`every_script_matches_the_snapshot` fails on script changes. Update intentional changes with `VINOPILOT_BLESS_STEPS=1 cargo test -p vinopilot-core` and test real install/update/uninstall runs too.

Paths and settings pass into scripts via environment variables (`$CHECKOUT`, `$WORKTREE`, `$OFF_BRANCH`, `$REPO_URL`, `$RELEASE`). Because `pkexec` clears the environment, root steps pass them through `pkexec env NAME=value ...` along with `SUDO_USER`.

### What each app's installer expects

- `vinoWhisper`: `install.sh` runs `vinowhisper-setup` on first install.
- `vinoPop`: `get.sh` unpacks the release archive and runs its `install.sh`.
- `vinoSearch`: passes `--uninstall` to the release's `scripts/install.sh`.
- `vinoWatch`: `vinowatch-upgrade` is a copy of `install.sh` (POSIX `sh`).
- `vinoOpenEffects`: uses `vinoopeneffects-upgrade --uninstall` when present, else `scripts/uninstall.sh` from the local checkout or a shallow clone.
- `vinoAuthFace`: runs as root via `pkexec`; source updates pull as the user first, then run `deploy.sh` as root. On `apt-get`, `dnf`, `zypper`, or `rpm` (excluding rpm-ostree), `--via deb` / `--via rpm` installs `vinoauthface` and `vinoauthface-tray` together (with `/etc/vinoauthface-auto-setup` for post-install setup), updates `vinoauthface-settings` if installed, and keeps face templates and `/etc/face-auth.toml` on uninstall.
- `ovfetch`: release and crates.io installs remove the other's copy so they do not shadow each other.
- `vinoPilot`: `install.sh` builds from source inside a checkout. Its `.deb`, `.rpm`, and Flatpak packages are detected for updates and uninstalls only.
- `vinoUserInterface`: a Rust library; "installed" means a local Git checkout.

### Packages and Flatpaks

Package and Flatpak steps use three shell helpers:

- `fetch ASSET`: downloads the asset and verifies it against `SHA256SUMS`, falling back to `ASSET.sha256` if `SHA256SUMS` omits the asset or is absent. Checksum mismatches always fail.
- `as_root`: wraps only the system package command in `pkexec` (except `vinoAuthFace`, where the whole step runs as root).
- `scoped_flatpak`: targets `--user` or `--system` matching the existing install; fresh installs use `--user` so no password is needed.

System-wide Flatpaks use `as_root` (`pkexec`) because GUI actions run under systemd's user manager where Flatpak's polkit prompt cannot find a password agent.

Reinstalling the same Flatpak commit returns an error even with `--reinstall`, which `vinoPilot` reports as already up to date. If the app is open, Flatpak swaps the deployment once it closes.

Uninstalling a Flatpak through `vinoPilot` also removes `~/.var/app/<app id>/data/<app>/models` and `~/.var/app/<app id>/cache`, keeping user data and settings. Removing via Discover, GNOME Software, or `flatpak uninstall` leaves models unless `--delete-data` is used.

`vinoPilot` finds those leftovers while the Flatpak isn't installed, and offers to delete them: **Delete leftover models…** on the app's card, `d` in the terminal UI, or `vinopilot clean [APP]`. The confirmation lists the two folders and their sizes. Your data and settings stay, and nothing is deleted if `flatpak info` still finds the app.

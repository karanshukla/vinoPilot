# CLAUDE.md

Guidance for Claude Code when working in this repository.

## What this is

vinoPilot: installs, updates and uninstalls the vinoPilot apps (vinoWhisper, vinoAuthFace, vinoOpenEffects, vinoPop, vinoSpeak, vinoSearch, vinoWatch), ovfetch, the vinoUserInterface library and itself, from their releases, a source checkout, PyPI or crates.io. User docs are the README and the pages it links in `docs/` (`install.md`, `how-it-works.md`, `json-api.md`); don't duplicate them here.

## Layout

A cargo workspace plus a Python package beside it. Keep repo-level tooling language-neutral.

- `crates/core` (`vinopilot-core`): no UI, no egui.
  - `catalog.rs`: the components and their ways in. `catalog/steps.rs`: per (component, channel, action), the shell steps, one table per component. `catalog/scripts.rs`: the shell. Each step is a script run with `bash -c` (or `pkexec env ... bash -c` when `root`), with a shared prelude (`release_run`, `checkout`, `need_*`). Paths and settings reach scripts as `$CHECKOUT`, `$WORKTREE`, `$OFF_BRANCH`, `$REPO_URL`, `$RELEASE` env vars, never formatted in. `catalog/steps.snapshot` pins every script; bless a deliberate change with `VINOPILOT_BLESS_STEPS=1 cargo test -p vinopilot-core` and read the diff.
  - `detect.rs`: how each is installed, by looking: `<app>-upgrade` markers in `~/.local/bin`, uv receipts, `~/.cargo/.crates.toml`, `--version` (2 s timeout).
  - `remote.rs`: GitHub latest release, PyPI, crates.io, `git fetch` + behind count. The only module that goes online.
  - `status.rs`: installed + latest into "update available", and the `--json` component shape.
  - `job.rs`: runs steps in a background thread, streams lines through a `Notify` callback.
  - `lib.rs` `command()`: every child process goes through it, for the `PATH` fix-up (`~/.local/bin`, `~/.cargo/bin`).
- `crates/cli` (`vinopilot`): args through `lexopt`, `--json` is the API (docs/json-api.md, each rule cited to its test in tests/cli.rs).
- `tui/` (`vinopilot` on PyPI, command `vinopilot-tui`): Textual. `cli.py` is the only thing that runs the command (`--json`, docs/json-api.md); `app.py` is the table, the log and the modal screens. It knows no catalog: names, channels, registries and update states all come from the JSON. Tests run against `tests/fake_vinopilot.py`, never cargo; `VINOPILOT_BIN=target/debug/vinopilot` tries it on the real thing.
- `crates/gui` (`vinopilot-gui`): lib (`Pilot`) + thin main. `lib.rs` is the state, the background polling and `Pilot::ui`; `header.rs` (title, filters, Check/Update all), `cards.rs` (the grid and a card), `settings.rs` and `log.rs` each add an `impl Pilot` with their part of the window. Up to four columns of `CARDS` in two groups (`APPS`, `TOOLS`), log panel at the bottom. vinoPilot has the first card, and Update all includes it. A new component goes in `CARDS` and in one of the two groups.
- `packaging/`: the .deb's `control`, the .rpm's spec, the Flatpak's manifest and its `host-run.sh`, and the metainfo all three share. `.github/package-distro.sh` and `package-flatpak.sh` wrap the tarball's two binaries with them; nothing is rebuilt. The menu entry and icon come from `vinopilot-gui --install-desktop` into the staging tree, not from a second copy here.
- Tests: `crates/core/src/test_support.rs` (`Scratch`, a temp dir removed on drop; `put_command`) for core's unit tests; `crates/gui/tests/support` (`window`, `installed`) for the window's.

Comments follow [docs/comment-style.md](docs/comment-style.md): a rule gets a named test pair, cited from the code as ``(pinned by `tests::name`)``; integration tests as `` `crates/cli/tests/cli.rs::name` ``, also from docs/json-api.md; the TUI's as `` `test_cli.py::test_name` ``. `crates/cli/tests/doc_links.rs` and `tui/tests/test_doc_links.py` (CI job Doc Links) fail on a citation with no such test.

## Commands

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
cargo deny check
cargo build -p vinopilot -p vinopilot-gui && tests/install-e2e.sh target/debug
VINOPILOT_VERSION=X.Y.Z .github/package-release.sh && tests/release-smoke.sh dist X.Y.Z   # needs the musl target, dpkg-deb, rpmbuild
cargo test -p vinopilot-gui --test screenshots -- --ignored   # regenerates docs/images
cd tui && uv run --frozen pytest -q && uv run --frozen ruff check . && uv run --frozen ruff format --check .
```

## Gotchas

- **Each app's installer is the source of truth.** Read the app's `install.sh` (and `scripts/install.sh`, `uninstall.sh`) before changing its steps; flags differ per app (vinoWatch's is POSIX `sh`, vinoAuthFace's needs root, vinoOpenEffects' uninstaller shipped only in the repo before `vinoopeneffects-upgrade --uninstall`, vinoWhisper's is `vinowhisper-upgrade --uninstall` in newer releases and the catalog's own `WHISPER_UNINSTALL` otherwise). Uninstall removes an app's models and keeps the user's data; that's each app's uninstaller's call, so don't add per-app purges here (vinoWhisper's fallback is the exception). `every_script_parses` only checks syntax, and the snapshot only that the bytes didn't move.
- **pkexec clears the environment.** Root steps get their vars through `pkexec env`, plus `SUDO_USER` so vinoAuthFace's `deploy.sh` builds and finds the desktop user as itself. A pkexec child is root's: `Job::stop` can't kill it.
- **`core` forbids unsafe**, so no `env::set_var`; that's why `command()` sets `PATH` per child.
- **The release CLI is static musl, the window is glibc.** eframe dlopens libEGL/wayland/X11, which static musl can't. The window is built on ubuntu-22.04 for an old glibc floor.
- **vinoPilot is `Id::App(App::Pilot)`** (vino-ui's `App` has listed it since 0.4.0), and it updates itself through the catalog's steps like any other component, not vino-ui's `Updater`, so it covers every channel. `repo()` keeps it lowercase (`karanshukla/vinopilot`) to match the release URLs and the checkout folder.
- **`Pilot::ui` doesn't call `theme::follow_desktop`**; the eframe `App` impl does. Otherwise the screenshot test's light render comes out dark.
- **The TUI's command can't be `vinopilot`.** `uv tool install` writes scripts to `~/.local/bin`, where the release installer puts the Rust command; a same-named script would replace it.
- **The Flatpak runs on the host.** `host-run.sh` is `/app/bin/vinopilot{,-gui}` and `flatpak-spawn --host`s the real binary from the app's files (`app-path` in `/.flatpak-info`), because every step needs the host's home, tools and pkexec. So core has no Flatpak mode, and `org.freedesktop.Flatpak` is the bundle's one permission (tests/flatpak-smoke.sh fails on a second).
- **App Flatpaks are `Id::flatpak`** (vinoWhisper, vinoSearch): `<slug>-x86_64.flatpak` in the app's release, app id `io.github.karanshukla.vinowhisper` and `dev.vinosearch.VinoSearch`, offered last in `channels()`. Installed `--user` unless it's already system-wide; found by its files only when there's no install in the home, with the version from its metainfo (the binary only runs in its sandbox). `fetch` checks against `SHA256SUMS`, or `<asset>.sha256` when that has no line for it (vinoWhisper's is written before its bundle is built) or isn't there (vinoSearch's). Uninstall deletes the models and cache in `~/.var/app/<id>` and keeps the rest; `leftovers.rs` finds the same two folders after an uninstall elsewhere, and `Action::Clean` deletes them.
- **`Channel::Deb` and `Rpm` are vinoPilot's alone, and so is its own `Flatpak`**, found by `detect::packaged` (the package owning `/usr/bin/vinopilot`, else the Flatpak's files) only when there's no copy in the home, and in no `channels()`. Their steps `fetch` the release's file, check it against `SHA256SUMS`, and call the package manager; they aren't `root` steps: only that one command goes through `as_root` (pkexec, or nothing when already root, which is how tests/package-install.sh runs them). No repository is behind the packages. `VINOPILOT_RELEASE_BASE` moves vinoPilot's release for the tests, as in install.sh.
- **Release asset names are unversioned** (`vinopilot-x86_64.deb`), so `releases/latest/download/<name>` keeps working. A new asset goes in `SHA256SUMS`, `attest`'s subjects and `publish`'s list.
- **A checkout off its default branch is never pulled.** `checkout` is one base path (clone, or `git pull --ff-only` on the default branch); off it, `Id::off_branch()` picks the path, reaching the prelude as `$OFF_BRANCH`. `OffBranch::Worktree` builds origin's default branch in `$WORKTREE` (`Paths::worktree`) and points `CHECKOUT` there for the rest of that step; a separate root step finds it with `source_dir`. `checkout_done` records the commit as `refs/vinopilot/installed` (what `remote::behind` counts from) and removes the worktree, except its `target/`, which `drop_worktree` moves to `$WORKTREE.target` and the next `checkout_worktree` moves back. Not the checkout's own `target/`: cargo can take one tree's build of the app for the other's. `OffBranch::Switch` is for vinoWhisper, vinoPop and vinoUserInterface, which run from the folder they were installed from: it stashes, switches the checkout itself to the default branch, and stays there (a kept worktree would be a second venv the app quietly runs from). The worktree can't live inside the checkout: cargo and uv would find the checkout's workspace above it.
- **Only a check goes online.** `list`, the TUI's startup and `detect` are local; `remote` is called by `check` / Check for updates, by the window when it opens (`Pilot::new`, never `Pilot::with`), and by the window's daily check once `update_reminders` is on (off by default).

## CI and repo rules

- Actions pinned to commit SHAs with a version comment; Dependabot with a 7-day cooldown, nothing auto-merges.
- Conventional commits; CHANGELOG.md from `git cliff`. A release tag needs a matching `## [x.y.z]` section, a `<release>` line at the top of `packaging/io.github.karanshukla.vinopilot.metainfo.xml`, and every crate at that version.
- **`vinopilot --version` is the release's number or `dev`.** `crates/core/build.rs` stamps it: `VINOPILOT_VERSION` (release.yml's build job, via package-release.sh; the Flatpak, .deb and .rpm repack those binaries, so they carry it) must equal the crate version, and with no variable a build with no `.git` above the crate (the crates.io tarball) is a release too. Anything else is `dev`. `vinopilot_core::VERSION` is the one constant; detect.rs reads a `dev` from any app as `Channel::Source`.
- Releases: build (no write token; tarball, .deb, .rpm), flatpak (the bundle, on ubuntu-24.04), attest, publish, then crates.io (core first) and PyPI (the TUI) by trusted publishing, in the `crates-io` and `pypi` environments; `crates-io` needs an approval.

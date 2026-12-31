# JSON API

`vinopilot --json` is the machine-readable interface used by frontends such as `tui/`. Breaking changes require a changelog entry and updates to `crates/cli/tests/cli.rs`, which pins each rule below.

## `list` and `check`

`vinopilot list --json` (offline) and `vinopilot check --json` (online) output a single JSON document where every component includes all fields (pinned by `crates/cli/tests/cli.rs::list_json_names_every_component`, `crates/cli/tests/cli.rs::every_component_has_every_field`):

```json
{
  "vinopilot": "0.1.0",
  "source_root": "/home/you/Development",
  "components": [
    {
      "id": "vinosearch",
      "name": "vinoSearch",
      "blurb": "Find files by what they're about",
      "repo": "karanshukla/vinoSearch",
      "channels": ["release", "source"],
      "registry": null,
      "needs_root": false,
      "installed": { "channel": "release", "version": "8.0.0" },
      "checkout": { "path": "/home/you/Development/vinoSearch", "describe": "v8-9-g1a2b3c4" },
      "system_package": null,
      "shadowed": [],
      "leftovers": [],
      "latest": {
        "release": { "value": "v8" },
        "package": null,
        "behind": { "value": 9 }
      },
      "update": { "state": "up_to_date" }
    }
  ]
}
```

| Field | Description |
|---|---|
| `vinopilot` | Release version, or `"dev"` for an unstamped local build (pinned by `crates/cli/tests/cli.rs::an_unstamped_build_reports_dev`, `crates/cli/tests/cli.rs::a_release_build_reports_its_version`). |
| `id` | CLI identifier (e.g., `vinowhisper`, `ovfetch`, `vinouserinterface`, `vinopilot`). |
| `channels` | Supported install methods, best first: `release`, `source`, `package`, `flatpak` (`vinowhisper`, `vinosearch`), and `deb` or `rpm` for `vinoauthface` matching this machine (pinned by `crates/cli/tests/cli.rs::channels_are_listed_best_first`). |
| `registry` | `"pypi"`, `"crates.io"`, or `null` (pinned by `crates/cli/tests/cli.rs::registry_names_where_a_package_is_published`). |
| `needs_root` | `true` if actions run through `pkexec`. |
| `installed` | `null`, or `{"channel": ..., "version": ...}`. `version` is `null` if unknown, or `"dev"` for a source build; `"dev"` always classifies as `source` and is not offered release updates (pinned by `crates/cli/tests/cli.rs::a_dev_binary_beside_a_release_marker_is_a_source_build_with_its_describe`). For `vinopilot`, `channel` can also be `deb`, `rpm`, or `flatpak`. Flatpak versions come from AppStream metainfo. |
| `checkout` | `null`, or the Git checkout under `source_root` with `git describe` output. |
| `system_package` | `null`, or `rpm`/`deb` packages owning binaries in `/usr/bin`, with a `remove` command. `vinoPilot` does not remove system packages automatically. |
| `shadowed` | Binaries in both `~/.local/bin` and `~/.cargo/bin`, showing `runs` (first on `PATH`) and `hidden` (pinned by `crates/cli/tests/cli.rs::a_command_in_both_bins_is_listed_as_shadowed`). |
| `leftovers` | What an uninstalled Flatpak of `vinowhisper` or `vinosearch` left in `~/.var/app`: `[{"path": "...", "bytes": 1200000000}]` for its models and its cache, or `[]`. `installed` can be set too, for a native install (pinned by `crates/cli/tests/cli.rs::leftovers_lists_what_an_uninstalled_flatpak_left_with_its_size`). |
| `latest` | Only in `check --json` (pinned by `crates/cli/tests/cli.rs::list_has_no_latest_because_it_stays_offline`). Each lookup is `null`, `{"value": ...}`, or `{"error": "..."}`. |
| `update` | `{"state": "available", "to": "..."}`, `{"state": "up_to_date"}`, or `{"state": "unknown", "reason": null \| "..."}`, compared against the installed channel. |

## `install`, `update`, `uninstall`, and `clean`

Action commands stream one JSON object per line:

```json
{"event":"line","text":"== Downloading the latest release from https://..."}
{"event":"line","text":"checksum verified"}
{"event":"done","app":"vinowatch","channel":"release","result":{"outcome":"done"}}
```

`result` is one of:

- `{"outcome": "done"}` (exit `0`)
- `{"outcome": "stopped"}` (exit `1`)
- `{"outcome": "failed", "reason": "the installer's ✗ line, or its last"}` (exit `1`)

Streaming events and exit codes are verified by integration tests (pinned by `crates/cli/tests/cli.rs::an_action_prints_line_events_then_one_done_event`, `crates/cli/tests/cli.rs::a_failed_action_gives_the_installers_cross_line_as_its_reason_and_exits_1`).

`clean [APP]` deletes the `leftovers` of one app or of all of them, with a `done` event for each app that had any (pinned by `crates/cli/tests/cli.rs::clean_deletes_the_leftovers_and_ends_with_a_done_event`). With nothing to delete it prints no events and exits `0` (pinned by `crates/cli/tests/cli.rs::clean_with_nothing_left_succeeds`).

Without a terminal, `clean` requires `--yes` too (pinned by `crates/cli/tests/cli.rs::clean_without_yes_or_a_terminal_deletes_nothing`). Without a terminal, `uninstall` requires `--yes` or exits with status `2` (pinned by `crates/cli/tests/cli.rs::uninstall_without_yes_or_a_terminal_is_a_usage_error`).

## Other commands

- `vinopilot steps APP ACTION [--via METHOD] [--no-gui]`: prints the shell script without running it (pinned by `crates/cli/tests/cli.rs::steps_prints_the_script_without_running_it`).
- `vinopilot config --json`: prints `{"source_root": "..."}`. `vinopilot config source_root DIR` updates `~/.config/vinopilot/config` (pinned by `crates/cli/tests/cli.rs::config_json_is_the_source_root_that_list_uses`).

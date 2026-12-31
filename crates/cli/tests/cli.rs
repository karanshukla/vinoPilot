//! The CLI's contract with scripts and other frontends (docs/json-api.md):
//! exit codes and the `--json` shape. Change these only on purpose, with a
//! changelog entry.

use std::fs;
use std::ops::Deref;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

/// A throwaway `$HOME`, removed on drop.
struct Home(PathBuf);

impl Home {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("vinopilot-cli-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Home(dir)
    }

    /// `vinopilot ARGS` with only this home and the system's `PATH`.
    fn run(&self, args: &[&str]) -> Output {
        self.run_with(args, &[])
    }

    fn run_with(&self, args: &[&str], env: &[(&str, &str)]) -> Output {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_vinopilot"));
        cmd.args(args)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", &self.0);
        for (key, value) in env {
            cmd.env(key, value);
        }
        cmd.output().unwrap()
    }

    /// An executable shell script at `relative`.
    fn script(&self, relative: &str, body: &str) -> PathBuf {
        let path = self.0.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, format!("#!/bin/sh\n{body}")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    /// `list --json`, which must succeed.
    fn list(&self) -> Value {
        let out = self.run(&["list", "--json"]);
        assert!(out.status.success(), "{}", stderr(&out));
        serde_json::from_slice(&out.stdout).unwrap()
    }

    /// `vinopilot install vinopilot --json` from a `file://` release whose
    /// `install.sh` is `body`. The events, and the exit code.
    fn install_from_release(&self, body: &str) -> (Vec<Value>, Option<i32>) {
        self.script("release/install.sh", body);
        let release = format!("file://{}", self.0.join("release").display());
        let out = self.run_with(
            &["install", "vinopilot", "--json"],
            &[("VINOPILOT_RELEASE_BASE", &release)],
        );
        let events = String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(|line| serde_json::from_str(line).unwrap_or_else(|e| panic!("{line}: {e}")))
            .collect();
        (events, out.status.code())
    }
}

impl Deref for Home {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn component<'a>(doc: &'a Value, id: &str) -> &'a Value {
    doc["components"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == id)
        .unwrap_or_else(|| panic!("no {id}"))
}

/// Found by where it lives, not in `$HOME`: vinoAuthFace's files, and a
/// system-wide Flatpak or distro package. The machine running the tests may
/// have these.
fn found_outside_any_home(c: &Value) -> bool {
    let channel = c["installed"]["channel"].as_str().unwrap_or("");
    c["id"] == "vinoauthface" || ["flatpak", "deb", "rpm"].contains(&channel)
}

#[test]
fn list_json_names_every_component() {
    let home = Home::new("list-ids");
    let doc = home.list();
    assert_eq!(doc["vinopilot"], vinopilot_core::VERSION);
    assert_eq!(doc["source_root"], home.join("src").to_str().unwrap());
    let ids: Vec<&str> = doc["components"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        ids,
        [
            "vinopilot",
            "vinowhisper",
            "vinoauthface",
            "vinoopeneffects",
            "vinopop",
            "vinospeak",
            "vinosearch",
            "vinowatch",
            "ovfetch",
            "vinouserinterface",
        ]
    );
}

#[test]
fn every_component_has_every_field() {
    let doc = Home::new("list-fields").list();
    for c in doc["components"].as_array().unwrap() {
        for key in [
            "name",
            "blurb",
            "repo",
            "channels",
            "registry",
            "needs_root",
            "installed",
            "checkout",
            "system_package",
            "shadowed",
            "leftovers",
            "update",
        ] {
            assert!(c.get(key).is_some(), "{} has no {key}", c["id"]);
        }
    }
}

#[test]
fn list_has_no_latest_because_it_stays_offline() {
    let doc = Home::new("list-offline").list();
    for c in doc["components"].as_array().unwrap() {
        assert!(c.get("latest").is_none(), "{}", c["id"]);
        assert_eq!(c["update"], json!({"state": "unknown", "reason": null}));
    }
}

#[test]
fn an_empty_home_has_nothing_installed_and_nothing_shadowed() {
    let doc = Home::new("list-empty").list();
    for c in doc["components"].as_array().unwrap() {
        if !found_outside_any_home(c) {
            assert!(
                c["installed"].is_null(),
                "{} found in an empty home",
                c["id"]
            );
        }
        assert_eq!(c["shadowed"], json!([]), "{}", c["id"]);
    }
}

#[test]
fn channels_are_listed_best_first() {
    let doc = Home::new("list-channels").list();
    assert_eq!(
        component(&doc, "vinowhisper")["channels"],
        json!(["release", "source", "package", "flatpak"])
    );
    assert_eq!(
        component(&doc, "vinosearch")["channels"],
        json!(["release", "source", "flatpak"])
    );
    assert_eq!(
        component(&doc, "vinouserinterface")["channels"],
        json!(["source"])
    );
}

#[test]
fn vinoauthface_lists_this_machines_package_format_after_release_and_source() {
    let doc = Home::new("list-authface-channels").list();
    let channels = component(&doc, "vinoauthface")["channels"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(channels[..2], [json!("release"), json!("source")]);
    assert!(
        channels[2..].is_empty()
            || channels[2..] == [json!("deb")]
            || channels[2..] == [json!("rpm")],
        "{channels:?}"
    );
}

#[test]
fn registry_names_where_a_package_is_published() {
    let doc = Home::new("list-registry").list();
    for (id, registry) in [
        ("vinowhisper", json!("pypi")),
        ("vinospeak", json!("pypi")),
        ("ovfetch", json!("crates.io")),
        ("vinopilot", json!("crates.io")),
        ("vinouserinterface", json!("crates.io")),
        ("vinopop", Value::Null),
        ("vinosearch", Value::Null),
        ("vinoauthface", Value::Null),
    ] {
        assert_eq!(component(&doc, id)["registry"], registry, "{id}");
    }
}

#[test]
fn a_command_in_both_bins_is_listed_as_shadowed() {
    let home = Home::new("shadowed");
    let local = home.script(".local/bin/vinosearch", "echo 'vinosearch 8.0.0'\n");
    let cargo = home.script(".cargo/bin/vinosearch", "echo 'vinosearch 7.0.0'\n");
    let doc = home.list();
    assert_eq!(
        component(&doc, "vinosearch")["shadowed"],
        json!([{"command": "vinosearch", "runs": local, "hidden": cargo}])
    );
}

/// A `vinowatch` built from a checkout, beside the release installer's marker:
/// it says `dev`, so it's a source build, with the checkout's `git describe`
/// in `checkout` and no update from a number comparison.
#[test]
fn a_dev_binary_beside_a_release_marker_is_a_source_build_with_its_describe() {
    let home = Home::new("dev-source");
    home.script(".local/bin/vinowatch", "echo 'vinowatch dev'\n");
    home.script(".local/bin/vinowatch-upgrade", "exit 0\n");
    let checkout = home.join("src/vinoWatch");
    fs::create_dir_all(&checkout).unwrap();
    for args in [
        &["init", "-q"][..],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "x",
        ],
        &["tag", "v3"],
    ] {
        let status = Command::new("git")
            .arg("-C")
            .arg(&checkout)
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    }
    let doc = home.list();
    let watch = component(&doc, "vinowatch");
    assert_eq!(
        watch["installed"],
        json!({"channel": "source", "version": "dev"})
    );
    assert_eq!(watch["checkout"]["describe"], "v3");
    assert_ne!(watch["update"]["state"], "available");
}

#[test]
fn an_action_prints_line_events_then_one_done_event() {
    let home = Home::new("events-done");
    let (events, code) =
        home.install_from_release("echo '== Installing'\necho 'checksum verified'\n");
    assert_eq!(
        events,
        [
            json!({"event": "line", "text": "== Installing"}),
            json!({"event": "line", "text": "checksum verified"}),
            json!({"event": "done", "app": "vinopilot", "channel": "release", "result": {"outcome": "done"}}),
        ]
    );
    assert_eq!(code, Some(0));
}

#[test]
fn a_failed_action_gives_the_installers_cross_line_as_its_reason_and_exits_1() {
    let home = Home::new("events-failed");
    let (events, code) = home.install_from_release(
        "echo '== Installing'\necho '✗ No release for this machine' >&2\necho 'bye'\nexit 1\n",
    );
    assert_eq!(
        events.last().unwrap(),
        &json!({
            "event": "done",
            "app": "vinopilot",
            "channel": "release",
            "result": {"outcome": "failed", "reason": "No release for this machine"},
        })
    );
    assert!(
        events[..events.len() - 1]
            .iter()
            .all(|e| e["event"] == "line")
    );
    assert_eq!(code, Some(1));
}

#[test]
fn steps_prints_the_script_without_running_it() {
    let home = Home::new("steps");
    let out = home.run(&["steps", "watch", "install", "--via", "release"]);
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("release_run install.sh"), "{text}");
    assert!(
        text.contains("RELEASE=https://github.com/karanshukla/vinoWatch/releases/latest/download")
    );
}

#[test]
fn no_gui_reaches_the_installer_and_is_refused_where_it_means_nothing() {
    let home = Home::new("no-gui");
    let out = home.run(&["steps", "search", "install", "--no-gui"]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("release_run install.sh --no-gui"), "{text}");
    for refused in [
        ["update", "search", "--no-gui"].as_slice(),
        ["uninstall", "search", "--no-gui", "--yes"].as_slice(),
        ["clean", "search", "--no-gui", "--yes"].as_slice(),
        ["steps", "search", "update", "--no-gui"].as_slice(),
        ["install", "whisper", "--via", "flatpak", "--no-gui"].as_slice(),
        ["install", "vinouserinterface", "--no-gui"].as_slice(),
        ["install", "pop", "--no-gui"].as_slice(),
    ] {
        let out = home.run(refused);
        assert_eq!(out.status.code(), Some(2), "{refused:?}");
        assert!(stderr(&out).contains("--no-gui"), "{}", stderr(&out));
    }
}

#[test]
fn config_json_is_the_source_root_that_list_uses() {
    let home = Home::new("config");
    let set = home.run(&["config", "source_root", "~/code"]);
    assert!(set.status.success(), "{}", stderr(&set));
    let out = home.run(&["config", "--json"]);
    let config: Value = serde_json::from_slice(&out.stdout).unwrap();
    let code = home.join("code");
    assert_eq!(config, json!({"source_root": code}));
    assert_eq!(home.list()["source_root"], json!(code));
    assert!(home.join(".config/vinopilot/config").is_file());
}

#[test]
fn usage_errors_exit_2() {
    let home = Home::new("usage");
    for args in [
        &["install", "nope"][..],
        &["install"],
        &["install", "pop", "--via", "pypi"],
        &["install", "pop", "--via", "flatpak"],
        &["frobnicate"],
        &["--bogus"],
    ] {
        let out = home.run(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {}", stderr(&out));
    }
}

#[test]
fn uninstall_without_yes_or_a_terminal_is_a_usage_error() {
    let home = Home::new("uninstall-noyes");
    let out = home.run(&["uninstall", "ovfetch", "--via", "release", "--json"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("--yes"), "{}", stderr(&out));
    assert!(out.stdout.is_empty(), "it ran");
}

#[test]
fn uninstalling_what_isnt_there_fails_without_running_anything() {
    let home = Home::new("uninstall");
    let out = home.run(&["uninstall", "watch", "--yes"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("isn't installed"));
}

const SEARCH_CACHE: &str = ".var/app/dev.vinosearch.VinoSearch/cache";

/// A home where vinoSearch's Flatpak is gone and left 5 bytes of cache. The
/// machine running the tests may have that Flatpak system-wide; then nothing
/// is a leftover, and this is `None`.
fn home_with_a_leftover(name: &str) -> Option<Home> {
    if Path::new("/var/lib/flatpak/app/dev.vinosearch.VinoSearch").exists() {
        return None;
    }
    let home = Home::new(name);
    fs::create_dir_all(home.join(SEARCH_CACHE)).unwrap();
    fs::write(home.join(SEARCH_CACHE).join("blob"), "12345").unwrap();
    Some(home)
}

#[test]
fn leftovers_lists_what_an_uninstalled_flatpak_left_with_its_size() {
    let Some(home) = home_with_a_leftover("leftovers-list") else {
        return;
    };
    let doc = home.list();
    assert_eq!(
        component(&doc, "vinosearch")["leftovers"],
        json!([{"path": home.join(SEARCH_CACHE), "bytes": 5}])
    );
    assert_eq!(component(&doc, "vinowhisper")["leftovers"], json!([]));
}

#[test]
fn clean_deletes_the_leftovers_and_ends_with_a_done_event() {
    let Some(home) = home_with_a_leftover("leftovers-clean") else {
        return;
    };
    let out = home.run(&["clean", "--yes", "--json"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let text = String::from_utf8_lossy(&out.stdout);
    let done: Value = serde_json::from_str(text.lines().last().unwrap()).unwrap();
    assert_eq!(
        done,
        json!({"event": "done", "app": "vinosearch", "channel": "flatpak", "result": {"outcome": "done"}})
    );
    assert!(!home.join(SEARCH_CACHE).exists());
}

#[test]
fn clean_without_yes_or_a_terminal_deletes_nothing() {
    let Some(home) = home_with_a_leftover("leftovers-noyes") else {
        return;
    };
    let out = home.run(&["clean", "search"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("--yes"), "{}", stderr(&out));
    assert!(home.join(SEARCH_CACHE).join("blob").exists());
}

#[test]
fn clean_with_nothing_left_succeeds() {
    let out = Home::new("leftovers-none").run(&["clean", "search"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
}

/// `vinopilot --version`, whatever the build.
fn reported_version() -> String {
    let out = Home::new("version").run(&["--version"]);
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// Built with `VINOPILOT_VERSION` (release CI): the number, and it's the
/// crate's (build.rs refuses any other). Without it, this test has nothing to
/// say.
#[test]
fn a_release_build_reports_its_version() {
    if let Some(stamped) = option_env!("VINOPILOT_VERSION") {
        assert_eq!(reported_version(), format!("vinopilot {stamped}"));
        assert_eq!(stamped, env!("CARGO_PKG_VERSION"));
    }
}

/// Built in this checkout without the variable: `dev`.
#[test]
fn an_unstamped_build_reports_dev() {
    if option_env!("VINOPILOT_VERSION").is_none() {
        assert_eq!(reported_version(), "vinopilot dev");
    }
}

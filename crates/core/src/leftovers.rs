//! What an app's Flatpak left in `~/.var/app` when something other than
//! vinoPilot uninstalled it: Flatpak has no uninstall hook, so the
//! downloaded models and the cache stay.

use std::path::{Path, PathBuf};

use crate::catalog::{Action, Channel, Id};
use crate::detect::Paths;

/// A folder that [`Action::Clean`] deletes.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Leftover {
    pub path: PathBuf,
    pub bytes: u64,
}

/// The models and cache of `id`'s Flatpak when it isn't installed, for the
/// user or system-wide (pinned by
/// `tests::models_and_cache_without_their_flatpak_are_leftovers`,
/// `tests::an_installed_flatpak_has_no_leftovers`). A native install of the
/// same app doesn't use them (pinned by
/// `detect::tests::a_native_install_does_not_hide_its_flatpaks_leftovers`).
pub fn find(paths: &Paths, id: Id) -> Vec<Leftover> {
    let (Some(app_id), Some(models)) = (id.flatpak(), id.flatpak_models()) else {
        return Vec::new();
    };
    if paths.has_flatpak(app_id) {
        return Vec::new();
    }
    let kept = paths.home.join(".var/app").join(app_id);
    [kept.join("data").join(models), kept.join("cache")]
        .into_iter()
        .map(|path| Leftover {
            bytes: size_of(&path),
            path,
        })
        .filter(|leftover| leftover.bytes > 0)
        .collect()
}

/// The bytes of the files under `path`, not following symlinks: deleting it
/// doesn't either.
fn size_of(path: &Path) -> u64 {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return 0;
    };
    if !meta.is_dir() {
        return meta.len();
    }
    std::fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| size_of(&entry.path()))
        .sum()
}

pub fn total(leftovers: &[Leftover]) -> u64 {
    leftovers.iter().map(|leftover| leftover.bytes).sum()
}

/// `1.2 GB`, in the decimal units file managers use.
pub fn human_size(bytes: u64) -> String {
    let mut size = bytes as f64;
    let mut unit = "bytes";
    for larger in ["kB", "MB", "GB", "TB"] {
        if size < 999.95 {
            break;
        }
        size /= 1000.0;
        unit = larger;
    }
    if unit == "bytes" {
        format!("{bytes} bytes")
    } else {
        format!("{size:.1} {unit}")
    }
}

/// What deleting them removes and keeps, for the confirmation: each path
/// with its size, `shown` as the frontend writes paths.
pub fn clean_note(leftovers: &[Leftover], shown: impl Fn(&Path) -> String) -> String {
    let mut note = String::from("Deletes what the uninstalled Flatpak left:\n");
    for leftover in leftovers {
        note.push_str(&format!(
            "{} ({})\n",
            shown(&leftover.path),
            human_size(leftover.bytes)
        ));
    }
    note.push_str("Keeps your data and settings.");
    note
}

/// The way in and the action that delete leftovers.
pub const CLEAN: (Channel, Action) = (Channel::Flatpak, Action::Clean);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::Scratch;
    use vino_ui::App;

    const APPS: [(Id, &str, &str); 2] = [
        (
            Id::App(App::Whisper),
            "io.github.karanshukla.vinowhisper",
            "vinowhisper",
        ),
        (
            Id::App(App::Search),
            "dev.vinosearch.VinoSearch",
            "vinosearch",
        ),
    ];

    fn paths_under(home: &Path) -> Paths {
        Paths {
            home: home.to_path_buf(),
            source_root: home.join("src"),
            system_bin: home.join("usr/bin"),
            system_flatpak: home.join("var/lib/flatpak"),
        }
    }

    /// A home with 3 bytes of models, 2 of cache, and data to keep.
    fn home_with_leftovers(name: &str) -> Scratch {
        let home = Scratch::new(name);
        for (_, app_id, slug) in APPS {
            let kept = format!(".var/app/{app_id}");
            home.write(&format!("{kept}/data/{slug}/models/a/m.bin"), "123");
            home.write(&format!("{kept}/cache/ov/blob"), "12");
            home.write(&format!("{kept}/data/{slug}/mine"), "yours");
        }
        home
    }

    #[test]
    fn models_and_cache_without_their_flatpak_are_leftovers() {
        let home = home_with_leftovers("leftovers");
        for (id, app_id, slug) in APPS {
            let kept = home.join(".var/app").join(app_id);
            assert_eq!(
                find(&paths_under(&home), id),
                [
                    Leftover {
                        path: kept.join("data").join(slug).join("models"),
                        bytes: 3
                    },
                    Leftover {
                        path: kept.join("cache"),
                        bytes: 2
                    },
                ]
            );
        }
    }

    #[test]
    fn an_installed_flatpak_has_no_leftovers() {
        for installation in [".local/share/flatpak", "var/lib/flatpak"] {
            let home = home_with_leftovers("leftovers-installed");
            for (id, app_id, _) in APPS {
                home.mkdir(&format!("{installation}/app/{app_id}/current/active/files"));
                assert_eq!(find(&paths_under(&home), id), [], "{installation}");
            }
        }
    }

    #[test]
    fn empty_folders_are_not_leftovers() {
        let home = Scratch::new("leftovers-empty");
        for (id, app_id, slug) in APPS {
            home.mkdir(&format!(".var/app/{app_id}/data/{slug}/models"));
            home.mkdir(&format!(".var/app/{app_id}/cache/tmp"));
            assert_eq!(find(&paths_under(&home), id), []);
        }
    }

    #[test]
    fn a_symlink_counts_as_itself_not_what_it_points_to() {
        let home = Scratch::new("leftovers-symlink");
        let big = home.write("elsewhere/big", vec![0; 5000]);
        let cache = home.mkdir(".var/app/dev.vinosearch.VinoSearch/cache");
        std::os::unix::fs::symlink(big.parent().unwrap(), cache.join("link")).unwrap();
        assert!(size_of(&cache) < 5000);
    }

    #[test]
    fn sizes_read_in_decimal_units() {
        assert_eq!(human_size(512), "512 bytes");
        assert_eq!(human_size(1_500), "1.5 kB");
        assert_eq!(human_size(999_960), "1.0 MB");
        assert_eq!(human_size(2_340_000_000), "2.3 GB");
    }
}

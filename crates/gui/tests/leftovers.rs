//! A card's Delete leftover models… confirms in place, with the paths and
//! sizes that go.

mod support;

use std::collections::HashMap;

use vino_ui::App;
use vino_ui::egui_kittest::kittest::Queryable;
use vinopilot_core::catalog::{Channel, Id};
use vinopilot_core::detect::Local;
use vinopilot_core::leftovers::{self, Leftover};

const BUTTON: &str = "Delete leftover models…";
const WHISPER: Id = Id::App(App::Whisper);

fn left() -> Vec<Leftover> {
    vec![Leftover {
        path: "/data/models".into(),
        bytes: 1_200_000_000,
    }]
}

#[test]
fn confirming_shows_the_paths_and_their_size() {
    let local = Local {
        leftovers: left(),
        ..Default::default()
    };
    let mut h = support::window(HashMap::from([(WHISPER, local)]), HashMap::new());
    let note = leftovers::clean_note(&left(), |path| path.display().to_string());
    assert!(note.contains("/data/models (1.2 GB)"));

    h.get_by_label(BUTTON).click();
    h.run();
    h.get_by_label(&note);
    h.get_by_label("Delete");

    h.get_by_label("Cancel").click();
    h.run();
    assert!(h.query_by_label(&note).is_none());
    h.get_by_label(BUTTON);
}

#[test]
fn an_installed_app_can_have_them_too() {
    let local = Local {
        leftovers: left(),
        ..support::installed(Channel::Release, "1.0.0")
    };
    let h = support::window(HashMap::from([(WHISPER, local)]), HashMap::new());
    h.get_by_label("Uninstall…");
    h.get_by_label(BUTTON);
}

#[test]
fn without_leftovers_there_is_no_button() {
    let local = support::installed(Channel::Release, "1.0.0");
    let h = support::window(HashMap::from([(WHISPER, local)]), HashMap::new());
    assert!(h.query_by_label(BUTTON).is_none());
}

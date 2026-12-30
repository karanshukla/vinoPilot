//! The window under test, shared by the integration tests.

use std::collections::HashMap;

use vino_ui::egui_kittest::Harness;
use vino_ui::theme;
use vinopilot_core::Config;
use vinopilot_core::catalog::{Channel, Id};
use vinopilot_core::detect::{Installed, Local};
use vinopilot_core::remote::Latest;
use vinopilot_gui::Pilot;

/// The window, styled and run once, showing exactly `local` and `latest`.
pub fn window(
    local: HashMap<Id, Local>,
    latest: HashMap<Id, Latest>,
) -> Harness<'static, (Pilot, bool)> {
    let config = Config {
        source_root: "/nowhere".into(),
        theme: "system".into(),
        system_title_bar: false,
        system_colors: false,
        update_reminders: false,
        auto_update: false,
    };
    let mut h = Harness::builder()
        .with_size((1000.0, 720.0))
        .build_ui_state(
            |ui, (pilot, styled): &mut (Pilot, bool)| {
                if !*styled {
                    theme::apply(ui.ctx());
                    *styled = true;
                }
                pilot.ui(ui);
            },
            (Pilot::with(config, local, latest), false),
        );
    h.run();
    h
}

/// Installed through `channel` at `version`, and nothing else found.
pub fn installed(channel: Channel, version: &str) -> Local {
    Local {
        installed: Some(Installed {
            channel,
            version: Some(version.into()),
        }),
        ..Default::default()
    }
}

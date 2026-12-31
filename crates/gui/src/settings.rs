//! The settings popover in the header: where source checkouts go, and whose
//! title bar and colours the window has, and whether it looks for updates.

use vino_ui::eframe::egui::{self, RichText};
use vino_ui::{Button, theme, widgets};
use vinopilot_core::catalog::Id;
use vinopilot_core::config;

use crate::{Pilot, tilde};

impl Pilot {
    pub(super) fn settings_popup(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let p = theme::palette(&ctx);
        let max_w = widgets::popup_width(&ctx, 340.0);
        ui.set_max_width(max_w);
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.label(
            RichText::new("Settings")
                .size(15.0)
                .family(theme::semibold())
                .color(p.text),
        );
        widgets::small(ui, "Source folder");
        widgets::mono(
            ui,
            &format!(
                "Example: {}",
                tilde(&self.paths().checkout(Id::App(vino_ui::App::Search)))
            ),
        );
        ui.add_space(2.0);
        let wanted = config::expand(self.source_field.trim(), &config::home());
        let dirty = wanted != self.config.source_root;
        let busy = self.busy();
        let mut apply = false;
        let field_w = (max_w - 80.0).clamp(130.0, 220.0);
        ui.horizontal_wrapped(|ui| {
            let edit = ui.add_enabled(
                !busy,
                widgets::field(&mut self.source_field, "~/Development", field_w),
            );
            ctx.accesskit_node_builder(edit.id, |node| {
                node.set_label("Source folder");
            });
            if dirty && !busy && edit.lost_focus() {
                apply = true;
            }
            if ui
                .add_enabled(dirty && !busy, Button::tonal("Apply").small())
                .clicked()
            {
                apply = true;
            }
        });
        if apply {
            self.config.source_root = wanted;
            self.save_config();
            self.rescan(&ctx);
        }
        let mut mode = theme::ThemeMode::parse(&self.config.theme);
        let mode_changed = vino_ui::window::theme_row(ui, &mut mode);
        if mode_changed {
            self.config.theme = mode.as_str().into();
        }
        let colors = vino_ui::window::system_colours_row(ui, &mut self.config.system_colors);
        let title_bar = vino_ui::window::title_bar_row(
            ui,
            &mut self.config.system_title_bar,
            &mut self.app_title_bar,
        );
        let reminders = switch_row(
            ui,
            "Remind me about updates",
            "Checks once a day while this window stays open, as well as when it opens.",
            &mut self.config.update_reminders,
        );
        let install = self.config.update_reminders
            && switch_row(
                ui,
                "Install updates automatically",
                "Only vinoPilot itself, and only when installed from a release.",
                &mut self.config.auto_update,
            );
        if mode_changed || colors || title_bar || reminders || install {
            self.save_config();
        }
    }

    fn save_config(&self) {
        if let Err(e) = self.config.save() {
            eprintln!("vinopilot: couldn't save the config: {e}");
        }
    }
}

fn switch_row(ui: &mut egui::Ui, title: &str, help: &str, on: &mut bool) -> bool {
    let mut changed = false;
    widgets::Row::new(title).help(help).show(ui, |ui, _| {
        changed = widgets::switch(ui, on, title).changed();
    });
    changed
}

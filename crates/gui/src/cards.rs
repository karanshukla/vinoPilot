//! The catalog grid: user-facing apps and developer/runtime tools, each with
//! its logo, status, split Install button or Update/Uninstall actions, and
//! inline confirmation or running-job feedback.

use vino_ui::eframe::egui::{self, RichText};
use vino_ui::{Button, ChipKind, Icon, MenuItem, Tone, a11y, logo, theme, widgets};
use vinopilot_core::catalog::{self, Action, Channel, Id};
use vinopilot_core::detect::{Installed, Local, SystemPackage};
use vinopilot_core::leftovers;
use vinopilot_core::status::Update;

use crate::{Filter, Pilot, VERSION, desktop, tilde};

/// Up to four columns on wide desktop displays; drops smoothly to 3, 2, then 1.
const MAX_COLUMNS: usize = 4;
/// Narrowest comfortable card width for a logo, title, tags, and split button.
const CARD_MIN: f32 = 268.0;
/// Minimum cell height in multi-column rows so adjacent cards align at 1x scale
/// without clipping taller content at 2x text scale.
const CARD_MIN_HEIGHT: f32 = 193.0;
/// The card's outline and the padding inside it.
const CARD_MARGIN: f32 = 16.0;
pub(super) const GAP: f32 = 14.0;
const COMPACT_GAP: f32 = 10.0;
/// The grid stops growing here, so cards don't stretch across an ultrawide screen.
pub(super) const PAGE_MAX: f32 = 4.0 * 300.0 + 3.0 * GAP;

/// End-user vinoPilot apps, starting with vinoPilot itself and then vinopilot.ca's order.
const APPS: [Id; 8] = [
    Id::App(vino_ui::App::Pilot),
    Id::App(vino_ui::App::Whisper),
    Id::App(vino_ui::App::AuthFace),
    Id::App(vino_ui::App::OpenEffects),
    Id::App(vino_ui::App::Pop),
    Id::App(vino_ui::App::Speak),
    Id::App(vino_ui::App::Search),
    Id::App(vino_ui::App::Watch),
];

/// Developer and runtime components managed alongside the apps.
const TOOLS: [Id; 2] = [Id::Ovfetch, Id::Ui];

/// Every card in catalog order.
pub(super) const CARDS: [Id; 10] = [
    Id::App(vino_ui::App::Pilot),
    Id::App(vino_ui::App::Whisper),
    Id::App(vino_ui::App::AuthFace),
    Id::App(vino_ui::App::OpenEffects),
    Id::App(vino_ui::App::Pop),
    Id::App(vino_ui::App::Speak),
    Id::App(vino_ui::App::Search),
    Id::App(vino_ui::App::Watch),
    Id::Ovfetch,
    Id::Ui,
];

impl Pilot {
    fn matches_filter(&self, id: Id) -> bool {
        match self.filter {
            Filter::All => true,
            Filter::Installed => self.local.get(&id).is_some_and(|l| l.installed.is_some()),
            Filter::Updates => matches!(self.update(id), Update::Available { .. }),
        }
    }

    pub(super) fn grid(&mut self, ui: &mut egui::Ui) {
        let apps: Vec<Id> = APPS
            .into_iter()
            .filter(|id| self.matches_filter(*id))
            .collect();
        let tools: Vec<Id> = TOOLS
            .into_iter()
            .filter(|id| self.matches_filter(*id))
            .collect();
        if apps.is_empty() && tools.is_empty() {
            let unchecked_updates = self.filter == Filter::Updates && self.latest.is_empty();
            let message = match self.filter {
                Filter::Updates if unchecked_updates => "Haven't checked for updates yet.",
                Filter::Updates => "Everything is up to date.",
                Filter::Installed => "Nothing installed yet.",
                Filter::All => "No apps found.",
            };
            let ctx = ui.ctx().clone();
            widgets::empty_state(ui, message, |ui| {
                if unchecked_updates
                    && self.checking.is_none()
                    && ui
                        .add(
                            Button::secondary("Check for updates")
                                .icon(Icon::Refresh)
                                .small(),
                        )
                        .clicked()
                {
                    self.check(&ctx);
                }
                if ui.add(Button::ghost("Show all").small()).clicked() {
                    self.filter = Filter::All;
                }
            });
            return;
        }
        if !apps.is_empty() {
            self.card_rows(ui, &apps);
        }
        if !tools.is_empty() {
            widgets::group_label(ui, "Developer & runtime");
            ui.add_space(6.0);
            self.card_rows(ui, &tools);
        }
    }

    fn card_rows(&mut self, ui: &mut egui::Ui, ids: &[Id]) {
        let gap = if vino_ui::SizeClass::for_ui(ui).is_compact() {
            COMPACT_GAP
        } else {
            GAP
        };
        let single_column =
            widgets::grid_columns(ui.available_width(), CARD_MIN, gap, MAX_COLUMNS) == 1;
        widgets::responsive_grid(ui, ids, CARD_MIN, gap, MAX_COLUMNS, |ui, id, card_w| {
            self.card(ui, *id, card_w, single_column);
        });
    }

    fn card(&mut self, ui: &mut egui::Ui, id: Id, width: f32, single_column: bool) {
        let ctx = ui.ctx().clone();
        let palette = theme::palette(&ctx);
        let local = self.local.get(&id).cloned().unwrap_or_default();
        let update = self.update(id);
        let confirming = self
            .confirm
            .filter(|(card, _)| *card == id)
            .map(|(_, action)| action);
        let running_here = self
            .active_job()
            .filter(|(job_id, _)| *job_id == id)
            .map(|(_, action)| action);
        let busy = self.busy();
        // Restarting between two of its jobs would drop the rest (pinned by
        // `lib::tests::restarting_waits_for_the_rest_of_update_all` and
        // `lib::tests::restarting_is_open_once_update_all_is_over`).
        let updating_all = !self.queue.is_empty();
        let mut outcome = Outcome {
            intent: None,
            confirm: self.confirm,
            restart: false,
        };
        let restart_to = (id == Id::App(vino_ui::App::Pilot))
            .then(|| self.restart_to())
            .flatten();
        let channels = id.channels();
        let looking = self.scanning.is_some() && self.local.is_empty();
        let install_from = format!("Install options for {}", id.name());

        let margin = CARD_MARGIN - 1.0;
        let vertical_pad = if single_column { 11 } else { 13 };
        let (fill, outline) = if confirming.is_some() {
            (palette.error_tint, palette.error_rule)
        } else if running_here.is_some() {
            (palette.tint, palette.accent)
        } else {
            (palette.surface, palette.rule)
        };
        egui::Frame::new()
            .fill(fill)
            .stroke(egui::Stroke::new(1.0, outline))
            .corner_radius(theme::shape::LARGE_INCREASED)
            .inner_margin(egui::Margin {
                left: margin as i8,
                right: margin as i8,
                top: vertical_pad,
                bottom: vertical_pad,
            })
            .show(ui, |ui| {
                ui.set_width((width - 2.0 * CARD_MARGIN).max(1.0));
                if !single_column {
                    ui.set_min_height(CARD_MIN_HEIGHT - 24.0);
                }
                ui.spacing_mut().item_spacing.y = 4.0;
                let top = ui.cursor().top();

                title_row(ui, id, &local, width - 2.0 * CARD_MARGIN);
                blurb(ui, id, &local, confirming);
                ui.add_space(2.0);
                status_line(ui, id, &local, &update, looking);
                checkout_note(ui, &local, confirming.is_some());

                if single_column {
                    ui.add_space(6.0);
                } else {
                    let used = ui.cursor().top() - top;
                    let button_rows = if offers_clean(&local, confirming) {
                        2.0 * widgets::SMALL_HEIGHT + ui.spacing().item_spacing.y
                    } else {
                        widgets::SMALL_HEIGHT
                    };
                    let pad = (CARD_MIN_HEIGHT - 24.0 - used - button_rows).max(8.0);
                    ui.add_space(pad);
                }

                if let Some(action) = running_here {
                    ui.horizontal(|ui| {
                        widgets::spinner(ui);
                        let chip =
                            widgets::chip(ui, ChipKind::Neutral, &format!("{}…", action.verb()));
                        a11y::live(&chip);
                    });
                } else {
                    ui.add_enabled_ui(!busy && !updating_all && !looking, |ui| {
                        action_buttons(
                            ui,
                            id,
                            &local,
                            &update,
                            confirming,
                            restart_to.as_deref(),
                            &channels,
                            &install_from,
                            &mut outcome,
                        );
                    });
                }
            });
        self.confirm = outcome.confirm;
        if outcome.restart {
            restart(&ctx, self.flatpak);
        } else if let Some((channel, action)) = outcome.intent {
            self.end_batch();
            self.start(&ctx, id, channel, action);
        }
    }

    /// True when vinoPilot's own update has finished and its card shows a
    /// primary "Restart to use …" button.
    pub(super) fn restart_pending(&self) -> bool {
        self.restart_to().is_some()
    }

    /// What vinoPilot's own update installed, if it isn't this window's
    /// version. Every source build has the same one, so after an update a
    /// source build is always new (pinned by
    /// `lib::tests::a_source_build_that_updated_itself_offers_a_restart` and
    /// `lib::tests::a_release_at_this_windows_version_offers_no_restart`).
    pub(super) fn restart_to(&self) -> Option<String> {
        let pilot = Id::App(vino_ui::App::Pilot);
        let installed = self.local.get(&pilot)?.installed.as_ref()?;
        let version = installed.version.clone()?;
        if !self.updated_itself {
            None
        } else if installed.channel == Channel::Source {
            Some("the new build".into())
        } else {
            (version != VERSION).then_some(version)
        }
    }
}

/// What a card's buttons asked for this frame.
struct Outcome {
    intent: Option<(Channel, Action)>,
    confirm: Option<(Id, Action)>,
    restart: bool,
}

fn component_badge(ui: &mut egui::Ui, id: Id) {
    match id {
        Id::App(app) => {
            logo::app(ui, app, 22.0);
        }
        Id::Ovfetch => {
            widgets::file_tile(ui, Icon::Hardware, 22.0);
        }
        Id::Ui => {
            widgets::file_tile(ui, Icon::Flask, 22.0);
        }
    }
}

fn title_row(ui: &mut egui::Ui, id: Id, local: &Local, width: f32) {
    let has_tags = local.installed.is_some()
        || id.needs_root()
        || !local.shadowed.is_empty()
        || local.system_package.is_some();
    let draw_tags = |ui: &mut egui::Ui| {
        if let Some(installed) = &local.installed {
            widgets::tag(ui, Tone::Neutral, installed.channel.label(id));
        }
        if id.needs_root() {
            widgets::tag(ui, Tone::Neutral, "system")
                .on_hover_text("Installs system-wide (asks for your password)");
        }
        if let Some(shadowed) = local.shadowed.first() {
            widgets::chip(ui, ChipKind::Warn, "2 copies").on_hover_text(format!(
                "Running {}. {} is ignored.\n\
                 Uninstall and reinstall to clean up.",
                tilde(&shadowed.runs),
                tilde(&shadowed.hidden)
            ));
        }
        if let Some(system) = &local.system_package {
            distro_tag(ui, system);
        }
    };
    let stack_tags = has_tags && width < 290.0;
    let draw_title = |ui: &mut egui::Ui| {
        component_badge(ui, id);
        let name = ui.add(
            egui::Label::new(
                RichText::new(id.name())
                    .size(15.0)
                    .family(theme::semibold()),
            )
            .truncate(),
        );
        a11y::heading(&name, id.name(), 3);
    };
    if !stack_tags {
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                draw_tags(ui);
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let clip = ui.max_rect().intersect(ui.clip_rect());
                    ui.set_clip_rect(clip);
                    draw_title(ui);
                });
            });
        });
    } else {
        ui.horizontal(draw_title);
        ui.horizontal_wrapped(|ui| {
            draw_tags(ui);
        });
    }
}

fn blurb(ui: &mut egui::Ui, id: Id, local: &Local, confirming: Option<Action>) {
    let palette = theme::palette(ui.ctx());
    let note = match (confirming, &local.installed) {
        (Some(Action::Clean), _) => leftovers::clean_note(&local.leftovers, tilde),
        (Some(_), Some(installed)) => catalog::uninstall_note(id, installed.channel),
        _ => {
            widgets::muted(ui, id.blurb());
            return;
        }
    };
    ui.add(egui::Label::new(RichText::new(note).size(12.5).color(palette.error)).wrap());
}

fn checkout_note(ui: &mut egui::Ui, local: &Local, confirming: bool) {
    if let Some(checkout) = local.checkout.as_ref().filter(|_| !confirming) {
        let text = format!("{} · {}", tilde(&checkout.path), checkout.describe);
        widgets::mono(ui, &text).on_hover_text(format!("Source checkout: {text}"));
    }
}

/// Whether the card has a second row of buttons, for the leftovers.
fn offers_clean(local: &Local, confirming: Option<Action>) -> bool {
    confirming.is_none() && !local.leftovers.is_empty()
}

#[allow(clippy::too_many_arguments)]
fn action_buttons(
    ui: &mut egui::Ui,
    id: Id,
    local: &Local,
    update: &Update,
    confirming: Option<Action>,
    restart_to: Option<&str>,
    channels: &[Channel],
    install_from: &str,
    outcome: &mut Outcome,
) {
    if confirming == Some(Action::Clean) {
        ui.horizontal_wrapped(|ui| {
            if ui.add(Button::destructive("Delete").small()).clicked() {
                outcome.intent = Some(leftovers::CLEAN);
            }
            if ui.add(Button::ghost("Cancel").small()).clicked() {
                outcome.confirm = None;
            }
        });
        return;
    }
    ui.horizontal_wrapped(|ui| match &local.installed {
        None => {
            let default_channel = channels[0];
            if channels.len() > 1 {
                let split = widgets::split_button(
                    ui,
                    Button::tonal("Install").small(),
                    install_from,
                    |ui| {
                        ui.set_min_width(170.0);
                        for &channel in channels {
                            let label = format!("Install from {}", channel.label(id));
                            if ui.add(MenuItem::new(&label)).clicked() {
                                outcome.intent = Some((channel, Action::Install));
                            }
                        }
                    },
                );
                if split
                    .primary
                    .on_hover_text(format!("Install from {}", default_channel.label(id)))
                    .clicked()
                {
                    outcome.intent = Some((default_channel, Action::Install));
                }
            } else if ui
                .add(Button::tonal("Install").small())
                .on_hover_text(format!("Install from {}", default_channel.label(id)))
                .clicked()
            {
                outcome.intent = Some((default_channel, Action::Install));
            }
        }
        Some(installed) if confirming.is_some() => {
            let label = if id == Id::Ui {
                "Move to trash"
            } else {
                "Uninstall"
            };
            if ui.add(Button::destructive(label).small()).clicked() {
                outcome.intent = Some((installed.channel, Action::Uninstall));
            }
            if ui.add(Button::ghost("Cancel").small()).clicked() {
                outcome.confirm = None;
            }
        }
        Some(installed) => {
            if let Some(newer) = restart_to {
                if ui
                    .add(Button::primary(format!("Restart to use {newer}")).small())
                    .on_hover_text(format!("Installed {newer}; running {VERSION}"))
                    .clicked()
                {
                    outcome.restart = true;
                }
            } else {
                let button = if matches!(update, Update::Available { .. }) {
                    Button::tonal("Update")
                } else {
                    Button::secondary("Update")
                };
                if ui.add(button.small()).clicked() {
                    outcome.intent = Some((installed.channel, Action::Update));
                }
            }
            let label = if id == Id::Ui {
                "Trash checkout…"
            } else {
                "Uninstall…"
            };
            if ui.add(Button::ghost(label).small()).clicked() {
                outcome.confirm = Some((id, Action::Uninstall));
            }
        }
    });
    if offers_clean(local, confirming) {
        let size = leftovers::human_size(leftovers::total(&local.leftovers));
        if ui
            .add(Button::ghost("Delete leftover models…").small())
            .on_hover_text(format!(
                "Its uninstalled Flatpak left {size} of models and cache"
            ))
            .clicked()
        {
            outcome.confirm = Some((id, Action::Clean));
        }
    }
}

/// Starts the installed window and closes this one.
fn restart(ctx: &egui::Context, flatpak: bool) {
    let mut new = if flatpak {
        let mut run = vinopilot_core::command("flatpak");
        run.args(["run", desktop::APP_ID]);
        run
    } else {
        vinopilot_core::command("vinopilot-gui")
    };
    match new.spawn() {
        Ok(_) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        Err(e) => eprintln!("vinopilot: couldn't start the new vinopilot-gui: {e}"),
    }
}

/// `RPM` in a warn chip plus a copy button for the command that removes it.
fn distro_tag(ui: &mut egui::Ui, system: &SystemPackage) {
    let tip = format!(
        "Installed via {} ({}). Remove with:\n{}",
        system.kind,
        system.packages.join(", "),
        system.remove
    );
    let copy = widgets::copy_button(ui, &system.remove, "Copy").on_hover_text(&tip);
    a11y::for_what(
        copy,
        &format!("removal command for the {} package", system.kind),
    );
    widgets::chip(ui, ChipKind::Warn, &system.kind.to_uppercase()).on_hover_text(tip);
}

/// "1.4.0 · v1.4.1 available", coloured by whether it needs the user.
fn status_line(ui: &mut egui::Ui, id: Id, local: &Local, update: &Update, looking: bool) {
    let palette = theme::palette(ui.ctx());
    let Some(Installed { version: raw, .. }) = &local.installed else {
        widgets::small(
            ui,
            if looking {
                "Scanning…"
            } else {
                "Not installed"
            },
        );
        return;
    };
    let label = local.version_label();
    let version = label.as_deref().unwrap_or("installed");
    let (text, color) = match update {
        Update::Available { to } => (format!("{version} · {to} available"), palette.warn),
        Update::UpToDate => (format!("{version} · up to date"), palette.muted),
        Update::Unknown { reason: Some(why) } => (format!("{version} · {why}"), palette.muted),
        Update::Unknown { reason: None } => (version.to_string(), palette.text),
    };
    let shown = ui.add(egui::Label::new(RichText::new(text).size(13.0).color(color)).truncate());
    if id == Id::App(vino_ui::App::Pilot) && raw.as_deref() != Some(VERSION) {
        shown.on_hover_text(format!("Running {VERSION}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cols(width: f32) -> usize {
        widgets::grid_columns(width, CARD_MIN, GAP, MAX_COLUMNS)
    }

    #[test]
    fn four_cards_that_fit_are_four_columns() {
        let four = 4.0 * CARD_MIN + 3.0 * GAP;
        assert_eq!(cols(four), 4);
        assert_eq!(cols(PAGE_MAX), 4);
    }

    #[test]
    fn three_cards_that_fit_are_three_columns() {
        let four = 4.0 * CARD_MIN + 3.0 * GAP;
        let three = 3.0 * CARD_MIN + 2.0 * GAP;
        assert_eq!(cols(four - 1.0), 3);
        assert_eq!(cols(three), 3);
    }

    #[test]
    fn two_cards_that_fit_are_two_columns() {
        let three = 3.0 * CARD_MIN + 2.0 * GAP;
        let two = 2.0 * CARD_MIN + GAP;
        assert_eq!(cols(three - 1.0), 2);
        assert_eq!(cols(two), 2);
    }

    #[test]
    fn a_narrow_window_is_one_column() {
        let two = 2.0 * CARD_MIN + GAP;
        assert_eq!(cols(two - 1.0), 1);
        assert_eq!(cols(340.0), 1);
    }
}

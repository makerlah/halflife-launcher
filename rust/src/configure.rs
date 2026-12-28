//! The Options > Configure games window.

use crate::config::{
    bundle_of, expand_home, is_windows_file, load_config, save_config, ConfigMap, GameConfig,
    GAMES,
};
use crate::paths;
use crate::theme::{self, BANNER_BLACK, EDGE, ERROR_BG, ERROR_FG, MUTED, ORANGE, SILVER, STEEL};
use crate::update::ReleaseInfo;
use egui::{Color32, Rounding, Stroke, Vec2};
use std::path::{Path, PathBuf};

/// Version string shown in the bottom-left of the settings window.
pub const VERSION: &str = match option_env!("LAUNCHER_VERSION") {
    Some(v) => v,
    None => "dev",
};

#[derive(Debug, Clone)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate,
    Available(ReleaseInfo),
    Downloading(String),
    Installed(String),
    Error(String),
}

pub enum UpdateAction {
    CheckNow,
    Install(ReleaseInfo),
    RestartNow,
}

struct GameDraft {
    windows: bool,
    program: String,
    prefix: String,
    args: String,
    original: GameConfig,
    was_configured: bool,
}

pub struct ConfigureState {
    base_dir: PathBuf,
    cfg_path: PathBuf,
    cfg: ConfigMap,
    drafts: Vec<GameDraft>,
    selected: usize,
    bundle_hl1: bool,
    bundle_hl2: bool,
    bms_installed: bool,
    hl3_released: bool,
    error: Option<String>,
}

impl ConfigureState {
    pub fn open(base_dir: PathBuf, cfg_path: PathBuf) -> Self {
        let (cfg, error) = match load_config(&cfg_path) {
            Ok(c) => (c, None),
            Err(e) => (
                ConfigMap::new(),
                Some(format!("could not read config.json: {e}")),
            ),
        };

        let bundle_hl1 = cfg.get("hl1").map(|g| g.bundled).unwrap_or(false);
        let bundle_hl2 = cfg.get("hl2").map(|g| g.bundled).unwrap_or(false);
        let bms_installed = cfg.get("bms").map(|g| g.installed).unwrap_or(false);
        let hl3_released = cfg.get("hl3").map(|g| g.released).unwrap_or(false);

        let drafts = GAMES
            .iter()
            .map(|g| {
                if let Some(old) = cfg.get(g.key) {
                    GameDraft {
                        windows: old.windows,
                        program: old.program.clone(),
                        prefix: old.prefix.clone(),
                        args: old.args.clone(),
                        original: old.clone(),
                        was_configured: true,
                    }
                } else {
                    let default = GameConfig {
                        windows: true,
                        args: g.default_args.to_string(),
                        ..GameConfig::default()
                    };
                    GameDraft {
                        windows: default.windows,
                        program: default.program.clone(),
                        prefix: default.prefix.clone(),
                        args: default.args.clone(),
                        original: default,
                        was_configured: false,
                    }
                }
            })
            .collect();

        Self {
            base_dir,
            cfg_path,
            cfg,
            drafts,
            selected: 0,
            bundle_hl1,
            bundle_hl2,
            bms_installed,
            hl3_released,
            error,
        }
    }

    fn is_shared(&self, key: &str) -> bool {
        (bundle_of(key) == Some("hl1") && self.bundle_hl1)
            || (bundle_of(key) == Some("hl2") && self.bundle_hl2)
    }

    fn is_disabled_in_picker(&self, key: &str) -> bool {
        self.is_shared(key)
            || (key == "bms" && !self.bms_installed)
            || (key == "hl3" && !self.hl3_released)
    }

    fn index_of(key: &str) -> usize {
        GAMES.iter().position(|g| g.key == key).unwrap_or(0)
    }

    fn save(&mut self) -> Result<(), String> {
        let mut new_cfg = self.cfg.clone();

        for (i, g) in GAMES.iter().enumerate() {
            let d = &self.drafts[i];
            let mut now = GameConfig {
                windows: d.windows,
                program: d.program.clone(),
                prefix: d.prefix.clone(),
                args: d.args.clone(),
                bundled: (g.key == "hl1" && self.bundle_hl1) || (g.key == "hl2" && self.bundle_hl2),
                installed: g.key == "bms" && self.bms_installed,
                released: g.key == "hl3" && self.hl3_released,
            };

            let shared = self.is_shared(g.key);

            // Leave untouched games alone.
            if now.program.trim().is_empty()
                && !d.was_configured
                && !now.bundled
                && !now.installed
                && !now.released
            {
                // A bundled add-on may still have its own launch options.
                if !shared || now.args == g.default_args {
                    continue;
                }
            }
            if d.was_configured && now == d.original {
                continue;
            }

            // Any game whose program is still empty can save its checkbox flags
            // (bundled / installed / released) without forcing a path first.
            let pending = now.program.trim().is_empty();
            if !shared && !pending {
                if let Err(err) = now.check() {
                    return Err(format!("{}: {err}", g.title));
                }
            }
            new_cfg.insert(g.key.to_string(), now);
        }

        save_config(&self.cfg_path, &new_cfg)?;
        self.cfg = new_cfg;
        Ok(())
    }

    /// Renders the settings UI inside the viewport. Returns `(should_close, optional_update_action)`.
    pub fn ui(
        &mut self,
        ctx: &egui::Context,
        update_status: &UpdateStatus,
    ) -> (bool, Option<UpdateAction>) {
        theme::apply_theme(ctx);
        let mut should_close = false;
        let mut update_action = None;

        if ctx.input(|i| i.viewport().close_requested()) {
            return (true, None);
        }

        egui::TopBottomPanel::bottom("configure_footer")
            .frame(
                egui::Frame::none()
                    .fill(BANNER_BLACK)
                    .inner_margin(egui::Margin::symmetric(16.0, 12.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("Version {VERSION}"))
                            .size(11.0)
                            .color(MUTED),
                    );
                    ui.add_space(6.0);
                    match update_status {
                        UpdateStatus::Idle | UpdateStatus::UpToDate | UpdateStatus::Error(_) => {
                            if ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new("Check for updates")
                                            .size(11.5)
                                            .color(SILVER),
                                    )
                                    .fill(STEEL)
                                    .stroke(Stroke::new(1.0_f32, EDGE))
                                    .rounding(Rounding::same(3.0)),
                                )
                                .clicked()
                            {
                                update_action = Some(UpdateAction::CheckNow);
                            }
                            if let UpdateStatus::UpToDate = update_status {
                                ui.label(
                                    egui::RichText::new("Up to date").size(11.5).color(MUTED),
                                );
                            } else if let UpdateStatus::Error(err) = update_status {
                                ui.label(
                                    egui::RichText::new(err).size(11.5).color(ERROR_FG),
                                );
                            }
                        }
                        UpdateStatus::Checking => {
                            ui.label(
                                egui::RichText::new("Checking for updates...")
                                    .size(11.5)
                                    .color(MUTED),
                            );
                        }
                        UpdateStatus::Available(rel) => {
                            let label = if paths::app_image().is_some() && rel.appimage_url.is_some()
                            {
                                format!("Update to {}", rel.version)
                            } else {
                                format!("Get {}", rel.version)
                            };
                            if ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new(label)
                                            .size(11.5)
                                            .color(Color32::WHITE)
                                            .font(theme::bold_font(11.5)),
                                    )
                                    .fill(ORANGE)
                                    .stroke(Stroke::NONE)
                                    .rounding(Rounding::same(3.0)),
                                )
                                .clicked()
                            {
                                update_action = Some(UpdateAction::Install(rel.clone()));
                            }
                        }
                        UpdateStatus::Downloading(ver) => {
                            ui.label(
                                egui::RichText::new(format!("Downloading {ver}..."))
                                    .size(11.5)
                                    .color(ORANGE),
                            );
                        }
                        UpdateStatus::Installed(ver) => {
                            if ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new(format!("Updated to {ver} — Restart"))
                                            .size(11.5)
                                            .color(Color32::WHITE)
                                            .font(theme::bold_font(11.5)),
                                    )
                                    .fill(ORANGE)
                                    .stroke(Stroke::NONE)
                                    .rounding(Rounding::same(3.0)),
                                )
                                .clicked()
                            {
                                update_action = Some(UpdateAction::RestartNow);
                            }
                        }
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let save_btn = egui::Button::new(
                            egui::RichText::new("Save")
                                .color(Color32::WHITE)
                                .font(theme::bold_font(14.5)),
                        )
                        .fill(ORANGE)
                        .stroke(Stroke::NONE)
                        .rounding(Rounding::same(4.0))
                        .min_size(Vec2::new(72.0, 34.0));

                        if ui.add(save_btn).clicked() {
                            match self.save() {
                                Ok(()) => should_close = true,
                                Err(err) => self.error = Some(err),
                            }
                        }
                    });
                });
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(BANNER_BLACK)
                    .inner_margin(egui::Margin::symmetric(16.0, 14.0)),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 10.0;

                // Top checkboxes.
                if ui
                    .checkbox(
                        &mut self.bundle_hl1,
                        "Are Half-Life, Opposing Force and Blue Shift bundled together?",
                    )
                    .changed()
                    && self.bundle_hl1
                    && bundle_of(GAMES[self.selected].key) == Some("hl1")
                {
                    self.selected = Self::index_of("hl1");
                }

                if ui
                    .checkbox(
                        &mut self.bundle_hl2,
                        "Are Half-Life 2, Episode One and Episode Two bundled together?",
                    )
                    .changed()
                    && self.bundle_hl2
                    && bundle_of(GAMES[self.selected].key) == Some("hl2")
                {
                    self.selected = Self::index_of("hl2");
                }

                if ui
                    .checkbox(&mut self.bms_installed, "I have Black Mesa installed")
                    .changed()
                    && !self.bms_installed
                    && GAMES[self.selected].key == "bms"
                {
                    self.selected = Self::index_of("hl1");
                }

                if ui
                    .checkbox(&mut self.hl3_released, "Half-Life 3 has been released")
                    .changed()
                    && !self.hl3_released
                    && GAMES[self.selected].key == "hl3"
                {
                    self.selected = Self::index_of("hl2");
                }

                ui.add_space(4.0);

                // Game selector dropdown.
                let combo_width = ui.available_width();
                egui::ComboBox::from_id_salt("game_picker")
                    .width(combo_width)
                    .selected_text(
                        egui::RichText::new(GAMES[self.selected].title)
                            .font(theme::bold_font(14.5)),
                    )
                    .show_ui(ui, |ui| {
                        for (i, g) in GAMES.iter().enumerate() {
                            let disabled = self.is_disabled_in_picker(g.key);
                            let label = if disabled {
                                egui::RichText::new(g.title).color(MUTED)
                            } else {
                                egui::RichText::new(g.title).color(SILVER)
                            };
                            if ui
                                .add_enabled(
                                    !disabled,
                                    egui::SelectableLabel::new(self.selected == i, label),
                                )
                                .clicked()
                            {
                                self.selected = i;
                            }
                        }
                    });

                ui.add_space(6.0);

                // Selected game form.
                let default_prefix_hint =
                    format!("Empty = {}", self.base_dir.join("prefix").display());
                let base_dir = self.base_dir.clone();
                let draft = &mut self.drafts[self.selected];

                egui::Grid::new("game_form")
                    .num_columns(2)
                    .spacing([14.0, 12.0])
                    .show(ui, |ui| {
                        // Type
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new("Type").font(theme::bold_font(14.0)));
                        });
                        ui.horizontal(|ui| {
                            ui.radio_value(&mut draft.windows, true, "Windows (.exe / .bat)");
                            ui.add_space(10.0);
                            ui.radio_value(&mut draft.windows, false, "Linux");
                        });
                        ui.end_row();

                        // Program
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new("Program").font(theme::bold_font(14.0)));
                        });
                        ui.horizontal(|ui| {
                            let browse_w = 82.0;
                            let input_w = (ui.available_width() - browse_w - 8.0).max(120.0);
                            ui.add_sized(
                                [input_w, 32.0],
                                egui::TextEdit::singleline(&mut draft.program)
                                    .hint_text("Full path to the game's program")
                                    .vertical_align(egui::Align::Center),
                            );
                            if ui
                                .add_sized([browse_w, 32.0], egui::Button::new("Browse"))
                                .clicked()
                            {
                                let start_dir = if !draft.program.trim().is_empty() {
                                    let expanded = expand_home(&draft.program);
                                    Path::new(&expanded)
                                        .parent()
                                        .map(Path::to_path_buf)
                                        .or_else(dirs::home_dir)
                                } else {
                                    dirs::home_dir()
                                };
                                let mut dialog = rfd::FileDialog::new();
                                if let Some(dir) = start_dir {
                                    if dir.exists() {
                                        dialog = dialog.set_directory(dir);
                                    }
                                }
                                if let Some(path) = dialog.pick_file() {
                                    let p = path.to_string_lossy().to_string();
                                    draft.windows = is_windows_file(&p);
                                    draft.program = p;
                                }
                            }
                        });
                        ui.end_row();

                        // Wine prefix
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new("Wine prefix").font(theme::bold_font(14.0)),
                            );
                        });
                        ui.horizontal(|ui| {
                            let browse_w = 82.0;
                            let input_w = (ui.available_width() - browse_w - 8.0).max(120.0);
                            ui.add_enabled_ui(draft.windows, |ui| {
                                ui.add_sized(
                                    [input_w, 32.0],
                                    egui::TextEdit::singleline(&mut draft.prefix)
                                        .hint_text(&default_prefix_hint)
                                        .vertical_align(egui::Align::Center),
                                );
                                if ui
                                    .add_sized([browse_w, 32.0], egui::Button::new("Browse"))
                                    .clicked()
                                {
                                    let start_dir = if !draft.prefix.trim().is_empty() {
                                        PathBuf::from(expand_home(&draft.prefix))
                                    } else {
                                        base_dir.clone()
                                    };
                                    let mut dialog = rfd::FileDialog::new();
                                    if start_dir.exists() {
                                        dialog = dialog.set_directory(start_dir);
                                    }
                                    if let Some(path) = dialog.pick_folder() {
                                        draft.prefix = path.to_string_lossy().to_string();
                                    }
                                }
                            });
                        });
                        ui.end_row();

                        // Launch options
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new("Launch options").font(theme::bold_font(14.0)),
                            );
                        });
                        let input_w = ui.available_width().max(120.0);
                        ui.add_sized(
                            [input_w, 32.0],
                            egui::TextEdit::singleline(&mut draft.args)
                                .vertical_align(egui::Align::Center),
                        );
                        ui.end_row();
                    });

                // Validation / load error banner.
                if let Some(err) = self.error.clone() {
                    ui.add_space(8.0);
                    egui::Frame::none()
                        .fill(ERROR_BG)
                        .stroke(Stroke::new(1.0_f32, ORANGE))
                        .rounding(Rounding::same(4.0))
                        .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(err).color(ERROR_FG).size(13.0));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let close_btn = egui::Button::new("Dismiss")
                                            .fill(STEEL)
                                            .stroke(Stroke::new(1.0_f32, EDGE));
                                        if ui.add(close_btn).clicked() {
                                            self.error = None;
                                        }
                                    },
                                );
                            });
                        });
                }
            });

        (should_close, update_action)
    }
}

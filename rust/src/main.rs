//! Half-Life Launcher: one button per game.

mod config;
mod configure;
mod launch;
mod paths;
mod theme;
mod update;

use config::{bundle_of, load_config, resolve, ConfigMap, GameDef, GAMES};
use configure::{ConfigureState, UpdateAction, UpdateStatus};
use egui::{ColorImage, TextureHandle, TextureOptions, Vec2, ViewportBuilder, ViewportId};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;
use update::CheckResult;

const DEFAULT_BANNER: &[u8] = include_bytes!("../half life banner.png");
const APP_ICON: &[u8] = include_bytes!("../packaging/halflife-launcher.png");
const WINDOW_WIDTH: f32 = 480.0;
const TOP_PAD: f32 = 12.0;
const MENU_PAD_V: f32 = 8.0;
const MENU_PAD_H: f32 = 16.0;
const ROW_SPACING: f32 = 6.0;
const SECTION_H: f32 = 18.0;
const BUTTON_H: f32 = 38.0;
const FOOTER_H: f32 = 30.0;

fn game_visible(cfg: &ConfigMap, g: &GameDef) -> bool {
    if let Some(main_key) = bundle_of(g.key) {
        if cfg.get(main_key).map(|c| c.bundled).unwrap_or(false) {
            return false;
        }
    }
    if g.key == "bms" {
        return cfg.get("bms").map(|c| c.installed).unwrap_or(false);
    }
    if g.key == "hl3" {
        return cfg.get("hl3").map(|c| c.released).unwrap_or(false);
    }
    true
}

fn exact_window_height(cfg: &ConfigMap, banner_aspect: f32) -> f32 {
    let banner_h = (WINDOW_WIDTH / banner_aspect).round();
    let mut sections = 0usize;
    let mut buttons = 0usize;
    for g in GAMES {
        if !game_visible(cfg, g) {
            continue;
        }
        if g.section.is_some() {
            sections += 1;
        }
        buttons += 1;
    }
    let footer_panel_h = FOOTER_H + 2.0 + MENU_PAD_V;
    let menu_gaps = (sections + buttons).saturating_sub(1) as f32 * ROW_SPACING;
    let menu_h = MENU_PAD_V
        + 4.0
        + (sections as f32 * SECTION_H)
        + (buttons as f32 * BUTTON_H)
        + menu_gaps;
    TOP_PAD + banner_h + menu_h + footer_panel_h + 4.0
}

enum GameEvent {
    WindowReady { launching_msg: String },
    Exited { key: String, error: Option<String> },
}

enum UpdateEvent {
    Checked { manual: bool, result: CheckResult },
    Installed(Result<String, String>),
}

struct LauncherApp {
    base_dir: PathBuf,
    data_dir: PathBuf,
    cache_dir: PathBuf,
    cfg: ConfigMap,
    status: String,
    banner: Option<TextureHandle>,
    banner_aspect: f32,
    running: HashMap<String, u32>,
    killed_by_user: HashSet<String>,
    game_tx: Sender<GameEvent>,
    game_rx: Receiver<GameEvent>,
    update_status: UpdateStatus,
    update_tx: Sender<UpdateEvent>,
    update_rx: Receiver<UpdateEvent>,
    configure: Option<ConfigureState>,
    last_height: f32,
}

impl LauncherApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::install_fonts(&cc.egui_ctx);
        theme::apply_theme(&cc.egui_ctx);

        let base_dir = paths::base_dir();
        let data_dir = paths::data_dir();
        paths::import_old(&data_dir);
        let cache_dir = paths::cache_dir();

        let (banner, banner_aspect) = load_banner(&cc.egui_ctx, &data_dir);
        let (game_tx, game_rx) = mpsc::channel();
        let (update_tx, update_rx) = mpsc::channel();

        let mut app = Self {
            base_dir,
            data_dir,
            cache_dir,
            cfg: ConfigMap::new(),
            status: String::new(),
            banner,
            banner_aspect,
            running: HashMap::new(),
            killed_by_user: HashSet::new(),
            game_tx,
            game_rx,
            update_status: UpdateStatus::Idle,
            update_tx,
            update_rx,
            configure: None,
            last_height: 0.0,
        };
        app.reload_config();
        app.last_height = exact_window_height(&app.cfg, app.banner_aspect);
        app.spawn_update_check(&cc.egui_ctx, false);
        app
    }

    fn spawn_update_check(&mut self, ctx: &egui::Context, manual: bool) {
        if manual {
            self.update_status = UpdateStatus::Checking;
        }
        let tx = self.update_tx.clone();
        let ctx_clone = ctx.clone();
        thread::spawn(move || {
            let result = update::check_for_update(configure::VERSION, manual);
            let _ = tx.send(UpdateEvent::Checked { manual, result });
            ctx_clone.request_repaint();
        });
    }

    fn spawn_update_install(&mut self, ctx: &egui::Context, release: update::ReleaseInfo) {
        if paths::app_image().is_none() || release.appimage_url.is_none() {
            update::open_url(&release.html_url);
            return;
        }
        self.update_status = UpdateStatus::Downloading(release.version.clone());
        let tx = self.update_tx.clone();
        let ctx_clone = ctx.clone();
        thread::spawn(move || {
            let res = update::install_appimage_update(&release, configure::VERSION)
                .map(|()| release.version);
            let _ = tx.send(UpdateEvent::Installed(res));
            ctx_clone.request_repaint();
        });
    }

    fn reload_config(&mut self) {
        let cfg_path = self.data_dir.join("config.json");
        match load_config(&cfg_path) {
            Ok(cfg) => self.cfg = cfg,
            Err(err) => self.status = format!("Bad config.json: {err}"),
        }
    }

    fn is_game_visible(&self, g: &GameDef) -> bool {
        game_visible(&self.cfg, g)
    }

    fn launch_game(&mut self, ctx: &egui::Context, g: &GameDef) {
        // Read fresh each time, so saved changes apply at once.
        let cfg_path = self.data_dir.join("config.json");
        let cfg = match load_config(&cfg_path) {
            Ok(c) => {
                self.cfg = c.clone();
                c
            }
            Err(err) => {
                self.status = format!("Bad config.json: {err}");
                return;
            }
        };

        let Some(game) = resolve(&cfg, g.key, g.default_args) else {
            self.status = "Not set up: click the gear".to_string();
            return;
        };

        let log_path = self.cache_dir.join(format!("{}.log", g.key));
        let cmd = match launch::build_command(game, &self.base_dir, g.umu_id) {
            Ok(c) => c,
            Err(err) => {
                self.status = err;
                return;
            }
        };

        let mut child = match launch::start_game(cmd, &log_path) {
            Ok(c) => c,
            Err(err) => {
                self.status = err;
                return;
            }
        };

        let pid = child.id();
        let launching_msg = format!("Launching {}...", g.title);
        self.killed_by_user.remove(g.key);
        self.running.insert(g.key.to_string(), pid);
        self.status = launching_msg.clone();

        // Clear "Launching <game>..." once the game window pops up (or after a short startup grace period).
        let ready_tx = self.game_tx.clone();
        let ready_ctx = ctx.clone();
        thread::spawn(move || {
            if launch::wait_until_window_or_started(pid, Duration::from_secs(6)) {
                let _ = ready_tx.send(GameEvent::WindowReady { launching_msg });
                ready_ctx.request_repaint();
            }
        });

        let key = g.key.to_string();
        let tx = self.game_tx.clone();
        let ctx_clone = ctx.clone();

        thread::spawn(move || {
            let error = match child.wait() {
                Ok(status) if status.success() => None,
                Ok(status) => {
                    let msg = launch::last_line(&log_path);
                    if msg.is_empty() {
                        Some(format!("exited with {status}"))
                    } else {
                        Some(msg)
                    }
                }
                Err(err) => Some(err.to_string()),
            };
            let _ = tx.send(GameEvent::Exited { key, error });
            ctx_clone.request_repaint();
        });
    }

    fn kill_game(&mut self, key: &str) {
        if let Some(&pid) = self.running.get(key) {
            self.killed_by_user.insert(key.to_string());
            launch::kill_session(pid);
        }
    }

    fn kill_all_running(&mut self) {
        let running: Vec<(String, u32)> = self
            .running
            .iter()
            .map(|(k, &pid)| (k.clone(), pid))
            .collect();
        for (key, pid) in running {
            self.killed_by_user.insert(key);
            launch::kill_session(pid);
        }
        self.status.clear();
    }
}

impl eframe::App for LauncherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Drain game window-ready and exit events.
        while let Ok(ev) = self.game_rx.try_recv() {
            match ev {
                GameEvent::WindowReady { launching_msg } => {
                    if self.status == launching_msg {
                        self.status.clear();
                    }
                }
                GameEvent::Exited { key, error } => {
                    self.running.remove(&key);
                    let was_killed = self.killed_by_user.remove(&key);
                    if was_killed {
                        self.status.clear();
                    } else if let Some(err) = error {
                        self.status = err;
                    } else {
                        self.status.clear();
                    }
                }
            }
        }

        // Drain background update events.
        while let Ok(ev) = self.update_rx.try_recv() {
            match ev {
                UpdateEvent::Checked { manual, result } => match result {
                    CheckResult::Available(rel) => {
                        if self.status.is_empty() {
                            self.status =
                                format!("Update {} available — open settings", rel.version);
                        }
                        self.update_status = UpdateStatus::Available(rel);
                    }
                    CheckResult::UpToDate => {
                        if manual {
                            self.update_status = UpdateStatus::UpToDate;
                        }
                    }
                    CheckResult::Error(err) => {
                        if manual {
                            self.update_status = UpdateStatus::Error(err);
                        }
                    }
                },
                UpdateEvent::Installed(Ok(ver)) => {
                    self.status = format!("Updated to {ver} — restart to apply");
                    self.update_status = UpdateStatus::Installed(ver);
                }
                UpdateEvent::Installed(Err(err)) => {
                    self.update_status = UpdateStatus::Error(err);
                }
            }
        }

        // Separate settings viewport when open.
        if let Some(mut cfg_state) = self.configure.take() {
            let mut close_now = false;
            let mut pending_action = None;
            let update_snapshot = self.update_status.clone();
            ctx.show_viewport_immediate(
                ViewportId::from_hash_of("configure_games"),
                ViewportBuilder::default()
                    .with_title("Configure games")
                    .with_inner_size([720.0, 520.0])
                    .with_min_inner_size([600.0, 440.0]),
                |ctx, _class| {
                    let (close, action) = cfg_state.ui(ctx, &update_snapshot);
                    close_now = close;
                    pending_action = action;
                },
            );
            if let Some(action) = pending_action {
                match action {
                    UpdateAction::CheckNow => self.spawn_update_check(ctx, true),
                    UpdateAction::Install(rel) => self.spawn_update_install(ctx, rel),
                    UpdateAction::RestartNow => match update::relaunch_appimage() {
                        Ok(()) => std::process::exit(0),
                        Err(err) => self.update_status = UpdateStatus::Error(err),
                    },
                }
            }
            if close_now {
                self.reload_config();
                ctx.request_repaint();
            } else {
                self.configure = Some(cfg_state);
            }
        }

        // Fit main window height to the exact visible games list.
        // On X11, winit's request_inner_size atomically updates WM_NORMAL_HINTS (min=max=size)
        // when is_resizable is false, so sending InnerSize alone resizes cleanly without
        // toggling Resizable (which previously re-locked to the stale height mid-resize).
        let target_h = exact_window_height(&self.cfg, self.banner_aspect);
        if (target_h - self.last_height).abs() > 0.5 {
            self.last_height = target_h;
            ctx.send_viewport_cmd_to(
                ViewportId::ROOT,
                egui::ViewportCommand::InnerSize(Vec2::new(WINDOW_WIDTH, target_h)),
            );
            ctx.request_repaint();
        }

        // Bottom footer is pinned in its own borderless panel so the kill-all and
        // settings gear icons can NEVER be pushed off-screen.
        egui::TopBottomPanel::bottom("main_footer")
            .show_separator_line(false)
            .frame(
                egui::Frame::none()
                    .fill(theme::BANNER_BLACK)
                    .inner_margin(egui::Margin {
                        left: MENU_PAD_H,
                        right: MENU_PAD_H,
                        top: 2.0,
                        bottom: MENU_PAD_V,
                    }),
            )
            .show(ctx, |ui| {
                let avail_w = ui.available_width();
                let col_w = avail_w.min(WINDOW_WIDTH - MENU_PAD_H * 2.0);
                let side_pad = ((avail_w - col_w) * 0.5).max(0.0);

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    if side_pad > 0.0 {
                        ui.add_space(side_pad);
                    }
                    ui.allocate_ui_with_layout(
                        Vec2::new(col_w, FOOTER_H),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let right_buttons_w = (FOOTER_H * 2.0) + 6.0;
                            let status_w = (ui.available_width() - right_buttons_w - 6.0).max(0.0);
                            ui.allocate_ui_with_layout(
                                Vec2::new(status_w, FOOTER_H),
                                egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                                |ui| {
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(&self.status)
                                                .size(13.0)
                                                .color(theme::SILVER),
                                        )
                                        .truncate(),
                                    );
                                },
                            );

                            if theme::kill_all_button(ui, self.running.len()).clicked() {
                                self.kill_all_running();
                            }

                            if theme::gear_button(ui).clicked() {
                                if self.configure.is_none() {
                                    self.configure = Some(ConfigureState::open(
                                        self.base_dir.clone(),
                                        self.data_dir.join("config.json"),
                                    ));
                                } else {
                                    ctx.send_viewport_cmd_to(
                                        ViewportId::from_hash_of("configure_games"),
                                        egui::ViewportCommand::Focus,
                                    );
                                }
                            }
                        },
                    );
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(theme::BANNER_BLACK))
            .show(ctx, |ui| {
                let avail = ui.available_size();
                let col_w = avail.x.min(WINDOW_WIDTH);
                let side_pad = ((avail.x - col_w) * 0.5).max(0.0);

                ui.spacing_mut().item_spacing = Vec2::ZERO;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    if side_pad > 0.0 {
                        ui.add_space(side_pad);
                    }
                    ui.allocate_ui_with_layout(
                        Vec2::new(col_w, avail.y),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            // Edge-to-edge banner within the 480px column with 12px top padding.
                            ui.add_space(TOP_PAD);
                            if let Some(tex) = &self.banner {
                                let w = col_w;
                                let h = (w / self.banner_aspect).round();
                                ui.image(egui::load::SizedTexture::new(tex.id(), Vec2::new(w, h)));
                            }

                            // Scrollable fallback if the WM ever caps height below all visible games.
                            egui::ScrollArea::vertical()
                                .auto_shrink([false, true])
                                .show(ui, |ui| {
                                    egui::Frame::none()
                                        .inner_margin(egui::Margin {
                                            left: MENU_PAD_H,
                                            right: MENU_PAD_H,
                                            top: MENU_PAD_V,
                                            bottom: 4.0,
                                        })
                                        .show(ui, |ui| {
                                            ui.spacing_mut().item_spacing.y = ROW_SPACING;

                                            let mut to_launch: Option<&GameDef> = None;
                                            let mut to_kill: Option<&str> = None;

                                            for g in GAMES {
                                                if !self.is_game_visible(g) {
                                                    continue;
                                                }
                                                if let Some(section) = g.section {
                                                    theme::section_heading(ui, section);
                                                }
                                                let is_running = self.running.contains_key(g.key);
                                                if is_running {
                                                    ui.allocate_ui_with_layout(
                                                        Vec2::new(ui.available_width(), BUTTON_H),
                                                        egui::Layout::left_to_right(
                                                            egui::Align::Center,
                                                        ),
                                                        |ui| {
                                                            ui.spacing_mut().item_spacing.x = 6.0;
                                                            let btn_w = (ui.available_width()
                                                                - BUTTON_H
                                                                - 6.0)
                                                                .max(60.0);
                                                            ui.allocate_ui(
                                                                Vec2::new(btn_w, BUTTON_H),
                                                                |ui| {
                                                                    theme::game_button(
                                                                        ui,
                                                                        &g.title.to_uppercase(),
                                                                        false,
                                                                    );
                                                                },
                                                            );
                                                            if theme::kill_game_button(ui, g.title)
                                                                .clicked()
                                                            {
                                                                to_kill = Some(g.key);
                                                            }
                                                        },
                                                    );
                                                } else if theme::game_button(
                                                    ui,
                                                    &g.title.to_uppercase(),
                                                    true,
                                                )
                                                .clicked()
                                                {
                                                    to_launch = Some(g);
                                                }
                                            }

                                            if let Some(g) = to_launch {
                                                self.launch_game(ctx, g);
                                            }
                                            if let Some(key) = to_kill {
                                                self.kill_game(key);
                                            }
                                        });
                                });
                        },
                    );
                });
            });
    }
}

fn load_banner(ctx: &egui::Context, data_dir: &Path) -> (Option<TextureHandle>, f32) {
    let custom_path = data_dir.join("banner.png");
    let bytes = fs::read(&custom_path).unwrap_or_else(|_| DEFAULT_BANNER.to_vec());
    let Ok(mut img) = image::load_from_memory(&bytes) else {
        return (None, 2280.0 / 318.0);
    };
    let max_side = (ctx.input(|i| i.max_texture_side) as u32).clamp(512, 2048);
    if img.width() > max_side || img.height() > max_side {
        img = img.resize(max_side, max_side, image::imageops::FilterType::Lanczos3);
    }
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let aspect = if h > 0 {
        w as f32 / h as f32
    } else {
        2280.0 / 318.0
    };
    let color_image = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
    let handle = ctx.load_texture("banner", color_image, TextureOptions::LINEAR);
    (Some(handle), aspect)
}

fn load_window_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(APP_ICON).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn banner_aspect_ratio(data_dir: &Path) -> f32 {
    let custom_path = data_dir.join("banner.png");
    let bytes = fs::read(&custom_path).unwrap_or_else(|_| DEFAULT_BANNER.to_vec());
    if let Ok(img) = image::load_from_memory(&bytes) {
        let (w, h) = (img.width(), img.height());
        if h > 0 {
            return w as f32 / h as f32;
        }
    }
    2280.0 / 318.0
}

fn main() -> eframe::Result<()> {
    // Prefer X11/XWayland when DISPLAY is available so programmatic window resizing
    // (when toggling games in settings) emits proper resize events in egui-winit 0.29.
    // Preserve WAYLAND_DISPLAY so launched games still receive it.
    if std::env::var_os("DISPLAY").is_some() {
        if let Some(wd) = std::env::var_os("WAYLAND_DISPLAY") {
            launch::preserve_wayland_display(wd);
            std::env::remove_var("WAYLAND_DISPLAY");
        }
    }

    let data_dir = paths::data_dir();
    paths::import_old(&data_dir);
    let initial_cfg = load_config(&data_dir.join("config.json")).unwrap_or_default();
    let initial_aspect = banner_aspect_ratio(&data_dir);
    let initial_h = exact_window_height(&initial_cfg, initial_aspect);

    let mut viewport = ViewportBuilder::default()
        .with_title("Half-Life Launcher")
        .with_inner_size([WINDOW_WIDTH, initial_h])
        .with_maximize_button(false)
        .with_resizable(false);
    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Half-Life Launcher",
        options,
        Box::new(|cc| Ok(Box::new(LauncherApp::new(cc)))),
    )
}

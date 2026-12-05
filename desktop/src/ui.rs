use std::f32::consts::{PI, TAU};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui::epaint::{Mesh, Vertex};
use eframe::egui::{
    self, Align, Align2, Color32, ColorImage, FontId, Frame, Layout, Margin, Pos2, Rect, RichText,
    Rounding, Sense, Shape, Stroke, TextureHandle, TextureOptions, Vec2, ViewportCommand,
};
use qrcode::QrCode;

use crate::i18n::{tr, Lang};
use crate::protocol::{AppMode, ClientCommand};
use crate::server::SharedCore;
use crate::updater::{self, AppConfig, UpdateState};
use crate::{set_window_visible, WindowHandle};

// Authentic League of Legends Hextech Palette
const BG_VOID: Color32 = Color32::from_rgb(1, 10, 19);          // #010A13
const BG_TOP_GRAD: Color32 = Color32::from_rgb(10, 22, 42);     // #0A162A
const BG_PANEL: Color32 = Color32::from_rgb(9, 20, 40);         // #091428
const BG_SURFACE: Color32 = Color32::from_rgb(15, 30, 52);      // #0F1E34
const GOLD_BRIGHT: Color32 = Color32::from_rgb(240, 230, 210);  // #F0E6D2
const GOLD_MID: Color32 = Color32::from_rgb(200, 170, 110);     // #C8AA6E
const GOLD_DEEP: Color32 = Color32::from_rgb(200, 155, 60);     // #C89B3C
const GOLD_BORDER: Color32 = Color32::from_rgb(120, 90, 40);    // #785A28
const CYAN_HEX: Color32 = Color32::from_rgb(10, 200, 185);      // #0AC8B9
const CRIMSON: Color32 = Color32::from_rgb(209, 54, 57);        // #D13639
const TEXT_MUTED: Color32 = Color32::from_rgb(160, 155, 140);   // #A09B8C

#[derive(Clone, Debug)]
pub struct LanInterface {
    pub name: String,
    pub ip: String,
}

pub struct SummonerQueueApp {
    core: Arc<SharedCore>,
    rt: Arc<tokio::runtime::Runtime>,
    interfaces: Vec<LanInterface>,
    selected_iface: usize,
    use_mdns_url: bool,
    port: u16,
    hwnd: Arc<Mutex<Option<WindowHandle>>>,
    is_visible: Arc<AtomicBool>,
    app_config: Arc<Mutex<AppConfig>>,
    update_state: Arc<Mutex<UpdateState>>,
    autostart_enabled: bool,
    show_settings: bool,
    qr_texture: Option<TextureHandle>,
    qr_cached_url: String,
    started_at: Instant,
    copied_until: Option<Instant>,
}

impl SummonerQueueApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        core: Arc<SharedCore>,
        rt: Arc<tokio::runtime::Runtime>,
        interfaces: Vec<LanInterface>,
        port: u16,
        hwnd: Arc<Mutex<Option<WindowHandle>>>,
        is_visible: Arc<AtomicBool>,
        app_config: Arc<Mutex<AppConfig>>,
        update_state: Arc<Mutex<UpdateState>>,
    ) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = Color32::TRANSPARENT;
        visuals.window_fill = BG_PANEL;
        visuals.widgets.noninteractive.bg_fill = BG_PANEL;
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, GOLD_BRIGHT);
        visuals.widgets.inactive.bg_fill = BG_SURFACE;
        visuals.widgets.inactive.weak_bg_fill = BG_SURFACE;
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, GOLD_BRIGHT);
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, GOLD_BORDER);
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(24, 46, 76);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.2, GOLD_BRIGHT);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, GOLD_MID);
        visuals.widgets.active.bg_fill = GOLD_BORDER;
        visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(10, 200, 185, 40);
        visuals.selection.stroke = Stroke::new(1.0, CYAN_HEX);
        cc.egui_ctx.set_visuals(visuals);

        Self {
            core,
            rt,
            interfaces,
            selected_iface: 0,
            use_mdns_url: false,
            port,
            hwnd,
            is_visible,
            app_config,
            update_state,
            autostart_enabled: updater::is_autostart_enabled(),
            show_settings: false,
            qr_texture: None,
            qr_cached_url: String::new(),
            started_at: Instant::now(),
            copied_until: None,
        }
    }

    fn active_ip(&self) -> &str {
        self.interfaces
            .get(self.selected_iface)
            .map(|i| i.ip.as_str())
            .unwrap_or("127.0.0.1")
    }

    fn current_url(&self, token: &str) -> String {
        let host = if self.use_mdns_url {
            "summonerqueue.local"
        } else {
            self.active_ip()
        };
        format!("http://{}:{}/?token={}", host, self.port, token)
    }

    fn hide_to_tray(&self, ctx: &egui::Context) {
        self.is_visible.store(false, Ordering::SeqCst);
        let handle = *self.hwnd.lock().unwrap();
        if handle.is_some() {
            set_window_visible(handle, false);
        } else {
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }
    }

    fn ensure_qr(&mut self, ctx: &egui::Context, url: &str) {
        if self.qr_cached_url == url && self.qr_texture.is_some() {
            return;
        }
        if let Ok(code) = QrCode::new(url.as_bytes()) {
            let width = code.width();
            let scale = 6usize;
            let border = 2usize;
            let total = (width + border * 2) * scale;
            let mut pixels = vec![GOLD_BRIGHT; total * total];

            for y in 0..width {
                for x in 0..width {
                    if code[(x, y)] == qrcode::Color::Dark {
                        for dy in 0..scale {
                            for dx in 0..scale {
                                let px = (x + border) * scale + dx;
                                let py = (y + border) * scale + dy;
                                pixels[py * total + px] = BG_VOID;
                            }
                        }
                    }
                }
            }

            let image = ColorImage {
                size: [total, total],
                pixels,
            };
            self.qr_texture = Some(ctx.load_texture("pairing_qr", image, TextureOptions::NEAREST));
            self.qr_cached_url = url.to_string();
        }
    }
}

impl eframe::App for SummonerQueueApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.hide_to_tray(ctx);
        }

        let visible = self.is_visible.load(Ordering::SeqCst);
        let focused = ctx.input(|i| i.focused);
        let repaint_ms = if visible && focused {
            33
        } else if visible {
            250
        } else {
            1000
        };
        ctx.request_repaint_after(Duration::from_millis(repaint_ms));

        let t = self.started_at.elapsed().as_secs_f32();
        let pulse = (t * 2.0).sin() * 0.5 + 0.5;

        let (state, token, connected_clients, bind_failed) = {
            let s = self.core.state.blocking_read().clone();
            let tok = self.core.token.blocking_read().clone();
            let c = self.core.connected_clients.load(Ordering::Relaxed);
            let bf = *self.core.server_bind_failed.blocking_read();
            (s, tok, c, bf)
        };

        let lang = self.app_config.lock().unwrap().language;
        let s = tr(lang);

        let url = self.current_url(&token);
        self.ensure_qr(ctx, &url);

        egui::CentralPanel::default()
            .frame(Frame::none().fill(Color32::TRANSPARENT))
            .show(ctx, |ui| {
                let full_rect = ui.max_rect();
                let painter = ui.painter();

                // 1. Chamfered Hextech Frame + Smooth Gradient + Floating Dust
                paint_hextech_shell(painter, full_rect, t);

                // 2. Draggable Hextech Titlebar
                let title_h = 44.0;
                let title_rect = Rect::from_min_size(
                    Pos2::new(full_rect.left() + 2.0, full_rect.top() + 2.0),
                    Vec2::new(full_rect.width() - 4.0, title_h),
                );
                let drag_rect = Rect::from_min_size(
                    title_rect.min,
                    Vec2::new(title_rect.width() - 108.0, title_rect.height()),
                );
                if ui
                    .interact(drag_rect, ui.id().with("hex_drag"), Sense::drag())
                    .drag_started()
                {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                }

                paint_sheen_divider(
                    painter,
                    full_rect.left() + 14.0,
                    full_rect.right() - 14.0,
                    title_rect.bottom(),
                    t,
                );

                paint_hextech_emblem(
                    painter,
                    Pos2::new(title_rect.left() + 26.0, title_rect.center().y),
                    11.0,
                    t,
                    pulse,
                );

                painter.text(
                    Pos2::new(title_rect.left() + 46.0, title_rect.center().y),
                    Align2::LEFT_CENTER,
                    "SUMMONERQUEUE",
                    FontId::proportional(14.0),
                    GOLD_BRIGHT,
                );
                painter.text(
                    Pos2::new(title_rect.left() + 178.0, title_rect.center().y + 0.5),
                    Align2::LEFT_CENTER,
                    concat!("v", env!("CARGO_PKG_VERSION")),
                    FontId::proportional(10.5),
                    GOLD_MID,
                );

                // Crisp Vector Titlebar Buttons: Gear (Settings), Minimize, Close
                let close_rect = Rect::from_center_size(
                    Pos2::new(title_rect.right() - 22.0, title_rect.center().y),
                    Vec2::new(26.0, 24.0),
                );
                let min_rect = Rect::from_center_size(
                    Pos2::new(title_rect.right() - 52.0, title_rect.center().y),
                    Vec2::new(26.0, 24.0),
                );
                let gear_rect = Rect::from_center_size(
                    Pos2::new(title_rect.right() - 84.0, title_rect.center().y),
                    Vec2::new(26.0, 24.0),
                );

                if paint_vector_gear_btn(ui, gear_rect, self.show_settings) {
                    self.show_settings = !self.show_settings;
                }
                if paint_vector_min_btn(ui, min_rect) || paint_vector_close_btn(ui, close_rect) {
                    self.hide_to_tray(ctx);
                }

                // 3. Main Content Area
                let content_rect = Rect::from_min_max(
                    Pos2::new(full_rect.left() + 18.0, title_rect.bottom() + 14.0),
                    Pos2::new(full_rect.right() - 18.0, full_rect.bottom() - 14.0),
                );

                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(content_rect), |ui| {
                    // Port conflict warning banner (if another instance already uses 7420)
                    if bind_failed {
                        Frame::none()
                            .fill(Color32::from_rgba_unmultiplied(209, 54, 57, 30))
                            .stroke(Stroke::new(1.0, CRIMSON))
                            .rounding(Rounding::same(4.0))
                            .inner_margin(Margin::symmetric(12.0, 8.0))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(RichText::new(s.port_in_use).size(11.5).color(GOLD_BRIGHT));
                            });
                        ui.add_space(10.0);
                    }

                    // Update Banner
                    let cur_upd = self.update_state.lock().unwrap().clone();
                    match cur_upd {
                        UpdateState::Available(upd) => {
                            Frame::none()
                                .fill(Color32::from_rgba_unmultiplied(10, 200, 185, 22))
                                .stroke(Stroke::new(1.0, CYAN_HEX))
                                .rounding(Rounding::same(4.0))
                                .inner_margin(Margin::symmetric(12.0, 7.0))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "{}: {}",
                                                s.update_available, upd.version
                                            ))
                                            .size(11.5)
                                            .color(CYAN_HEX)
                                            .strong(),
                                        );
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if let Some(dl_url) = upd.download_url.clone() {
                                                if ui
                                                    .add(
                                                        egui::Button::new(
                                                            RichText::new(s.update_now)
                                                                .size(11.0)
                                                                .strong()
                                                                .color(BG_VOID),
                                                        )
                                                        .fill(CYAN_HEX)
                                                        .rounding(Rounding::same(3.0)),
                                                    )
                                                    .clicked()
                                                {
                                                    let slot = self.update_state.clone();
                                                    let ver = upd.version.clone();
                                                    *slot.lock().unwrap() =
                                                        UpdateState::Downloading(ver);
                                                    self.rt.spawn(async move {
                                                        if let Err(err) =
                                                            updater::download_and_install(&dl_url)
                                                                .await
                                                        {
                                                            *slot.lock().unwrap() =
                                                                UpdateState::Error(err);
                                                        }
                                                    });
                                                }
                                            }
                                        });
                                    });
                                });
                            ui.add_space(10.0);
                        }
                        UpdateState::Downloading(_) => {
                            Frame::none()
                                .fill(BG_PANEL)
                                .stroke(Stroke::new(1.0, CYAN_HEX))
                                .rounding(Rounding::same(4.0))
                                .inner_margin(Margin::symmetric(12.0, 7.0))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(s.downloading_update)
                                            .size(11.5)
                                            .color(CYAN_HEX),
                                    );
                                });
                            ui.add_space(10.0);
                        }
                        UpdateState::Error(err) => {
                            Frame::none()
                                .fill(BG_PANEL)
                                .stroke(Stroke::new(1.0, CRIMSON))
                                .rounding(Rounding::same(4.0))
                                .inner_margin(Margin::symmetric(12.0, 7.0))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(RichText::new(err).size(11.0).color(CRIMSON));
                                });
                            ui.add_space(10.0);
                        }
                        UpdateState::Idle => {}
                    }

                    if self.show_settings {
                        // ================= SETTINGS VIEW =================
                        ui.horizontal(|ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(s.back).size(11.5).color(GOLD_MID),
                                    )
                                    .fill(BG_SURFACE)
                                    .stroke(Stroke::new(1.0, GOLD_BORDER))
                                    .rounding(Rounding::same(3.0)),
                                )
                                .clicked()
                            {
                                self.show_settings = false;
                            }
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(s.settings_title)
                                    .size(13.0)
                                    .color(GOLD_BRIGHT)
                                    .strong(),
                            );
                        });

                        ui.add_space(12.0);

                        egui::ScrollArea::vertical().show(ui, |ui| {
                            // Language & Network Card
                            Frame::none()
                                .fill(BG_PANEL)
                                .stroke(Stroke::new(1.0, GOLD_BORDER))
                                .rounding(Rounding::same(4.0))
                                .inner_margin(Margin::same(14.0))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());

                                    ui.label(RichText::new(s.language).size(11.5).color(GOLD_MID));
                                    ui.add_space(4.0);
                                    egui::ComboBox::from_id_salt("lang_select")
                                        .width(ui.available_width())
                                        .selected_text(
                                            RichText::new(lang.label())
                                                .size(12.0)
                                                .color(GOLD_BRIGHT),
                                        )
                                        .show_ui(ui, |ui| {
                                            for opt in Lang::ALL {
                                                if ui
                                                    .selectable_label(lang == opt, opt.label())
                                                    .clicked()
                                                {
                                                    let mut cfg = self.app_config.lock().unwrap();
                                                    cfg.language = opt;
                                                    updater::save_config(&cfg);
                                                }
                                            }
                                        });

                                    ui.add_space(12.0);
                                    ui.label(
                                        RichText::new(s.network_adapter).size(11.5).color(GOLD_MID),
                                    );
                                    ui.add_space(4.0);
                                    let current_label = if self.use_mdns_url {
                                        "summonerqueue.local (mDNS)".to_string()
                                    } else if let Some(iface) =
                                        self.interfaces.get(self.selected_iface)
                                    {
                                        format!("{} ({})", iface.ip, iface.name)
                                    } else {
                                        "127.0.0.1".to_string()
                                    };
                                    egui::ComboBox::from_id_salt("net_adapter_settings")
                                        .width(ui.available_width())
                                        .selected_text(
                                            RichText::new(current_label)
                                                .size(11.5)
                                                .color(GOLD_BRIGHT),
                                        )
                                        .show_ui(ui, |ui| {
                                            for (idx, iface) in self.interfaces.iter().enumerate() {
                                                let selected = !self.use_mdns_url
                                                    && self.selected_iface == idx;
                                                let text = format!("{}  ({})", iface.ip, iface.name);
                                                if ui.selectable_label(selected, text).clicked() {
                                                    self.use_mdns_url = false;
                                                    self.selected_iface = idx;
                                                }
                                            }
                                            if ui
                                                .selectable_label(
                                                    self.use_mdns_url,
                                                    "summonerqueue.local  (mDNS)",
                                                )
                                                .clicked()
                                            {
                                                self.use_mdns_url = true;
                                            }
                                        });

                                    ui.add_space(12.0);
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(format!("{}:", s.pin_label))
                                                .size(11.5)
                                                .color(GOLD_MID),
                                        );
                                        ui.label(
                                            RichText::new(&token)
                                                .monospace()
                                                .size(13.0)
                                                .color(CYAN_HEX)
                                                .strong(),
                                        );
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if ui
                                                .add(
                                                    egui::Button::new(
                                                        RichText::new(s.new_pin)
                                                            .size(11.0)
                                                            .color(GOLD_BRIGHT),
                                                    )
                                                    .fill(BG_SURFACE)
                                                    .stroke(Stroke::new(1.0, GOLD_BORDER))
                                                    .rounding(Rounding::same(3.0)),
                                                )
                                                .clicked()
                                            {
                                                let new_token = updater::generate_token();
                                                *self.core.token.blocking_write() =
                                                    new_token.clone();
                                                let mut cfg = self.app_config.lock().unwrap();
                                                cfg.pairing_token = new_token;
                                                updater::save_config(&cfg);
                                            }
                                        });
                                    });
                                });

                            ui.add_space(10.0);

                            // Behavior & System Card
                            Frame::none()
                                .fill(BG_PANEL)
                                .stroke(Stroke::new(1.0, GOLD_BORDER))
                                .rounding(Rounding::same(4.0))
                                .inner_margin(Margin::same(14.0))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());

                                    if ui
                                        .checkbox(
                                            &mut self.autostart_enabled,
                                            RichText::new(s.autostart)
                                                .size(12.0)
                                                .color(GOLD_BRIGHT),
                                        )
                                        .changed()
                                    {
                                        if !updater::set_autostart_enabled(self.autostart_enabled) {
                                            self.autostart_enabled = updater::is_autostart_enabled();
                                        }
                                    }

                                    ui.add_space(6.0);
                                    let mut auto_acc = state.auto_accept;
                                    if ui
                                        .checkbox(
                                            &mut auto_acc,
                                            RichText::new(s.auto_accept)
                                                .size(12.0)
                                                .color(GOLD_BRIGHT),
                                        )
                                        .changed()
                                    {
                                        let core = self.core.clone();
                                        self.rt.spawn(async move {
                                            core.handle_command(ClientCommand::SetAutoAccept {
                                                enabled: auto_acc,
                                            })
                                            .await;
                                        });
                                    }

                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        let mut auto_upd =
                                            self.app_config.lock().unwrap().auto_check_updates;
                                        if ui
                                            .checkbox(
                                                &mut auto_upd,
                                                RichText::new(s.auto_update)
                                                    .size(12.0)
                                                    .color(GOLD_BRIGHT),
                                            )
                                            .changed()
                                        {
                                            let mut cfg = self.app_config.lock().unwrap();
                                            cfg.auto_check_updates = auto_upd;
                                            updater::save_config(&cfg);
                                            if !auto_upd {
                                                *self.update_state.lock().unwrap() =
                                                    UpdateState::Idle;
                                            }
                                        }
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if ui.button(s.check_updates_now).clicked() {
                                                let slot = self.update_state.clone();
                                                self.rt.spawn(async move {
                                                    if let Some(info) =
                                                        updater::check_for_update().await
                                                    {
                                                        *slot.lock().unwrap() =
                                                            UpdateState::Available(info);
                                                    }
                                                });
                                            }
                                        });
                                    });
                                });

                            ui.add_space(10.0);

                            // Mode Card (Live vs Mock)
                            Frame::none()
                                .fill(BG_PANEL)
                                .stroke(Stroke::new(1.0, GOLD_BORDER))
                                .rounding(Rounding::same(4.0))
                                .inner_margin(Margin::same(14.0))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(RichText::new(s.mode_label).size(11.5).color(GOLD_MID));
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        let is_live = state.mode == AppMode::Live;
                                        if ui.selectable_label(is_live, s.live_mode).clicked()
                                            && !is_live
                                        {
                                            let core = self.core.clone();
                                            self.rt.spawn(async move {
                                                core.set_mode(AppMode::Live).await;
                                            });
                                        }
                                        if ui.selectable_label(!is_live, s.mock_mode).clicked()
                                            && is_live
                                        {
                                            let core = self.core.clone();
                                            self.rt.spawn(async move {
                                                core.set_mode(AppMode::Mock).await;
                                            });
                                        }
                                    });
                                });
                        });
                    } else {
                        // ================= CLEAN MAIN VIEW =================
                        Frame::none()
                            .fill(BG_PANEL)
                            .stroke(Stroke::new(1.0, GOLD_BORDER))
                            .rounding(Rounding::same(4.0))
                            .inner_margin(Margin::symmetric(14.0, 12.0))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    let (dot_r, _) =
                                        ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                                    let dot_col =
                                        if state.lcu_connected { CYAN_HEX } else { GOLD_DEEP };
                                    ui.painter().circle_stroke(
                                        dot_r.center(),
                                        5.5 + pulse * 1.8,
                                        Stroke::new(
                                            1.0,
                                            Color32::from_rgba_unmultiplied(
                                                dot_col.r(),
                                                dot_col.g(),
                                                dot_col.b(),
                                                (140.0 * (1.0 - pulse * 0.6)) as u8,
                                            ),
                                        ),
                                    );
                                    ui.painter().circle_filled(dot_r.center(), 3.8, dot_col);

                                    ui.vertical(|ui| {
                                        if let Some(ref sum) = state.summoner {
                                            ui.label(
                                                RichText::new(format!(
                                                    "{}#{}",
                                                    sum.display_name, sum.tag_line
                                                ))
                                                .size(14.5)
                                                .color(GOLD_BRIGHT)
                                                .strong(),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "{}  •  {:?}",
                                                    s.league_connected, state.phase
                                                ))
                                                .size(11.0)
                                                .color(CYAN_HEX),
                                            );
                                        } else {
                                            ui.label(
                                                RichText::new(s.waiting_for_lol)
                                                    .size(13.5)
                                                    .color(GOLD_BRIGHT)
                                                    .strong(),
                                            );
                                            ui.label(
                                                RichText::new(s.waiting_sub)
                                                    .size(10.5)
                                                    .color(TEXT_MUTED),
                                            );
                                        }
                                    });
                                });

                                ui.add_space(8.0);
                                ui.separator();
                                ui.add_space(4.0);

                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "{}: {connected_clients}",
                                            s.phones_connected
                                        ))
                                        .size(11.5)
                                        .color(if connected_clients > 0 {
                                            CYAN_HEX
                                        } else {
                                            TEXT_MUTED
                                        }),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        let badge = if state.mode == AppMode::Mock {
                                            "MOCK"
                                        } else {
                                            "LIVE"
                                        };
                                        let col = if state.mode == AppMode::Mock {
                                            CYAN_HEX
                                        } else {
                                            GOLD_MID
                                        };
                                        ui.label(
                                            RichText::new(format!("PIN: {token}  •  {badge}"))
                                                .monospace()
                                                .size(11.0)
                                                .color(col),
                                        );
                                    });
                                });
                            });

                        ui.add_space(14.0);

                        // Clean QR Code Pedestal Card
                        Frame::none()
                            .fill(BG_PANEL)
                            .stroke(Stroke::new(1.0, GOLD_BORDER))
                            .rounding(Rounding::same(4.0))
                            .inner_margin(Margin::same(16.0))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.vertical_centered(|ui| {
                                    ui.label(
                                        RichText::new(s.pair_title)
                                            .size(11.5)
                                            .color(GOLD_MID)
                                            .strong(),
                                    );
                                    ui.add_space(12.0);

                                    if let Some(ref tex) = self.qr_texture {
                                        let qr_size = Vec2::splat(214.0);
                                        let (qr_rect, _) =
                                            ui.allocate_exact_size(qr_size, Sense::hover());
                                        let frame_rect = qr_rect.expand(6.0);
                                        ui.painter().rect_filled(
                                            frame_rect,
                                            Rounding::same(2.0),
                                            BG_VOID,
                                        );
                                        ui.painter().rect_stroke(
                                            frame_rect,
                                            Rounding::same(2.0),
                                            Stroke::new(1.0, GOLD_BORDER),
                                        );
                                        paint_corner_brackets(
                                            ui.painter(),
                                            frame_rect.expand(2.0),
                                            13.0,
                                            Stroke::new(1.8, GOLD_MID),
                                        );
                                        ui.painter().image(
                                            tex.id(),
                                            qr_rect,
                                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                            Color32::WHITE,
                                        );
                                    }

                                    ui.add_space(14.0);
                                    ui.label(
                                        RichText::new(&url)
                                            .monospace()
                                            .size(11.0)
                                            .color(CYAN_HEX),
                                    );

                                    ui.add_space(10.0);
                                    let copied = self
                                        .copied_until
                                        .map(|u| Instant::now() < u)
                                        .unwrap_or(false);
                                    let txt = if copied { s.copied } else { s.copy_url };
                                    if ui
                                        .add_sized(
                                            Vec2::new(180.0, 30.0),
                                            egui::Button::new(
                                                RichText::new(txt).size(12.0).color(GOLD_BRIGHT),
                                            )
                                            .fill(BG_SURFACE)
                                            .stroke(Stroke::new(1.0, GOLD_BORDER))
                                            .rounding(Rounding::same(3.0)),
                                        )
                                        .clicked()
                                    {
                                        ui.ctx().copy_text(url.clone());
                                        self.copied_until =
                                            Some(Instant::now() + Duration::from_secs(2));
                                    }
                                });
                            });

                        // Compact Mock Controls (only when Mock Mode is active)
                        if state.mode == AppMode::Mock {
                            ui.add_space(10.0);
                            Frame::none()
                                .fill(BG_PANEL)
                                .stroke(Stroke::new(1.0, CYAN_HEX))
                                .rounding(Rounding::same(4.0))
                                .inner_margin(Margin::symmetric(12.0, 8.0))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(s.mock_controls)
                                                .size(11.5)
                                                .color(CYAN_HEX)
                                                .strong(),
                                        );
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if ui.button(s.reset).clicked() {
                                                let core = self.core.clone();
                                                self.rt.spawn(async move {
                                                    core.handle_command(ClientCommand::MockReset)
                                                        .await;
                                                });
                                            }
                                            if ui.button(s.next_phase).clicked() {
                                                let core = self.core.clone();
                                                self.rt.spawn(async move {
                                                    core.handle_command(ClientCommand::MockAdvance)
                                                        .await;
                                                });
                                            }
                                        });
                                    });
                                });
                        }
                    }

                    // Footer
                    ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                        ui.label(RichText::new(s.footer_tray).size(10.5).color(TEXT_MUTED));
                    });
                });
            });
    }
}

fn chamfered_polygon(rect: Rect, cut: f32) -> Vec<Pos2> {
    vec![
        Pos2::new(rect.left() + cut, rect.top()),
        Pos2::new(rect.right() - cut, rect.top()),
        Pos2::new(rect.right(), rect.top() + cut),
        Pos2::new(rect.right(), rect.bottom() - cut),
        Pos2::new(rect.right() - cut, rect.bottom()),
        Pos2::new(rect.left() + cut, rect.bottom()),
        Pos2::new(rect.left(), rect.bottom() - cut),
        Pos2::new(rect.left(), rect.top() + cut),
    ]
}

fn paint_hextech_shell(painter: &egui::Painter, rect: Rect, t: f32) {
    let cut = 12.0;
    let outer_pts = chamfered_polygon(rect.shrink(1.0), cut);

    painter.add(Shape::convex_polygon(
        outer_pts.clone(),
        BG_VOID,
        Stroke::NONE,
    ));

    let inner = rect.shrink(2.0);
    let mut mesh = Mesh::default();
    let tl = Pos2::new(inner.left() + cut, inner.top());
    let tr = Pos2::new(inner.right() - cut, inner.top());
    let bl = Pos2::new(inner.left() + cut, inner.bottom());
    let br = Pos2::new(inner.right() - cut, inner.bottom());
    let uv = Pos2::ZERO;
    mesh.vertices.push(Vertex { pos: tl, uv, color: BG_TOP_GRAD });
    mesh.vertices.push(Vertex { pos: tr, uv, color: BG_TOP_GRAD });
    mesh.vertices.push(Vertex { pos: br, uv, color: BG_VOID });
    mesh.vertices.push(Vertex { pos: bl, uv, color: BG_VOID });
    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    painter.add(Shape::mesh(mesh));

    for i in 0..14 {
        let seed = i as f32 * 1.618_034;
        let speed = 0.045 + (i % 4) as f32 * 0.015;
        let progress = (t * speed + seed) % 1.0;
        let side = if i % 2 == 0 {
            rect.left() + 8.0 + ((seed * 17.3).sin() * 0.5 + 0.5) * 14.0
        } else {
            rect.right() - 8.0 - ((seed * 13.7).sin() * 0.5 + 0.5) * 14.0
        };
        let x = side + (t * 0.8 + seed * 4.0).sin() * 3.0;
        let y = rect.bottom() - 20.0 - progress * (rect.height() - 80.0);
        let fade = (progress * PI).sin();
        let alpha = (fade * 75.0) as u8;
        let col = if i % 3 == 0 {
            Color32::from_rgba_unmultiplied(10, 200, 185, alpha)
        } else {
            Color32::from_rgba_unmultiplied(200, 170, 110, alpha)
        };
        let r = if i % 4 == 0 { 1.8 } else { 1.2 };
        painter.circle_filled(Pos2::new(x, y), r, col);
    }

    painter.add(Shape::closed_line(outer_pts, Stroke::new(1.5, GOLD_BORDER)));
    let inner_pts = chamfered_polygon(rect.shrink(4.5), cut - 2.0);
    painter.add(Shape::closed_line(
        inner_pts,
        Stroke::new(0.7, Color32::from_rgba_unmultiplied(200, 170, 110, 55)),
    ));
}

fn paint_sheen_divider(painter: &egui::Painter, x0: f32, x1: f32, y: f32, t: f32) {
    painter.line_segment(
        [Pos2::new(x0, y), Pos2::new(x1, y)],
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(120, 90, 40, 160)),
    );
    let cycle = (t * 0.22) % 1.0;
    if cycle < 0.45 {
        let p = cycle / 0.45;
        let ease = p * p * (3.0 - 2.0 * p);
        let cx = x0 + (x1 - x0) * ease;
        let half_w = 48.0;
        let a = (p * PI).sin();
        painter.line_segment(
            [Pos2::new((cx - half_w).max(x0), y), Pos2::new((cx + half_w).min(x1), y)],
            Stroke::new(
                1.6,
                Color32::from_rgba_unmultiplied(240, 230, 210, (a * 165.0) as u8),
            ),
        );
        painter.line_segment(
            [Pos2::new((cx - 14.0).max(x0), y), Pos2::new((cx + 14.0).min(x1), y)],
            Stroke::new(
                2.0,
                Color32::from_rgba_unmultiplied(10, 200, 185, (a * 180.0) as u8),
            ),
        );
    }
}

fn paint_hextech_emblem(painter: &egui::Painter, center: Pos2, radius: f32, t: f32, pulse: f32) {
    let mut hex = Vec::with_capacity(6);
    for i in 0..6 {
        let a = (i as f32) * TAU / 6.0 - PI / 2.0;
        hex.push(Pos2::new(center.x + radius * a.cos(), center.y + radius * a.sin()));
    }
    painter.add(Shape::convex_polygon(hex, BG_VOID, Stroke::new(1.4, GOLD_MID)));

    let rot = t * 0.55;
    let r = radius * 0.52;
    let mut gem = Vec::with_capacity(4);
    for i in 0..4 {
        let a = rot + (i as f32) * PI / 2.0;
        gem.push(Pos2::new(center.x + r * a.cos(), center.y + r * a.sin()));
    }
    painter.add(Shape::convex_polygon(
        gem,
        Color32::from_rgba_unmultiplied(10, 200, 185, (150.0 + pulse * 90.0) as u8),
        Stroke::new(0.8, GOLD_BRIGHT),
    ));
}

fn paint_corner_brackets(painter: &egui::Painter, rect: Rect, len: f32, stroke: Stroke) {
    let tl = rect.left_top();
    let tr = rect.right_top();
    let bl = rect.left_bottom();
    let br = rect.right_bottom();

    painter.line_segment([tl, tl + Vec2::new(len, 0.0)], stroke);
    painter.line_segment([tl, tl + Vec2::new(0.0, len)], stroke);
    painter.line_segment([tr, tr + Vec2::new(-len, 0.0)], stroke);
    painter.line_segment([tr, tr + Vec2::new(0.0, len)], stroke);
    painter.line_segment([bl, bl + Vec2::new(len, 0.0)], stroke);
    painter.line_segment([bl, bl + Vec2::new(0.0, -len)], stroke);
    painter.line_segment([br, br + Vec2::new(-len, 0.0)], stroke);
    painter.line_segment([br, br + Vec2::new(0.0, -len)], stroke);
}

fn paint_vector_gear_btn(ui: &mut egui::Ui, rect: Rect, active: bool) -> bool {
    let resp = ui.interact(rect, ui.id().with("btn_gear"), Sense::click());
    if active || resp.hovered() {
        ui.painter().rect_filled(
            rect,
            Rounding::same(3.0),
            if active {
                Color32::from_rgba_unmultiplied(10, 200, 185, 40)
            } else {
                Color32::from_rgba_unmultiplied(200, 170, 110, 40)
            },
        );
    }
    let col = if active {
        CYAN_HEX
    } else if resp.hovered() {
        GOLD_BRIGHT
    } else {
        GOLD_MID
    };
    let c = rect.center();
    ui.painter().circle_stroke(c, 4.0, Stroke::new(1.5, col));
    for i in 0..8 {
        let a = (i as f32) * TAU / 8.0;
        let p0 = Pos2::new(c.x + a.cos() * 4.5, c.y + a.sin() * 4.5);
        let p1 = Pos2::new(c.x + a.cos() * 6.8, c.y + a.sin() * 6.8);
        ui.painter().line_segment([p0, p1], Stroke::new(1.5, col));
    }
    resp.clicked()
}

fn paint_vector_min_btn(ui: &mut egui::Ui, rect: Rect) -> bool {
    let resp = ui.interact(rect, ui.id().with("btn_min"), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(
            rect,
            Rounding::same(3.0),
            Color32::from_rgba_unmultiplied(200, 170, 110, 40),
        );
    }
    let col = if resp.hovered() { GOLD_BRIGHT } else { TEXT_MUTED };
    let c = rect.center();
    ui.painter().line_segment(
        [Pos2::new(c.x - 5.0, c.y + 2.0), Pos2::new(c.x + 5.0, c.y + 2.0)],
        Stroke::new(1.5, col),
    );
    resp.clicked()
}

fn paint_vector_close_btn(ui: &mut egui::Ui, rect: Rect) -> bool {
    let resp = ui.interact(rect, ui.id().with("btn_close"), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(
            rect,
            Rounding::same(3.0),
            Color32::from_rgba_unmultiplied(CRIMSON.r(), CRIMSON.g(), CRIMSON.b(), 185),
        );
    }
    let col = if resp.hovered() { GOLD_BRIGHT } else { TEXT_MUTED };
    let c = rect.center();
    let d = 4.5;
    ui.painter().line_segment(
        [Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)],
        Stroke::new(1.5, col),
    );
    ui.painter().line_segment(
        [Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)],
        Stroke::new(1.5, col),
    );
    resp.clicked()
}

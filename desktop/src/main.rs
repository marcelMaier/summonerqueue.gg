#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod i18n;
mod lcu;
mod mock;
mod protocol;
mod server;
mod ui;
mod updater;

use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use eframe::egui;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

use crate::i18n::tr;
use crate::lcu::LcuClient;
use crate::protocol::{AppMode, AppState, ServerMessage};
use crate::server::{run_server, start_mdns, SharedCore};
use crate::ui::{LanInterface, SummonerQueueApp};

const SERVER_PORT: u16 = 7420;

#[cfg(windows)]
#[derive(Clone, Copy)]
pub struct WindowHandle(pub isize);

#[cfg(not(windows))]
#[derive(Clone, Copy)]
pub struct WindowHandle(pub isize);

#[cfg(windows)]
pub fn set_window_visible(handle: Option<WindowHandle>, visible: bool) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        SetForegroundWindow, ShowWindow, SW_HIDE, SW_RESTORE, SW_SHOW,
    };
    if let Some(WindowHandle(raw)) = handle {
        let hwnd = HWND(raw as *mut core::ffi::c_void);
        unsafe {
            if visible {
                let _ = ShowWindow(hwnd, SW_SHOW);
                let _ = ShowWindow(hwnd, SW_RESTORE);
                let _ = SetForegroundWindow(hwnd);
            } else {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
        }
    }
}

#[cfg(not(windows))]
pub fn set_window_visible(_handle: Option<WindowHandle>, _visible: bool) {}

fn detect_lan_interfaces() -> Vec<LanInterface> {
    let mut scored: Vec<(i32, LanInterface)> = Vec::new();

    if let Ok(ifaces) = local_ip_address::list_afinet_netifas() {
        for (name, ip) in ifaces {
            let IpAddr::V4(v4) = ip else { continue };
            let octets = v4.octets();
            if v4.is_loopback() || (octets[0] == 169 && octets[1] == 254) {
                continue;
            }

            let lower = name.to_lowercase();
            let mut score: i32 = 0;

            // Prefer standard RFC1918 private LAN ranges
            if octets[0] == 192 && octets[1] == 168 {
                score += 120;
            } else if octets[0] == 10 {
                score += 90;
            } else if octets[0] == 172 && (16..=31).contains(&octets[1]) {
                score += 80;
            } else {
                score -= 80;
            }

            // Penalize known VPN / virtual adapter IP ranges (Radmin 26.x, Hamachi 25.x, Tailscale 100.64+)
            if octets[0] == 26 || octets[0] == 25 || (octets[0] == 100 && (64..=127).contains(&octets[1])) {
                score -= 220;
            }

            // Bonus for Wi-Fi / Ethernet adapters
            if lower.contains("wi-fi")
                || lower.contains("wifi")
                || lower.contains("wlan")
                || lower.contains("ethernet")
                || lower.contains("lan")
            {
                score += 35;
            }

            // Heavy penalty for virtual / VPN adapters
            for bad in [
                "radmin",
                "hamachi",
                "zerotier",
                "tailscale",
                "vethernet",
                "wsl",
                "hyper-v",
                "docker",
                "vmware",
                "virtualbox",
                "vbox",
                "vpn",
                "wireguard",
                "nord",
                "proton",
                "tap",
                "tun",
                "bluetooth",
            ] {
                if lower.contains(bad) {
                    score -= 250;
                }
            }

            scored.push((
                score,
                LanInterface {
                    name,
                    ip: v4.to_string(),
                },
            ));
        }
    }

    scored.sort_by(|a, b| b.0.cmp(&a.0));
    let mut list: Vec<LanInterface> = scored.into_iter().map(|(_, iface)| iface).collect();
    if list.is_empty() {
        list.push(LanInterface {
            name: "Lokal".into(),
            ip: "127.0.0.1".into(),
        });
    }
    list
}

fn build_tray_icon_rgba() -> (Vec<u8>, u32, u32) {
    let size = 32u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let cx = 15.5f32;
    let cy = 15.5f32;

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            let manhattan_hex = dx.abs().max(dx.abs() * 0.5 + dy.abs() * 0.866);
            let idx = ((y * size + x) * 4) as usize;

            if manhattan_hex <= 14.0 {
                if manhattan_hex >= 11.4 {
                    // Hextech Gold border
                    rgba[idx..idx + 4].copy_from_slice(&[200, 170, 110, 255]);
                } else if dist <= 5.2 {
                    // Glowing Hextech Cyan core
                    rgba[idx..idx + 4].copy_from_slice(&[10, 200, 185, 255]);
                } else {
                    // Deep Midnight Navy fill
                    rgba[idx..idx + 4].copy_from_slice(&[9, 20, 40, 255]);
                }
            }
        }
    }
    (rgba, size, size)
}

fn main() -> eframe::Result<()> {
    tracing_subscriber::fmt::init();
    updater::cleanup_old_binary();

    let cfg_initial = updater::load_config();
    let tray_strings = tr(cfg_initial.language);
    let token = cfg_initial.pairing_token.clone();
    let app_config = Arc::new(Mutex::new(cfg_initial));
    let core = SharedCore::new(token);
    let interfaces = detect_lan_interfaces();
    let primary_ip = interfaces[0].ip.clone();

    // Keep mDNS daemon alive for the lifetime of the app
    let _mdns = start_mdns(SERVER_PORT, &primary_ip);

    // Setup System Tray with Left-Click Toggle & Right-Click Menu
    let tray_menu = Menu::new();
    let toggle_item = MenuItem::new(tray_strings.tray_toggle, true, None);
    let quit_item = MenuItem::new(tray_strings.tray_quit, true, None);
    let toggle_id = toggle_item.id().clone();
    let quit_id = quit_item.id().clone();
    let _ = tray_menu.append(&toggle_item);
    let _ = tray_menu.append(&quit_item);

    let (icon_rgba, icon_w, icon_h) = build_tray_icon_rgba();
    let tray_icon_img =
        tray_icon::Icon::from_rgba(icon_rgba, icon_w, icon_h).expect("Tray icon failed");

    let _tray = TrayIconBuilder::new()
        .with_menu(Box::new(tray_menu))
        .with_tooltip("SummonerQueue — Klick zum Öffnen/Ausblenden")
        .with_icon(tray_icon_img)
        .with_menu_on_left_click(false)
        .build()
        .ok();

    let hwnd_store: Arc<Mutex<Option<WindowHandle>>> = Arc::new(Mutex::new(None));
    let is_visible = Arc::new(AtomicBool::new(true));

    // Left-click on tray icon toggles window visibility
    {
        let hwnd_c = hwnd_store.clone();
        let vis_c = is_visible.clone();
        TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let next = !vis_c.load(Ordering::SeqCst);
                vis_c.store(next, Ordering::SeqCst);
                let handle = *hwnd_c.lock().unwrap();
                set_window_visible(handle, next);
            }
        }));
    }

    // Right-click menu actions
    {
        let hwnd_c = hwnd_store.clone();
        let vis_c = is_visible.clone();
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            if event.id == toggle_id {
                let next = !vis_c.load(Ordering::SeqCst);
                vis_c.store(next, Ordering::SeqCst);
                let handle = *hwnd_c.lock().unwrap();
                set_window_visible(handle, next);
            } else if event.id == quit_id {
                std::process::exit(0);
            }
        }));
    }

    let rt = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("Tokio Runtime konnte nicht gestartet werden"),
    );

    // Spawn HTTP/WebSocket server
    {
        let server_core = core.clone();
        rt.spawn(async move {
            run_server(server_core, SERVER_PORT).await;
        });
    }

    // Spawn background LCU watcher & Mock ticker
    {
        let bg_core = core.clone();
        rt.spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(850));
            loop {
                interval.tick().await;
                let mode = *bg_core.mode.read().await;
                match mode {
                    AppMode::Mock => {
                        let mut mock = bg_core.mock.write().await;
                        if mock.tick() {
                            let st = mock.state.clone();
                            *bg_core.state.write().await = st.clone();
                            let _ = bg_core.tx.send(ServerMessage::StateSync { state: st });
                        }
                    }
                    AppMode::Live => {
                        let auto = *bg_core.auto_accept.read().await;
                        let current_lcu = bg_core.lcu.read().await.clone();
                        let client = match current_lcu {
                            Some(c) => Some(c),
                            None => {
                                let discovered = LcuClient::discover();
                                if let Some(ref c) = discovered {
                                    *bg_core.lcu.write().await = Some(c.clone());
                                }
                                discovered
                            }
                        };

                        if let Some(c) = client {
                            if let Some(new_state) = c.fetch_state(auto).await {
                                let prev_json =
                                    serde_json::to_string(&*bg_core.state.read().await).ok();
                                let next_json = serde_json::to_string(&new_state).ok();
                                if prev_json != next_json {
                                    *bg_core.state.write().await = new_state.clone();
                                    let _ = bg_core
                                        .tx
                                        .send(ServerMessage::StateSync { state: new_state });
                                }
                            } else {
                                *bg_core.lcu.write().await = None;
                                let disconnected = AppState {
                                    mode: AppMode::Live,
                                    auto_accept: auto,
                                    ..AppState::default()
                                };
                                *bg_core.state.write().await = disconnected.clone();
                                let _ = bg_core.tx.send(ServerMessage::StateSync {
                                    state: disconnected,
                                });
                            }
                        }
                    }
                }
            }
        });
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([432.0, 620.0])
            .with_min_inner_size([410.0, 580.0])
            .with_decorations(false)
            .with_transparent(true)
            .with_taskbar(false)
            .with_title("SummonerQueue"),
        ..Default::default()
    };

    let hwnd_for_ui = hwnd_store.clone();
    let vis_for_ui = is_visible.clone();
    let update_state: Arc<Mutex<updater::UpdateState>> =
        Arc::new(Mutex::new(updater::UpdateState::Idle));

    // Check GitHub Releases once in the background (only if enabled in config)
    if app_config.lock().unwrap().auto_check_updates {
        let update_slot = update_state.clone();
        rt.spawn(async move {
            if let Some(info) = updater::check_for_update().await {
                *update_slot.lock().unwrap() = updater::UpdateState::Available(info);
            }
        });
    }

    let cfg_for_ui = app_config.clone();

    eframe::run_native(
        "SummonerQueue",
        options,
        Box::new(move |cc| {
            if let Ok(wh) = cc.window_handle() {
                if let RawWindowHandle::Win32(win32) = wh.as_raw() {
                    *hwnd_store.lock().unwrap() = Some(WindowHandle(win32.hwnd.get()));
                }
            }
            Ok(Box::new(SummonerQueueApp::new(
                cc,
                core,
                rt,
                interfaces,
                SERVER_PORT,
                hwnd_for_ui,
                vis_for_ui,
                cfg_for_ui,
                update_state,
            )))
        }),
    )
}

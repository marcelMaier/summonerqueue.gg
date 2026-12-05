use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Query, State,
    },
    http::{header, StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use futures_util::{SinkExt, StreamExt};
use mdns_sd::{ServiceDaemon, ServiceInfo};
use rust_embed::RustEmbed;
use tokio::sync::{broadcast, RwLock};
use tower_http::cors::CorsLayer;

use crate::lcu::LcuClient;
use crate::mock::MockEngine;
use crate::protocol::{AppMode, AppState, ClientCommand, ServerMessage};

#[derive(RustEmbed)]
#[folder = "../mobile/dist/"]
struct MobileAssets;

pub struct SharedCore {
    pub state: RwLock<AppState>,
    pub mode: RwLock<AppMode>,
    pub auto_accept: RwLock<bool>,
    pub token: RwLock<String>,
    pub server_bind_failed: RwLock<bool>,
    pub connected_clients: AtomicUsize,
    pub tx: broadcast::Sender<ServerMessage>,
    pub mock: RwLock<MockEngine>,
    pub lcu: RwLock<Option<LcuClient>>,
}

impl SharedCore {
    pub fn new(token: String) -> Arc<Self> {
        let (tx, _) = broadcast::channel(64);
        Arc::new(Self {
            state: RwLock::new(AppState::default()),
            mode: RwLock::new(AppMode::Live),
            auto_accept: RwLock::new(false),
            token: RwLock::new(token),
            server_bind_failed: RwLock::new(false),
            connected_clients: AtomicUsize::new(0),
            tx,
            mock: RwLock::new(MockEngine::new(false)),
            lcu: RwLock::new(None),
        })
    }

    pub async fn set_mode(&self, new_mode: AppMode) {
        *self.mode.write().await = new_mode;
        match new_mode {
            AppMode::Mock => {
                let auto = *self.auto_accept.read().await;
                let mut mock = self.mock.write().await;
                mock.state.auto_accept = auto;
                let st = mock.state.clone();
                *self.state.write().await = st.clone();
                let _ = self.tx.send(ServerMessage::StateSync { state: st });
            }
            AppMode::Live => {
                let st = AppState {
                    mode: AppMode::Live,
                    auto_accept: *self.auto_accept.read().await,
                    ..AppState::default()
                };
                *self.state.write().await = st.clone();
                let _ = self.tx.send(ServerMessage::StateSync { state: st });
            }
        }
    }

    pub async fn handle_command(&self, cmd: ClientCommand) {
        if let ClientCommand::SetAutoAccept { enabled } = cmd {
            *self.auto_accept.write().await = enabled;
        }

        let mode = *self.mode.read().await;
        match mode {
            AppMode::Mock => {
                let toast = {
                    let mut mock = self.mock.write().await;
                    let t = mock.execute(&cmd);
                    let st = mock.state.clone();
                    *self.state.write().await = st.clone();
                    let _ = self.tx.send(ServerMessage::StateSync { state: st });
                    t
                };
                if let Some(msg) = toast {
                    let _ = self.tx.send(ServerMessage::Toast {
                        level: "info".into(),
                        message: msg,
                    });
                }
            }
            AppMode::Live => {
                let lcu_opt = self.lcu.read().await.clone();
                if let Some(lcu) = lcu_opt {
                    match lcu.execute(&cmd).await {
                        Ok(Some(msg)) => {
                            let _ = self.tx.send(ServerMessage::Toast {
                                level: "success".into(),
                                message: msg,
                            });
                        }
                        Ok(None) => {}
                        Err(err) => {
                            let _ = self.tx.send(ServerMessage::Toast {
                                level: "error".into(),
                                message: err,
                            });
                        }
                    }
                    let auto = *self.auto_accept.read().await;
                    if let Some(st) = lcu.fetch_state(auto).await {
                        *self.state.write().await = st.clone();
                        let _ = self.tx.send(ServerMessage::StateSync { state: st });
                    }
                } else {
                    let _ = self.tx.send(ServerMessage::Toast {
                        level: "error".into(),
                        message: "League Client nicht verbunden".into(),
                    });
                }
            }
        }
    }
}

pub fn start_mdns(port: u16, local_ip: &str) -> Option<ServiceDaemon> {
    let mdns = ServiceDaemon::new().ok()?;
    let service_type = "_http._tcp.local.";
    let instance_name = "SummonerQueue";
    let host_name = "summonerqueue.local.";
    let properties = [("path", "/")];
    let info = ServiceInfo::new(
        service_type,
        instance_name,
        host_name,
        local_ip,
        port,
        &properties[..],
    )
    .ok()?
    .enable_addr_auto();
    mdns.register(info).ok()?;
    Some(mdns)
}

pub async fn run_server(core: Arc<SharedCore>, port: u16) {
    let app = Router::new()
        .route("/ws", get(ws_handler))
        .route("/api/health", get(|| async { "ok" }))
        .fallback(static_handler)
        .layer(CorsLayer::permissive())
        .with_state(core.clone());

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("SummonerQueue Server läuft auf http://{addr}");
    match tokio::net::TcpListener::bind(addr).await {
        Ok(listener) => {
            let _ = axum::serve(listener, app).await;
        }
        Err(err) => {
            tracing::error!("Port {port} bind failed: {err}");
            *core.server_bind_failed.write().await = true;
        }
    }
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    Query(params): Query<HashMap<String, String>>,
    State(core): State<Arc<SharedCore>>,
) -> Response {
    let expected = core.token.read().await.clone();
    let provided = params.get("token").cloned().unwrap_or_default();
    if provided != expected {
        return (StatusCode::UNAUTHORIZED, "Ungültiger Pairing-Token").into_response();
    }
    ws.on_upgrade(move |socket| handle_socket(socket, core))
}

async fn handle_socket(socket: WebSocket, core: Arc<SharedCore>) {
    core.connected_clients.fetch_add(1, Ordering::Relaxed);
    let (mut sender, mut receiver) = socket.split();
    let mut rx = core.tx.subscribe();

    // Initial state sync
    let initial = core.state.read().await.clone();
    if let Ok(json) = serde_json::to_string(&ServerMessage::StateSync { state: initial }) {
        let _ = sender.send(Message::Text(json.into())).await;
    }

    let send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if let Ok(json) = serde_json::to_string(&msg) {
                if sender.send(Message::Text(json.into())).await.is_err() {
                    break;
                }
            }
        }
    });

    while let Some(Ok(msg)) = receiver.next().await {
        if let Message::Text(text) = msg {
            if let Ok(cmd) = serde_json::from_str::<ClientCommand>(text.as_str()) {
                core.handle_command(cmd).await;
            }
        }
    }

    send_task.abort();
    core.connected_clients.fetch_sub(1, Ordering::Relaxed);
}

async fn static_handler(uri: Uri) -> impl IntoResponse {
    let path = uri.path().trim_start_matches('/');
    let file_path = if path.is_empty() { "index.html" } else { path };

    if let Some(content) = MobileAssets::get(file_path) {
        let mime = mime_guess::from_path(file_path).first_or_octet_stream();
        return (
            [(header::CONTENT_TYPE, mime.as_ref().to_string())],
            content.data.into_owned(),
        )
            .into_response();
    }

    if let Some(index) = MobileAssets::get("index.html") {
        return (
            [(header::CONTENT_TYPE, "text/html; charset=utf-8".to_string())],
            index.data.into_owned(),
        )
            .into_response();
    }

    (
        StatusCode::NOT_FOUND,
        "Mobile-PWA nicht gefunden. Bitte zuerst `cd mobile && npm run build` ausführen.",
    )
        .into_response()
}

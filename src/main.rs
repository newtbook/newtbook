use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use tracing::{info, warn};
use newtbook::config::ConfigManager;
use newtbook::server::{app_router, AppState};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    info!("Starting Newtbook core service...");

    let config_manager = Arc::new(ConfigManager::new(None)?);
    let global_config = config_manager.load_or_init()?;
    let host = std::env::var("NEWTBOOK_HOST").unwrap_or_else(|_| global_config.server.host.clone());
    let mut port = std::env::var("NEWTBOOK_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(global_config.server.port);

    // Parse CLI arguments if provided
    let args: Vec<String> = std::env::args().collect();
    for i in 0..args.len() {
        if args[i] == "--port" && i + 1 < args.len() {
            if let Ok(p) = args[i + 1].parse() {
                port = p;
            }
        }
    }

    let (tx, _rx) = broadcast::channel(100);
    let event_hub = Arc::new(tx);

    let state = AppState {
        config_manager: config_manager.clone(),
        global_config: Arc::new(RwLock::new(global_cfg_with_port(&global_config, port))),
        event_hub,
        mcp_sessions: newtbook::mcp::McpSessionManager::new(),
    };

    let router = app_router(state);

    // Try binding to port; if in use and default, try next ports
    let listener = loop {
        let addr = format!("{}:{}", host, port);
        match tokio::net::TcpListener::bind(&addr).await {
            Ok(l) => {
                info!("Newtbook web interface running at http://{}", addr);
                break l;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
                warn!("Port {} is already in use, trying next port...", port);
                port += 1;
                if port > 8100 {
                    return Err(e.into());
                }
            }
            Err(e) => return Err(e.into()),
        }
    };

    axum::serve(listener, router).await?;
    Ok(())
}

fn global_cfg_with_port(
    cfg: &newtbook::config::GlobalConfig,
    port: u16,
) -> newtbook::config::GlobalConfig {
    let mut cloned = cfg.clone();
    cloned.server.port = port;
    cloned
}

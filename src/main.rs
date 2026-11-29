use anyhow::Context;
use nestmem_core::{CleanerTokio, NestMem};
use std::sync::Arc;
use tokio::{self, net::TcpListener};
use tracing::{error, info};
use tracing_subscriber::EnvFilter;

mod client;
pub mod config;
pub mod parser;
pub mod tokens;

use client::{handle_auth, handle_client};

use crate::config::InitConfig;

const DEFAULT_CONFIG_PATH: &str = "config-nestmem.yaml";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let (non_blocking, _guard) = tracing_appender::non_blocking(std::io::stdout());
    tracing_subscriber::fmt()
        .with_writer(non_blocking)
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")), // уровень по умолчанию: info
        )
        .init();
    let nest_mem: NestMem<CleanerTokio> = NestMem::new();

    let config_str = std::fs::read_to_string(DEFAULT_CONFIG_PATH)
        .with_context(|| format!("Can't read {DEFAULT_CONFIG_PATH}"))?;

    let config = InitConfig::from_yaml(&config_str, nest_mem.root.clone())?;

    let listener = TcpListener::bind(format!("0.0.0.0:{}", config.port))
        .await
        .unwrap();
    info!("The server is running on port {}", config.port);
    loop {
        let (mut socket, addr) = listener.accept().await.unwrap();
        let ip = Arc::new(addr.ip());
        info!(ip = %ip, "Connected");
        let client_nestmem = Arc::clone(&nest_mem.root);
        let client_users = config.users.clone();
        tokio::spawn(async move {
            if let Ok(Some(user)) = handle_auth(&mut socket, ip.clone(), client_users).await {
                if let Err(_) =
                    handle_client(&mut socket, ip.clone(), client_nestmem, user.clone()).await
                {
                    error!(ip = %ip, username = %user.username, "Client handler error")
                }
            }
            info!(ip = %ip, "Disconnected");
        });
    }
}

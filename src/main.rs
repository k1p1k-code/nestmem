use anyhow::Context;
use nestmem_core::{CleanerTokio, Group, NestMem, Object};
use tracing::{error, info};
use std::sync::Arc;
use tokio::{self, net::TcpListener};
use tracing_subscriber::EnvFilter;

mod client;
pub mod config;
pub mod parser;
pub mod tokens;

use client::{handle_auth, handle_client};

use crate::config::{GroupConfig, InitConfig};

const DEFAULT_CONFIG_PATH: &str = "config-nestmem.yaml";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let (non_blocking, _guard) = tracing_appender::non_blocking(std::io::stdout());
    tracing_subscriber::fmt()
        .with_writer(non_blocking)
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info")), // уровень по умолчанию: info
        )
        .init();
    let nest_mem: NestMem<CleanerTokio> = NestMem::new();

    let config_str = std::fs::read_to_string(DEFAULT_CONFIG_PATH)
        .with_context(|| format!("Can't read {DEFAULT_CONFIG_PATH}"))?;
    let config: InitConfig = serde_saphyr::from_str(&config_str)
        .with_context(|| format!("Failed to parse YAML in {DEFAULT_CONFIG_PATH}"))?;
    initial_groups(config.initial_groups, nest_mem.root.clone())?;
    let users = Arc::new(config.users);
    let listener = TcpListener::bind(format!("0.0.0.0:{}", config.port)).await.unwrap();
    info!("The server is running on port {}", config.port);
    loop {
        let (mut socket, addr) = listener.accept().await.unwrap();
        let ip = Arc::new(addr.ip());
        info!(ip = %ip, "Connected");
        let client_nestmem = Arc::clone(&nest_mem.root);
        let client_users = Arc::clone(&users);
        tokio::spawn(async move {
            if let Ok(Some(username)) = handle_auth(&mut socket, ip.clone(), client_users).await {
                if let Err(_) = handle_client(&mut socket, ip.clone(),client_nestmem, username.clone()).await {
                    error!(ip = %ip, username = %username, "Client handler error")
                }
            }
            info!(ip = %ip, "Disconnected");
        });
    }
}

fn initial_groups(groups: Vec<GroupConfig>, work_group: Arc<Group>) -> anyhow::Result<()> {
    for group in groups {
        let obj_group = match Object::group(
            group.name.clone(),
            group.allowed_group,
            group.ttl_policy,
            Arc::downgrade(&work_group),
        ) {
            Ok(g) => g,
            Err(_e) => {
                println!("Error create group {}", group.name);
                std::process::exit(1);
            }
        };
        if let Some(subgroups) = group.groups {
            initial_groups(subgroups, obj_group.clone())?;
        }
    }
    Ok(())
}

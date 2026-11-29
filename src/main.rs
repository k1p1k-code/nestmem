use anyhow::Context;
use clap::Parser;
use nestmem_core::{CleanerThread, NestMem};
use std::sync::Arc;
use tokio::{self, net::TcpListener};
use tracing::{info, error};
use tracing_subscriber::EnvFilter;

mod client;
mod args;
pub mod config;
pub mod parser;
pub mod tokens;

use client::process_connection;

use crate::config::InitConfig;


#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = args::Args::try_parse().expect("Argument parsing error");
    info!("Parsing args");
    let (non_blocking, _guard) = tracing_appender::non_blocking(std::io::stdout());
    tracing_subscriber::fmt()
        .with_writer(non_blocking)
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")), // уровень по умолчанию: info
        )
        .init();
    let nest_mem: NestMem<CleanerThread> = NestMem::new();

    let config_str = std::fs::read_to_string(args.config_path.clone())
        .with_context(|| format!("Can't read {:?}", args.config_path))?;

    let config = InitConfig::from_yaml(&config_str, nest_mem.root.clone())?;

    let listener = TcpListener::bind(format!("0.0.0.0:{}", config.port))
        .await
        .unwrap();
    info!("The server is running on port {}", config.port);
    loop {
        let (socket, addr) = listener.accept().await.unwrap();
        let ip = Arc::new(addr.ip());
        info!(ip = %ip, "Connected");
        let client_nestmem = Arc::clone(&nest_mem.root);
        let client_users = config.users.clone();
        tokio::spawn(async move {
            if let Err(s) =
                process_connection(socket, ip.clone(), client_nestmem, client_users).await
            {
                error!("{}", s)
            }
            info!(ip = %ip, "Disconnected");
        });
    }
}

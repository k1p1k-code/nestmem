use anyhow::Context;
use nestmem_core::{CleanerTokio, ErrorNM, Group, NestMem, Object, storage::group};
use std::sync::Arc;
use tokio::{self, net::TcpListener};

mod client;
pub mod config;
pub mod parser;
pub mod tokens;

use client::{handle_auth, handle_client};

use crate::config::{GroupConfig, InitConfig};

const DEFAULT_CONFIG_PATH: &str = "config-nestmem.yaml";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let listener = TcpListener::bind("0.0.0.0:2314").await.unwrap();
    let nest_mem: NestMem<CleanerTokio> = NestMem::new();

    let config_str = std::fs::read_to_string(DEFAULT_CONFIG_PATH)
        .with_context(|| format!("Can't read {DEFAULT_CONFIG_PATH}"))?;
    let config: InitConfig = serde_saphyr::from_str(&config_str)
        .with_context(|| format!("Failed to parse YAML in {DEFAULT_CONFIG_PATH}"))?;
    initial_groups(config.initial_groups, nest_mem.root.clone());

    let _ = Object::group(
        "task".to_string(),
        true,
        nestmem_core::GroupTtlPolicy::LazyItemTtl,
        Arc::downgrade(&nest_mem.root),
    );
    let users = Arc::new(config.users);
    loop {
        let (mut socket, _addr) = listener.accept().await.unwrap();
        let client_nestmem = Arc::clone(&nest_mem.root);
        let client_users = Arc::clone(&users);
        tokio::spawn(async move {
            if let Ok(Some(username)) = handle_auth(&mut socket, client_users).await {
                if let Err(_) = handle_client(&mut socket, client_nestmem, username).await {
                    // todo()!
                }
            }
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
            Err(e) => {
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

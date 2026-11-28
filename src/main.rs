use std::sync::Arc;

use tokio::{
    self,
    net::TcpListener,
};
use nestmem_core::{
    CleanerTokio, NestMem, Object
};

pub mod parser;
pub mod tokens;
mod client;
mod config;

use client::handle_client;

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("0.0.0.0:2314").await.unwrap();
    let nest_mem: NestMem<CleanerTokio> = NestMem::new();
    let _ = Object::group("task".to_string(), true, nestmem_core::GroupTtlPolicy::LazyItemTtl, Arc::downgrade(&nest_mem.root));
    loop {
        let (socket, _addr) = listener.accept().await.unwrap();
        let client_nestmem = Arc::clone(&nest_mem.root);
        tokio::spawn(async move {
            if let Err(_) = handle_client(socket, client_nestmem).await{
                // todo()!
            }
        });
        
    }
}

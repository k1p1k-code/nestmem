use tokio::{
    self,
    net::TcpListener,
    io::{ReadBuf}
};
use nestmem_core::{
    NestMem,
    CleanerTokio
};
pub mod tokenizer;
pub mod parser;
pub mod tokens;
mod client;

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("0.0.0.0:2314").await.unwrap();
    let nest_mem: NestMem<CleanerTokio> = NestMem::new();

    loop {
        let (socket, _addr) = listener.accept().await.unwrap();
        
        
    }
}

use std::sync::Arc;

use crate::parser::{TypeTraget, TypeMethod};

use nestmem_core::Group;
use tokio::{io::{AsyncBufReadExt, AsyncWriteExt, BufReader}, net::TcpStream};

pub async fn handle_client(mut socket: TcpStream, root: Arc<Group>) -> std::io::Result<()>{
    let (reader, mut writer) = socket.split();
    let mut buf_reader = BufReader::new(reader);
    let mut line = String::new();
    loop {
        line.clear();
        let bytes_read = buf_reader.read_line(&mut line).await?;
        if bytes_read == 0 {
            break;
        }
        let input = line.trim();
        if input.is_empty() {
            continue;
        }

        let res = (|| -> Result<_, Box<dyn std::fmt::Display + Send>> {
            let mut tokens = input.split_whitespace();
            let target = TypeTraget::parse(&mut tokens).map_err(|e| Box::new(e) as _)?;
            let method = TypeMethod::parse(&mut tokens).map_err(|e| Box::new(e) as _)?;
            method.execute(target, root.clone()).map_err(|e| Box::new(e) as _)
        })();
        
        match res {
            Ok(data) => {
                writer.write_all(format!("{}\n", data).as_bytes()).await?;
            }
            Err(e) => {
                writer.write_all(format!("ERR: {}\n", e).as_bytes()).await?;
            }
        }
    }
    Ok(())
}
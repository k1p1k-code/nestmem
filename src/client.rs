use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use crate::config::UsersConfig;
use crate::parser::{TypeMethod, TypeTraget};
use nestmem_core::Group;
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::TcpStream,
};
use tracing::{info, warn};

const MAX_LINE_LEN: u64 = 4096;
const AUTH_TIMEOUT: Duration = Duration::from_secs(5);

pub async fn handle_auth(
    socket: &mut TcpStream,
    ip: Arc<IpAddr>,
    users: Arc<Vec<UsersConfig>>,
) -> std::io::Result<Option<String>> {
    let (reader, mut writer) = socket.split();
    let buf_reader = BufReader::new(reader);
    writer.write_all(b"WAIT AUTH\n").await?;
    let mut line = String::new();
    let read_result = tokio::time::timeout(
        AUTH_TIMEOUT,
        buf_reader.take(MAX_LINE_LEN).read_line(&mut line),
    )
    .await;

    let bytes_read = match read_result {
        Ok(res) => res?,
        Err(_e) => {
            warn!(ip = %ip, "Authorization error: timeout");
            let _ = writer.write_all(b"ERR AuthTimeout\n").await;
            return Ok(None);
        }
    };

    if bytes_read == 0 {
        return Ok(None);
    }

    let mut tokens = line.trim().split_whitespace();
    let cmd = tokens.next();
    let username = tokens.next();
    let password = tokens.next();

    if let (Some("auth"), Some(user), Some(pass), None) = (cmd, username, password, tokens.next()) {
        if users
            .iter()
            .any(|u| u.username == user && u.password == pass)
        {
            info!(ip = %ip, username = %user, "Successful client login");
            return Ok(Some(user.to_string()));
        }
    }

    warn!(ip = %ip, "Authorization error: incorrect username or password");
    Ok(None)
}

pub async fn handle_client(
    socket: &mut TcpStream,
    ip: Arc<IpAddr>,
    root: Arc<Group>,
    username: String,
) -> std::io::Result<()> {
    let (reader, mut writer) = socket.split();
    let mut buf_reader = BufReader::new(reader);
    writer.write_all(b"CONNECT\n").await?;
    let mut line = String::new();
    loop {
        line.clear();
        let bytes_read = (&mut buf_reader)
            .take(MAX_LINE_LEN)
            .read_line(&mut line)
            .await?;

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
            method
                .execute(target, root.clone())
                .map_err(|e| Box::new(e) as _)
        })();
        match res {
            Ok(data) => {
                info!(ip = %ip, username = %username, command = %input, received = %data,"The client sent a command");
                writer
                    .write_all(format!("OK {}\n", data).as_bytes())
                    .await?;
            }
            Err(e) => {
                info!(ip = %ip, username = %username, command = %input, received = %e,"The client sent a command");
                writer.write_all(format!("ERR {}\n", e).as_bytes()).await?;
            }
        }
    }
    Ok(())
}

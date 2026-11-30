use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use crate::config::UserConfig;
use crate::parser::{TypeMethod, TypeTraget};
use nestmem_core::Group;
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, BufWriter},
    net::{
        TcpStream,
        tcp::{ReadHalf, WriteHalf},
    },
};
use tracing::{info, warn};

const MAX_LINE_LEN: u64 = 4096;
const AUTH_TIMEOUT: Duration = Duration::from_secs(5);

pub async fn process_connection(
    mut socket: TcpStream,
    ip: Arc<IpAddr>,
    root: Arc<Group>,
    users: Arc<[Arc<UserConfig>]>,
) -> std::io::Result<()> {
    let _ = socket.set_nodelay(true);
    let (reader, writer) = socket.split();

    let mut buf_reader = BufReader::with_capacity(64 * 1024, reader);
    let mut buf_writer = BufWriter::with_capacity(64 * 1024, writer);

    let Some(user) = handle_auth(&mut buf_reader, &mut buf_writer, &ip, &users).await? else {
        buf_writer.flush().await?;
        return Ok(());
    };

    handle_client(&mut buf_reader, &mut buf_writer, &ip, root, user).await?;

    buf_writer.flush().await?;
    Ok(())
}

pub async fn handle_auth(
    buf_reader: &mut BufReader<ReadHalf<'_>>,
    buf_writer: &mut BufWriter<WriteHalf<'_>>,
    ip: &IpAddr,
    users: &[Arc<UserConfig>],
) -> std::io::Result<Option<Arc<UserConfig>>> {
    buf_writer.write_all(b"WAIT AUTH\n").await?;
    buf_writer.flush().await?;

    let mut line = String::new();
    let read_result = tokio::time::timeout(
        AUTH_TIMEOUT,
        buf_reader.take(MAX_LINE_LEN).read_line(&mut line),
    )
    .await;

    let bytes_read = match read_result {
        Ok(res) => res?,
        Err(_) => {
            warn!(ip = %ip, "Authorization error: timeout");
            let _ = buf_writer.write_all(b"ERR AuthTimeout\n").await;
            return Ok(None);
        }
    };

    if bytes_read == 0 {
        return Ok(None);
    }

    let mut tokens = line.trim().split_whitespace();
    if let (Some("auth"), Some(user), Some(pass), None) =
        (tokens.next(), tokens.next(), tokens.next(), tokens.next())
    {
        if let Some(user) = users
            .iter()
            .find(|u| u.username == user && u.password == pass)
        {
            info!(ip = %ip, username = %user.username, "Successful client login");
            return Ok(Some(Arc::clone(user)));
        }
    }

    warn!(ip = %ip, "Authorization error: incorrect username or password");
    let _ = buf_writer.write_all(b"ERR InvalidCredentials\n").await;
    Ok(None)
}

pub async fn handle_client(
    buf_reader: &mut BufReader<ReadHalf<'_>>,
    buf_writer: &mut BufWriter<WriteHalf<'_>>,
    ip: &IpAddr,
    root: Arc<Group>,
    user: Arc<UserConfig>,
) -> std::io::Result<()> {
    buf_writer.write_all(b"CONNECT\n").await?;
    if buf_reader.buffer().is_empty() {
        buf_writer.flush().await?;
    }

    loop {
        let available = buf_reader.fill_buf().await?;

        if available.is_empty() {
            break;
        }

        let Some(newline_pos) = available.iter().position(|&b| b == b'\n') else {
            if available.len() > MAX_LINE_LEN as usize {
                buf_writer.write_all(b"ERR LineTooLong\n").await?;
                buf_writer.flush().await?;
                break;
            }
            break;
        };

        if newline_pos > MAX_LINE_LEN as usize {
            buf_writer.write_all(b"ERR LineTooLong\n").await?;
            buf_writer.flush().await?;
            break;
        }

        {
            let input = match std::str::from_utf8(&available[..newline_pos]) {
                Ok(s) => s,
                Err(_) => {
                    buf_writer.write_all(b"ERR InvalidUtf8\n").await?;
                    buf_writer.flush().await?;
                    buf_reader.consume(newline_pos + 1);
                    continue;
                }
            }
            .trim();

            if input.is_empty() {
                buf_reader.consume(newline_pos + 1);
                if buf_reader.buffer().is_empty() {
                    buf_writer.flush().await?;
                }
                continue;
            }

            if input == "EXIT" {
                buf_reader.consume(newline_pos + 1);
                buf_writer.flush().await?;
                return Ok(());
            }

            let res = (|| -> Result<_, Box<dyn std::fmt::Display + Send>> {
                let mut tokens = input.split_whitespace();
                let target = TypeTraget::parse(&mut tokens).map_err(|e| Box::new(e) as _)?;
                let method = TypeMethod::parse(&mut tokens).map_err(|e| Box::new(e) as _)?;
                method
                    .execute(target, root.clone(), user.permissions.clone())
                    .map_err(|e| Box::new(e) as _)
            })();

            match res {
                Ok(data) => {
                    let data = format!("{:?}", data);
                    info!(ip = %ip, username = %user.username, command = %input, received = %data, "The client sent a command");
                    buf_writer
                        .write_all(format!("OK {}\n", data).as_bytes())
                        .await?;
                }
                Err(e) => {
                    info!(ip = %ip, username = %user.username, command = %input, received = %e, "The client sent a command");
                    buf_writer
                        .write_all(format!("ERR {}\n", e).as_bytes())
                        .await?;
                }
            }
        }

        buf_reader.consume(newline_pos + 1);
        if buf_reader.buffer().is_empty() {
            buf_writer.flush().await?;
        }
    }

    Ok(())
}

use serde::Serialize;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::path::{Component, Path, PathBuf};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepoServerStatus {
    pub running: bool,
    pub port: u16,
    pub lan_ip: String,
    pub aniyomi_repo_url: String,
    pub lnreader_repo_url: String,
    pub local_url: String,
}

pub struct RunningRepoServer {
    pub status: RepoServerStatus,
    shutdown_tx: Option<oneshot::Sender<()>>,
}

impl RunningRepoServer {
    pub fn stop(&mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
    }
}

pub async fn start_static_repo_server(
    repo_dir: PathBuf,
    preferred_port: u16,
) -> Result<RunningRepoServer, String> {
    std::fs::create_dir_all(&repo_dir).map_err(|e| e.to_string())?;
    let bind_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), preferred_port);
    let listener = match TcpListener::bind(bind_addr).await {
        Ok(l) => l,
        Err(_) => TcpListener::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0))
            .await
            .map_err(|e| format!("Failed to bind repo HTTP server: {e}"))?,
    };
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let lan_ip = detect_lan_ip();
    let base_lan = format!("http://{lan_ip}:{port}");
    let status = RepoServerStatus {
        running: true,
        port,
        lan_ip,
        aniyomi_repo_url: format!("{base_lan}/index.min.json"),
        lnreader_repo_url: format!("{base_lan}/plugins.min.json"),
        local_url: format!("http://127.0.0.1:{port}"),
    };

    let (tx, mut rx) = oneshot::channel::<()>();
    tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = &mut rx => break,
                accepted = listener.accept() => {
                    if let Ok((stream, _)) = accepted {
                        let root = repo_dir.clone();
                        tokio::spawn(async move {
                            let _ = handle_client(stream, &root).await;
                        });
                    }
                }
            }
        }
    });

    Ok(RunningRepoServer {
        status,
        shutdown_tx: Some(tx),
    })
}

async fn handle_client(mut stream: TcpStream, root: &Path) -> std::io::Result<()> {
    let mut buf = [0u8; 4096];
    let n = stream.read(&mut buf).await?;
    if n == 0 {
        return Ok(());
    }
    let req = String::from_utf8_lossy(&buf[..n]);
    let first_line = req.lines().next().unwrap_or("");
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let raw_path = parts.next().unwrap_or("/");

    if method != "GET" && method != "HEAD" {
        let resp = "HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        stream.write_all(resp.as_bytes()).await?;
        return Ok(());
    }

    let clean_rel = raw_path.split('?').next().unwrap_or("/").trim_start_matches('/');
    if clean_rel.is_empty() {
        let body = b"<html><body style='font-family:sans-serif;background:#090B10;color:#e2e8f0;padding:24px'><h2>XStudio Local Extension Repository</h2><p>Aniyomi / Kuukiyomi / Mihon repo URL: <a style='color:#60a5fa' href='/index.min.json'>/index.min.json</a></p><p>LNReader repo URL: <a style='color:#fbbf24' href='/plugins.min.json'>/plugins.min.json</a></p></body></html>";
        write_http(&mut stream, "200 OK", "text/html; charset=utf-8", body, method == "HEAD").await?;
        return Ok(());
    }

    let Some(target) = safe_join(root, clean_rel) else {
        write_http(&mut stream, "403 Forbidden", "text/plain", b"Forbidden", method == "HEAD").await?;
        return Ok(());
    };

    if !target.is_file() {
        write_http(&mut stream, "404 Not Found", "text/plain", b"Not Found", method == "HEAD").await?;
        return Ok(());
    }

    let bytes = tokio::fs::read(&target).await?;
    let ctype = content_type_for(&target);
    write_http(&mut stream, "200 OK", ctype, &bytes, method == "HEAD").await?;
    Ok(())
}

async fn write_http(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
    head_only: bool,
) -> std::io::Result<()> {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes()).await?;
    if !head_only {
        stream.write_all(body).await?;
    }
    Ok(())
}

fn safe_join(root: &Path, rel: &str) -> Option<PathBuf> {
    let decoded = urlencoding::decode(rel).ok()?;
    let mut joined = root.to_path_buf();
    for comp in Path::new(decoded.as_ref()).components() {
        match comp {
            Component::Normal(part) => joined.push(part),
            Component::CurDir => {}
            _ => return None,
        }
    }
    Some(joined)
}

fn content_type_for(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("json") => "application/json; charset=utf-8",
        Some("apk") => "application/vnd.android.package-archive",
        Some("png") => "image/png",
        Some("js") => "application/javascript; charset=utf-8",
        Some("html") => "text/html; charset=utf-8",
        Some("md") | Some("txt") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn detect_lan_ip() -> String {
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = sock.local_addr() {
                let ip = addr.ip();
                if !ip.is_loopback() {
                    return ip.to_string();
                }
            }
        }
    }
    "127.0.0.1".to_string()
}

//! Local browser test/development transport. Production desktop uses Tauri IPC instead.
use ecad_bridge::{DesktopBridge, Request};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    time::Duration,
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let project = std::env::var_os("ECAD_UI_PROJECT");
    let profile_path = std::env::var_os("ECAD_UI_PROFILES")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            project.as_ref().and_then(|p| {
                Path::new(p)
                    .parent()
                    .map(|p| p.join("company-profiles.json"))
            })
        });
    let mut bridge = if let Some(path) = project {
        {
            let path = Path::new(&path);
            if path.exists() {
                DesktopBridge::from_path(path)?
            } else {
                let mut bridge = DesktopBridge::demo()?;
                bridge.save_as(path)?;
                bridge
            }
        }
    } else {
        DesktopBridge::demo()?
    };
    let user_defaults = std::env::var_os("ECAD_UI_DEFAULTS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("oecad-browser/object-defaults.json"));
    bridge.configure_user_defaults(user_defaults);
    if let Some(path) = profile_path {
        bridge.configure_profile_store(path);
    }
    let template_path = std::env::var_os("ECAD_UI_TEMPLATES")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("ECAD_UI_PROJECT").and_then(|p| {
                Path::new(&p)
                    .parent()
                    .map(|p| p.join("drawing-templates.json"))
            })
        });
    if let Some(path) = template_path {
        bridge.configure_template_store(path)?;
    }
    if let Some(path) = std::env::var_os("ECAD_UI_SYMBOLS")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("ECAD_UI_PROJECT")
                .and_then(|p| Path::new(&p).parent().map(|p| p.join("symbols.json")))
        })
    {
        bridge.configure_symbol_store(path)?;
    }
    if let Some(path) = std::env::var_os("ECAD_UI_PROJECT")
        .and_then(|p| Path::new(&p).parent().map(|p| p.join("cables.json")))
    {
        bridge.configure_manufacturer_store(path.with_file_name("manufacturer-parts.json"))?;
        bridge.configure_cable_store(path)?;
    }
    let listener = TcpListener::bind("127.0.0.1:3838")?;
    println!("Browser harness listening on 127.0.0.1:3838; only the local Vite origin may call it");
    for stream in listener.incoming() {
        let mut stream = stream?;
        stream.set_read_timeout(Some(Duration::from_secs(3)))?;
        let reply = handle(&mut stream, &mut bridge).unwrap_or_else(
            |e| serde_json::json!({"error":{"code":"transport","message":e.to_string()}}),
        );
        let text = serde_json::to_vec(&reply)?;
        // Reloading or closing a page can disconnect an in-flight request. Keep
        // the host alive for subsequent pages even if this response is abandoned.
        if let Err(error) = write_response(&mut stream, &text) {
            eprintln!("Browser response abandoned: {error}");
        }
    }
    Ok(())
}
fn write_response(stream: &mut impl Write, text: &[u8]) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n",
        text.len()
    )?;
    stream.write_all(text)
}
fn handle(
    stream: &mut TcpStream,
    bridge: &mut DesktopBridge,
) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    let mut reader = BufReader::new(stream);
    let mut first = String::new();
    reader.read_line(&mut first)?;
    if first.trim() != "POST /bridge HTTP/1.1" {
        return Err("Only POST /bridge is supported".into());
    }
    let mut size = None;
    let mut origin = None;
    let mut json = false;
    let mut total = first.len();
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        total += n;
        if n == 0 || total > 16384 {
            return Err("Invalid request headers".into());
        }
        if line == "\r\n" {
            break;
        }
        let Some((name, value)) = line.split_once(':') else {
            return Err("Invalid header".into());
        };
        match name.to_ascii_lowercase().as_str() {
            "content-length" => {
                if size.is_some() {
                    return Err("Duplicate content length".into());
                }
                size = Some(value.trim().parse::<usize>()?);
            }
            "content-type" => json = value.trim() == "application/json",
            "origin" => origin = Some(value.trim().to_string()),
            "transfer-encoding" => return Err("Chunked requests are unsupported".into()),
            _ => {}
        }
    }
    if !json
        || !matches!(
            origin.as_deref(),
            Some("http://127.0.0.1:1420" | "http://localhost:1420" | "http://127.0.0.1:1421")
        )
    {
        return Err("Only JSON requests from the local UI are allowed".into());
    }
    let size = size
        // Permit bounded embedded PNGs and template proposals in the local test host.
        .filter(|s| *s <= 32 * 1024 * 1024)
        .ok_or("Missing or excessive content length")?;
    let mut body = vec![0; size];
    reader.read_exact(&mut body)?;
    let request: Request = serde_json::from_slice(&body)?;
    Ok(match bridge.handle(request) {
        Ok(response) => serde_json::json!({"ok":response}),
        Err(error) => serde_json::json!({"error":error}),
    })
}

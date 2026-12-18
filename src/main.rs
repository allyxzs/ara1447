//! ARA 1447 CLI + local JSON API. Binds only to 127.0.0.1:14470.
use ara1447::{build_model, chart_svg, demo_model, json_number, model_json, page, PORT, REFERENCE_DATE, VERSION};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::ExitCode;

fn print_demo() {
    let m = demo_model();
    println!("ARA 1447 — Solar System Scale Model (demo, {REFERENCE_DATE})");
    println!("Sun ball {:.0} cm · scale 1 : {:.3e}", m.sun_diameter_cm, m.scale_denominator);
    for r in &m.rows {
        println!("- {:<8} diameter {:>6.2} cm  distance {:>8.1} m  walk {:>8.1} m",
                 r.name, r.model_diameter_cm, r.model_distance_m, r.walk_from_previous_m);
    }
    println!("total walk to Neptune {:.1} m · fits 4000 m field: {}",
             m.total_walk_m, m.fits_field.unwrap_or(false));
}

fn respond(stream: &mut std::net::TcpStream, status: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                   body.len());
}

fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1");
    println!("ARA 1447 at http://127.0.0.1:{PORT}");
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        let mut buf = [0u8; 16384];
        let n = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]).into_owned();
        let mut parts = req.split_whitespace();
        let (method, path) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
        let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
        match (method, path) {
            ("GET", "/") => respond(&mut stream, "200 OK", "text/html; charset=utf-8", page()),
            ("GET", "/api/health") => respond(&mut stream, "200 OK", "application/json",
                &format!("{{\"ok\":true,\"agente\":\"ara1447\",\"porta\":{PORT}}}")),
            ("GET", "/api/demo") => respond(&mut stream, "200 OK", "application/json", &model_json(&demo_model())),
            ("POST", "/api/model") => {
                let sun = json_number(body, "sun_diameter_cm").unwrap_or(100.0);
                let field = json_number(body, "field_m");
                match build_model(sun, field) {
                    Ok(m) => respond(&mut stream, "200 OK", "application/json", &model_json(&m)),
                    Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                                       &format!("{{\"error\":\"{e}\"}}")),
                }
            }
            _ => respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}"),
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        None | Some("demo") => { print_demo(); ExitCode::SUCCESS }
        Some("--version") | Some("-V") => { println!("ara1447 {VERSION}"); ExitCode::SUCCESS }
        Some("serve") => { serve(); ExitCode::SUCCESS }
        Some("grafico") if args.len() == 2 => {
            match std::fs::write(&args[1], chart_svg()) {
                Ok(()) => { println!("{}", args[1]); ExitCode::SUCCESS }
                Err(e) => { eprintln!("{e}"); ExitCode::FAILURE }
            }
        }
        Some("model") if args.len() == 2 => {
            let input = match std::fs::read_to_string(&args[1]) {
                Ok(s) => s,
                Err(e) => { eprintln!("{e}"); return ExitCode::FAILURE; }
            };
            let sun = json_number(&input, "sun_diameter_cm").unwrap_or(100.0);
            match build_model(sun, json_number(&input, "field_m")) {
                Ok(m) => { println!("{}", model_json(&m)); ExitCode::SUCCESS }
                Err(e) => { eprintln!("{e}"); ExitCode::FAILURE }
            }
        }
        _ => {
            eprintln!("usage: ara1447 [demo|model <file.json>|grafico <out.svg>|serve|--version]");
            ExitCode::from(2)
        }
    }
}

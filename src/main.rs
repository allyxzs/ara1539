use ara1539::core::{analyze, parse_input};
use ara1539::grafico::chart_svg;
use ara1539::web::PAGE;
use ara1539::{demo_summary, Summary, DEMO_JSON};
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1539 — Caderno de Licenças Médicas (demo, 2026-12-18)",
        "es" => "ARA 1539 — Cuaderno de Licencias Médicas (demo, 2026-12-18)",
        _ => "ARA 1539 — Medical Leave Notebook (demo, 2026-12-18)",
    };
    println!("{}", title);
    println!("headline {} · status {}", s.headline, s.status);
    for m in &s.metrics { println!("- {}: {}", m.label, m.value); }
    for r in &s.rows { println!("  * {} — {} [{}]", r.name, r.detail, r.status); }
    println!("actions: {}", s.actions.join(", "));
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:15390").expect("bind 127.0.0.1:15390");
    println!("ARA 1539 Medical Leave Notebook at http://127.0.0.1:15390");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1539\",\"porta\":15390}");
        } else if first.starts_with("GET /api/demo") {
            respond(&mut stream, "200 OK", "application/json", &demo_summary().to_json());
        } else if first.starts_with("POST /api/analyze") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_input(body).and_then(|i| analyze(&i)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &s.to_json()),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &("{\"error\":\"".to_string() + &e + "\"}")),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1539 1.0.0"),
        "demo" => show(&demo_summary(), lang),
        "analyze" => {
            let path = args.get(1).expect("usage: ara1539 analyze exemplo/input.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let input = parse_input(&raw).expect("parse input");
            show(&analyze(&input).expect("analyze"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_summary())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | analyze <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
    let _ = DEMO_JSON;
}

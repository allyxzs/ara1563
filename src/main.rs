use ara1563::grafico::chart_svg;
use ara1563::json::parse_input;
use ara1563::nucleo::{assess, demo_input, summary_json, Summary};
use ara1563::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "Caderno de Marcas",
        "es" => "Cuaderno de Marcas",
        _ => "Trademark Notebook",
    };
    println!("ARA 1563 — {} (demo, 2026-12-18)", title);
    for it in &s.items {
        println!("- {:<34} {:<12} {}", it.label, it.tag_key, it.value);
    }
    println!("{}", s.summary);
    for k in &s.kpis {
        println!("{}: {}", k.label_key, k.value);
    }
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code,
        ctype,
        body.len(),
        body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:15630").expect("bind 127.0.0.1:15630");
    println!("ARA 1563 at http://127.0.0.1:15630");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(
                &mut stream,
                "200 OK",
                "application/json",
                "{\"ok\":true,\"agente\":\"ara1563\",\"porta\":15630}",
            );
        } else if first.starts_with("GET /api/demo") {
            let s = assess(&demo_input()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/assess") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_input(body).and_then(|inp| assess(&inp)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"error\":\"{}\"}}", e.replace('"', "'")),
                ),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(
                &mut stream,
                "404 Not Found",
                "application/json",
                "{\"error\":\"not found\"}",
            );
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args
        .windows(2)
        .find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str())
        .unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1563 1.0.0"),
        "demo" => show(&assess(&demo_input()).unwrap(), lang),
        "assess" => {
            let path = args
                .get(1)
                .expect("usage: ara1563 assess exemplo/marcas.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let inp = parse_input(&raw).expect("parse input");
            show(&assess(&inp).expect("assess"), lang);
        }
        "grafico" => {
            let out = args
                .get(1)
                .map(|s| s.as_str())
                .unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | assess <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}

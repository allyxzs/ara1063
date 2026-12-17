use ara1063::grafico::chart_svg;
use ara1063::json::parse_corridors;
use ara1063::nucleo::{assess, demo_corridors, summary_json, Summary};
use ara1063::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let (title, tail) = match lang {
        "pt" => (
            "ARA 1063 — Guardião de Mobilidade Urbana (demo, 2026-12-17)",
            "corredores",
        ),
        "es" => (
            "ARA 1063 — Guardián de Movilidad Urbana (demo, 2026-12-17)",
            "corredores",
        ),
        _ => (
            "ARA 1063 — Urban Mobility Guardian (demo, 2026-12-17)",
            "corridors",
        ),
    };
    println!("{}", title);
    for a in &s.ranking {
        println!(
            "- {:<22} {:<10} score {:>6.2} {:<8} speed {:.0} km/h conflicts {:.0}/day lighting {:.0}% pedestrians {:.0}/h -> {}",
            a.name, a.mode, a.score, a.level, a.speed_kmh, a.conflicts_per_day,
            a.lighting_pct, a.pedestrians_per_hour, a.actions.join(", ")
        );
    }
    println!(
        "{} {} · mean score {:.2} · {} critical · {} high/critical · worst {}",
        s.count, tail, s.mean_score, s.critical, s.high_or_critical, s.worst
    );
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
    let listener = TcpListener::bind("127.0.0.1:10630").expect("bind 127.0.0.1:10630");
    println!("ARA 1063 Urban Mobility Guardian at http://127.0.0.1:10630");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        // Read headers + full body (Content-Length), packets may arrive split.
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
                "{\"ok\":true,\"agente\":\"ara1063\",\"porta\":10630}",
            );
        } else if first.starts_with("GET /api/demo") {
            let s = assess(&demo_corridors()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/assess") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_corridors(body).and_then(|r| assess(&r)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"error\":\"{}\"}}", e),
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
    if !["en", "pt", "es"].contains(&lang) {
        eprintln!("--lang must be en|pt|es");
        std::process::exit(2);
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1063 1.0.0"),
        "demo" => show(&assess(&demo_corridors()).unwrap(), lang),
        "assess" | "avaliar" => {
            let path = args
                .get(1)
                .expect("usage: ara1063 assess exemplo/corredores.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let corridors = parse_corridors(&raw).expect("parse corridors");
            show(&assess(&corridors).expect("assess"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_corridors())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!(
                "commands: demo | assess <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]"
            );
            std::process::exit(2);
        }
    }
}

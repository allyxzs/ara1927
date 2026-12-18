use ara1927::grafico::grafico_svg;
use ara1927::json;
use ara1927::nucleo::{build, demo_result};
use ara1927::web::{serve, PORT};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => {
            println!("ara1927 1.0.0");
            ExitCode::SUCCESS
        }
        "demo" => {
            println!("{}", demo_result().to_json_pretty());
            ExitCode::SUCCESS
        }
        "build" => {
            let Some(file) = args.get(1) else {
                eprintln!("usage: ara1927 build <file.json>");
                return ExitCode::from(2);
            };
            let text = match std::fs::read_to_string(file) {
                Ok(t) => t,
                Err(e) => { eprintln!("{}", e); return ExitCode::FAILURE; }
            };
            match json::parse(&text).and_then(|v| build(&v)) {
                Ok(v) => { println!("{}", v.to_json_pretty()); ExitCode::SUCCESS }
                Err(e) => { eprintln!("{}", e); ExitCode::FAILURE }
            }
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(out, grafico_svg()) {
                Ok(()) => { println!("grafico -> {}", out); ExitCode::SUCCESS }
                Err(e) => { eprintln!("{}", e); ExitCode::FAILURE }
            }
        }
        "serve" => {
            let port = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(PORT);
            match serve(port) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => { eprintln!("{}", e); ExitCode::FAILURE }
            }
        }
        _ => {
            eprintln!("commands: demo | build <file.json> | grafico [out] | serve [port] | --version");
            ExitCode::from(2)
        }
    }
}

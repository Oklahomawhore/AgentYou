use std::path::PathBuf;
use yourself_server::service::{app_router, App};

#[tokio::main]
async fn main() {
    if let Err(error) = run().await {
        eprintln!("AgentYou: {error}");
        std::process::exit(1);
    }
}
async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut port = 4317u16;
    let mut data_dir = PathBuf::from(".local");
    let mut context = None;
    let mut fork = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--port" if i + 1 < args.len() => {
                port = args[i + 1].parse()?;
                i += 2;
            }
            "--data-dir" if i + 1 < args.len() => {
                data_dir = PathBuf::from(&args[i + 1]);
                i += 2;
            }
            "--context" if i + 1 < args.len() && context.is_none() && fork.is_none() => {
                context = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--fork-from" if i + 1 < args.len() && context.is_none() && fork.is_none() => {
                fork = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--context" | "--fork-from" => {
                return Err("Supply one path for either --context or --fork-from, once.".into());
            }
            "--version" => {
                println!("AgentYou {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--help" => {
                println!(
                    "yourself-server [--version] [--port 4317] [--data-dir .local] [--context personal.md | --fork-from instance-dir]\n--context copies one UTF-8 .md or .txt file.\n--fork-from copies current memories, completed chats, directions and preferences from a local instance.\nBoth need a fresh data directory and start with cloud calls disabled. Omit both to reopen. Listens on 127.0.0.1 only."
                );
                return Ok(());
            }
            _ => return Err("Unknown argument; use --help".into()),
        }
    }
    let listener = tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port)).await?;
    let actual_port = listener.local_addr()?.port();
    if let Some(source) = context {
        let count = yourself_server::bootstrap::seed(&data_dir, &source)?;
        println!("Saved {count} local context fragment(s). External model calls are off.");
    }
    if let Some(source) = fork {
        let (memories, messages) = yourself_server::bootstrap::fork(&data_dir, &source)?;
        println!("Forked {memories} memories and {messages} historical messages. No keys, channels or jobs were copied. External model calls are off.");
    }
    let app = App::open(&data_dir, actual_port).await?;
    let feishu = yourself_server::feishu::start(app.clone());
    let weixin = yourself_server::weixin::start(app.clone());
    let heartbeat = yourself_server::heartbeat::start(app.clone());
    println!("AgentYou is ready at http://127.0.0.1:{actual_port}");
    axum::serve(listener, app_router(app.clone()))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    feishu.abort();
    weixin.abort();
    heartbeat.abort();
    app.mind.shutdown().await?;
    Ok(())
}

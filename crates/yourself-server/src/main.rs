use std::{
    env,
    io::{self, Read},
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use yourself_server::{
    journal::{self, Journal},
    model::Models,
    tick,
    world::World,
    Result,
};

const USAGE: &str = r#"AgentYou · a process with its own journal

Run    agentyou (--local MODEL [--port 1234] [--system-one MODEL PORT] [--schema] | --teamo)
                [--web] [--once] [--data-dir DIR] [--context FILE | --fork-from DIR [--fork-at STEP]]
Read   agentyou (--journal | --work STEP) [--data-dir DIR]

A fresh process needs no task. Leave it running or use --once for one due turn.
The default directory is .local/life. No HTTP listener or message channel.
--local uses http://127.0.0.1:PORT/v1/chat/completions.
--schema requests a JSON Schema for each local writer decision.
--system-one asks a second local model at /v1/systemone whether to continue,
        change direction or rest. Give its model name and loopback port.
--teamo sends history excerpts to TeamoRouter using TEAMOROUTER_API_KEY.
        JEV_MODEL and LLM_MODEL override jev-1.14.0 and deepseek-flash.
--web   enables public Wikipedia reads, including model-chosen search terms.
--context copies a short UTF-8 background once. Use only non-sensitive text.
--fork-from copies the recorded history to a new directory. No model keys.
--fork-at STEP copies only steps 1 through STEP. The fork chooses STEP + 1.
--journal prints completed turns as JSON Lines. --work prints one edition.
Stop with Ctrl+C. Resume with the same directory and no origin flags."#;

fn now() -> Result<i64> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_secs()
        .try_into()?)
}

fn origin(path: &Path) -> Result<String> {
    if !path.is_file()
        || path.is_symlink()
        || !matches!(
            path.extension().and_then(|s| s.to_str()),
            Some("txt" | "md")
        )
    {
        return Err("provide a regular UTF-8 .txt or .md file".into());
    }
    let mut text = String::new();
    std::fs::File::open(path)?
        .take(16_385)
        .read_to_string(&mut text)?;
    if text.trim().is_empty() || text.len() > 16_384 || text.contains('\0') {
        return Err("background must contain 1 to 16384 bytes of text".into());
    }
    Ok(text)
}

#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        eprintln!("AgentYou: {e}");
        std::process::exit(1);
    }
}

async fn run() -> Result<()> {
    let mut args = env::args().skip(1).peekable();
    if args.peek().is_none() {
        println!("{USAGE}");
        return Ok(());
    }
    let mut directory = PathBuf::from(".local/life");
    let (mut context, mut parent, mut fork_at) = (None, None, None);
    let (mut local, mut port, mut system_one) = (None, None, None);
    let mut schema = false;
    let (mut hosted, mut web, mut once) = (false, false, false);
    let (mut journal, mut work) = (false, None);
    let mut seen = std::collections::HashSet::new();
    while let Some(flag) = args.next() {
        if !seen.insert(flag.clone()) {
            return Err("repeated option".into());
        }
        let mut value = || {
            args.next()
                .filter(|v| !v.starts_with("--") && !v.is_empty())
                .ok_or("missing argument")
        };
        match flag.as_str() {
            "--version" => {
                println!("AgentYou {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(());
            }
            "--data-dir" => directory = PathBuf::from(value()?),
            "--context" => context = Some(PathBuf::from(value()?)),
            "--fork-from" => parent = Some(PathBuf::from(value()?)),
            "--fork-at" => fork_at = Some(value()?.parse::<i64>()?),
            "--local" => local = Some(value()?),
            "--port" => port = Some(value()?.parse::<u16>()?),
            "--system-one" => system_one = Some((value()?, value()?.parse::<u16>()?)),
            "--schema" => schema = true,
            "--teamo" => hosted = true,
            "--once" => once = true,
            "--web" => web = true,
            "--journal" => journal = true,
            "--work" => work = Some(value()?.parse::<i64>()?),
            _ => return Err("unknown option, see --help".into()),
        }
    }
    if journal || work.is_some() {
        if journal == work.is_some() || seen.len() > 1 + usize::from(seen.contains("--data-dir")) {
            return Err("use only --journal or --work with an optional data directory".into());
        }
        return journal::print(&directory, work, &mut io::stdout().lock());
    }
    let mut models = match (local, hosted, system_one) {
        (Some(model), false, None) => Models::local(port.unwrap_or(1234), &model)?,
        (Some(model), false, Some((choice, choice_port))) => {
            Models::local_pair(port.unwrap_or(1234), &model, choice_port, &choice)?
        }
        (None, true, None) if port.is_none() => Models::teamo(
            env::var("TEAMOROUTER_API_KEY")
                .map_err(|_| "set TEAMOROUTER_API_KEY for hosted inference")?,
            env::var("JEV_MODEL").unwrap_or_else(|_| "jev-1.14.0".into()),
            env::var("LLM_MODEL").unwrap_or_else(|_| "deepseek-flash".into()),
        )?,
        (_, _, Some(_)) => return Err("--system-one requires --local without --teamo".into()),
        _ => return Err("choose --local MODEL or --teamo, see --help".into()),
    };
    if schema {
        models = models.with_schema()?;
    }
    let world = World::new(web)?;
    let seed = context.as_deref().map(origin).transpose()?;
    let history = Journal::open_at(&directory, seed.as_deref(), parent.as_deref(), fork_at)?;
    let running = async {
        loop {
            if let Some(turn) = tick(&history, &world, &models, now()?).await? {
                println!("{}", serde_json::to_string(&turn)?);
                if once && turn.outcome["kind"] == "failed" {
                    return Err("turn failed, see the journal".into());
                }
            }
            if once {
                return Ok(());
            }
            let delay = (history.due()? - now()?).clamp(1, 60);
            tokio::time::sleep(Duration::from_secs(delay as u64)).await;
        }
    };
    tokio::select! {done=running=>done, signal=tokio::signal::ctrl_c()=>{signal?;Ok(())}}
}

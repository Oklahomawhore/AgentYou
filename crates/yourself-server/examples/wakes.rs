//! Short, accelerated observation. Only the clock is advanced by this example.
//! The regular executable always uses system time. There is no hosted mode here.
use std::{
    env,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use yourself_server::{journal::Journal, model::Models, tick, world::World, Result};

#[tokio::main]
async fn main() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let [model, port, start, options @ ..] = args.as_slice() else {
        return Err("expected MODEL PORT START_UNIX_SECONDS [--web]".into());
    };
    if !options.is_empty() && options != ["--web"] {
        return Err("only --web is supported".into());
    }
    let models = Models::local(port.parse()?, model)?;
    let world = World::new(!options.is_empty())?;
    let end = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())?;
    let mut at = start.parse::<i64>()?;
    if !(0..=end).contains(&at) {
        return Err("use a past start time".into());
    }
    eprintln!("Accelerated clock. Up to eight wakes. A fresh temporary journal.");
    let tmp = tempfile::tempdir()?;
    for _ in 0..8 {
        // Reopen every time so the next decision can rely only on persisted state.
        let history = Journal::open(tmp.path(), None, None)?;
        let turn = tick(&history, &world, &models, at)
            .await?
            .ok_or("expected a wake")?;
        println!("{}", serde_json::to_string(&turn)?);
        at = turn.next_at;
        if at > end {
            break;
        }
        if world.online() {
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    }
    Ok(())
}

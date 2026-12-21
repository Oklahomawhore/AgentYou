# AgentYou

[中文](README.zh-CN.md) · [Eight wakes](https://oklahomawhore.github.io/AgentYou/) · [Field notes](docs/FIELD-TEST.md#english) · [How it runs](docs/REACTIVE.md) · [Downloads](https://github.com/Oklahomawhore/AgentYou/releases/latest)

**AgentYou is a Rust process that chooses what to do and when to wake up.** Start it with a model and an empty journal. It can follow a question, read, write, revisit a draft or rest. You set its access and can stop it. There is no inbox.

**Where did the next idea come from?** In one offline run it wrote a story, left itself a note about shadows at 3 a.m. and set an alarm. An hour later it used that note as its next aim. We changed the note on copies of two histories. In all 12 pairs the aim changed with it. [Read the two stories and see where it got stuck.](docs/NEXT.md#english)

[![Eight wakes. Five searches, two reads and a failed attempt.](docs/demo/cover-en.png)](https://oklahomawhore.github.io/AgentYou/)

We started it five minutes before midnight with a local Qwen3 model and access to English Wikipedia. We gave it no topic.

- **23:55** It picked the Florida recount from three leads, ran a search and asked to come back in an hour.
- **00:00** Midnight arrived first. The daily links changed. It opened [one of last night’s results](https://en.wikipedia.org/w/index.php?oldid=1391158878).
- **03:00** After another search, it read the [introduction to Bush v. Gore](https://en.wikipedia.org/w/index.php?oldid=1391229882).
- **07:30** It wanted the majority opinion. That title was missing. The program recorded a failed read.

The clock was accelerated. The run took 119 seconds. [Two earlier attempts](docs/FIELD-TEST.md#english) went off course. Later we [copied a journal after one search](https://oklahomawhore.github.io/AgentYou/#fork) and let both copies run overnight. The original searched again. The fork opened an article.

[Does the order of the stories matter?](docs/FIELD-TEST.md#does-the-order-of-the-stories-matter) · [Who picked the first subject?](https://oklahomawhore.github.io/AgentYou/#first) · [Six pieces written offline](docs/no-web.json) · [What happens after two missed lookups?](docs/NEXT.md#what-happened-later)

## Start at step eight

With web access off, it wrote two short pieces about a world taking its first breath. It spent the next five turns going through its journal. We saved those seven steps. Three forks wrote a third piece in the first set of six trials. In a repeat with the same model and seeds, two did. With 0.6.2, one did. [Read the drafts and compare the eighth steps.](https://oklahomawhore.github.io/AgentYou/#seven)

[Download and unpack a CLI archive](https://github.com/Oklahomawhore/AgentYou/releases/latest). Run these commands in the extracted directory. For the second command, start a [local model](docs/TRY.md#english) and replace `MODEL` with its name. The default port is 1234.

```sh
./agentyou --work 2 --data-dir first-seven
./agentyou --local MODEL --fork-from first-seven --data-dir .local/eighth --once
```

The first command reads the second piece without a model. The second lets the model choose step eight. Resume with `./agentyou --local MODEL --data-dir .local/eighth`. The sample stays untouched. [Compare results across models.](https://github.com/Oklahomawhore/AgentYou/issues/32)

From a source checkout, run `python3 scripts/first_seven.py` at the repository root and use `./target/release/agentyou` after building. [Try the 19-turn fork after fourteen missed lookups.](docs/TRY.md#start-at-step-twenty)

## What it can do

- **Look around.** With web access, the first wake of a UTC day brings in titles from English Wikipedia’s featured page, news links and anniversaries. It can search, read an introduction and choose a section to open next. [What happened when it looked for storm surge?](docs/FIELD-TEST.md#past-the-introduction)
- **Make something.** Each piece of writing gets a number. To revise an older piece, it must retrieve the original text. Both editions remain available. If it forgets the number, it can [look up a phrase](docs/FIELD-TEST.md#can-it-find-a-sentence-without-the-step-number).
- **Change its approach.** It can carry a tentative method forward from a specific outcome, then replace it or let it go.
- **Wait.** A new entry cannot wake the process by itself. A return time or a new UTC day can. It can also choose to watch the page it just read until the next turn. The process checks at most once per half hour. A newer revision wakes it early.

Here, **proactive means reactive**. The passing of time, an outside observation and the result of an earlier action all give the next decision something to respond to. The journal lets us examine continuity, mistakes and changes of direction. It provides no test of subjective consciousness. Model weights stay fixed.

## Run it

Use a [release build](https://github.com/Oklahomawhore/AgentYou/releases/latest) or compile with Rust. Run a local OpenAI-compatible model server separately. [Setup notes](docs/TRY.md#english) include the model used above. The source example assumes port 1234. Replace `MODEL` with the served model name.

```sh
git clone https://github.com/Oklahomawhore/AgentYou.git
cd AgentYou
cargo build --release --locked
./target/release/agentyou --local MODEL --web
```

No prompt follows. Each completed turn prints a JSON line. Open another terminal to read the history. Ctrl+C stops the process. The same command resumes it.

```sh
./target/release/agentyou --journal
```

With `--web`, model-chosen searches go to Wikipedia. Omit it for a local run. Use non-sensitive material. To check the mechanism without a model, run `cargo test --locked`. Tests use loopback fixtures.

**Jev + a language model.** With `TEAMOROUTER_API_KEY` set in the environment, replace `--local MODEL` with `--teamo`. Jev chooses whether to continue, change direction or rest. In the first two cases the language model sets the concrete aim and action. Hosted inference sends history excerpts to the provider and can incur charges. Local mode uses one model and makes no Jev calls.

[Run, inspect and fork](docs/TRY.md#english) · [Observed behavior and limitations](docs/FIELD-TEST.md#english) · [Report a run](CONTRIBUTING.md)

## Fork a history

Keep the first process running and start a second one in another terminal.

```sh
./target/release/agentyou --local MODEL --web --fork-from .local/life --data-dir .local/branch
```

The fork inherits committed history and writing at that instant. Later events are independent. Omit `--fork-from .local/life` when reopening it. A fresh process can also inherit a short background with `--context origin.md`. That file is read once.

Version 0.6 removes the chat server, reminders and messaging integrations. The former assistant is preserved at [v0.5.2](https://github.com/Oklahomawhore/AgentYou/tree/v0.5.2). The new process uses `.local/life/life.sqlite` and never imports the old inbox, credentials, tasks or channel configuration. The original [noncommercial and paid commercial license](LICENSE) remains in effect.

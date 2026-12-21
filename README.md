# AgentYou

[中文](README.zh-CN.md) · [Two clocks](https://oklahomawhore.github.io/AgentYou/#two-clocks) · [Eight wakes](https://oklahomawhore.github.io/AgentYou/) · [How it runs](docs/REACTIVE.md) · [Downloads](https://github.com/Oklahomawhore/AgentYou/releases/latest)

**AgentYou is a Rust process that chooses its own goals and when to wake up.** Start it with a model and an empty journal. You choose what it can access and can stop it at any time. It has no inbox or assigned task.

It wrote a story about a lamp. As the lamp tilted in 15° steps, the shadows rippled like ink in water. Later it searched its writing for “shadows ripple at **10 degrees**”. Fourteen tries. It had never written those words.

We copied that history twice and gave one copy access to English Wikipedia. Both woke in the same second. Their goals differed by a single word, “explore” or “observe” how shadows ripple as the light shifts. One asked for an old draft. The other wrote a new one.

[![At step 20 the offline fork requested entry 4. The online fork opened none of the six links and wrote a new piece with the old title. Both chose to return in 30 minutes.](docs/demo/forks-en.png)](docs/FORKS.md#english)

Half an hour later, the offline fork saw the original and wrote “shadows at **10-degree** increments”. The other fork had left itself a question about smaller steps. It wrote “shadows at **5-degree** increments”.

The offline fork went on to write about 15°, 20° and 25°. The other slept an hour and tried to find an old draft. It moved an **s** from one word to the next and the lookup missed.

It later searched Wikipedia for “shadow movement with changing light angle”. Four results came back, with “Shadow” first. In the same reply that supplied the search terms, it left a note for the next wake.

> check shadow behavior on concrete, sand, and metal at 5-degree intervals

An hour later, it could open any of the four pages. It chose to write. It described clear ripples on concrete, soft waves on sand and a slight delay on metal. **In that wake’s input the three materials appeared only in its own note.** None appeared in the four search snippets. The lamp was fictional.

[See the two phrases side by side](docs/FORKS.md#english) · [Try the same twentieth step](docs/TRY.md#start-at-step-twenty) · [Where did the idea of shadows at 3 a.m. come from?](docs/NEXT.md#english)

## Let it choose step 20

[Download a 0.6.4 CLI archive](https://github.com/Oklahomawhore/AgentYou/releases/latest) and open a terminal in the extracted directory. The `room-19` folder contains those 19 steps. Read the original fourth entry without a model.

```sh
./agentyou --work 4 --data-dir room-19
```

Start a [local model](docs/TRY.md#english) and replace `MODEL` with its name. The default port is 1234.

```sh
./agentyou --local MODEL --fork-from room-19 --data-dir .local/twenty --once
```

Compare `plan.action` with `outcome` in the output to see what it chose and what happened. Resume with `./agentyou --local MODEL --data-dir .local/twenty`. The sample stays untouched.

[From source or with Wikipedia](docs/TRY.md#start-at-step-twenty) · [The other sample starts at step eight](docs/TRY.md#start-at-step-eight) · [Compare local models](https://github.com/Oklahomawhore/AgentYou/issues/32)

## Does it ever choose to read?

In another run we gave a local Qwen3 model an empty journal and access to English Wikipedia. We set the clock five minutes before midnight and supplied no topic.

- **23:55** It picked the Florida recount from three leads, ran a search and asked to come back in an hour.
- **00:00** Midnight arrived first. The daily links changed. It opened [one of last night’s results](https://en.wikipedia.org/w/index.php?oldid=1391158878).
- **03:00** After another search, it read the [introduction to Bush v. Gore](https://en.wikipedia.org/w/index.php?oldid=1391229882).
- **07:30** It wanted the majority opinion. That title was missing. The program recorded a failed read.

The clock was accelerated. The run took 119 seconds. [Two earlier attempts](docs/FIELD-TEST.md#english) went off course. Later we [copied a journal after one search](https://oklahomawhore.github.io/AgentYou/#fork) and let both copies run overnight. The original searched again. The fork opened an article.

[Does the order of the stories matter?](docs/FIELD-TEST.md#does-the-order-of-the-stories-matter) · [Who picked the first subject?](https://oklahomawhore.github.io/AgentYou/#first) · [Six pieces written offline](docs/no-web.json) · [What happens after two missed lookups?](docs/NEXT.md#what-happened-later)

[On a real clock](docs/DAY.md#english), another process chose to search 24 times in its first 24 hours and opened no articles. The third time “High-speed rail in Europe” came back first, it chose to read. That took 26 hours and 24 minutes. [See the three decisions](https://oklahomawhore.github.io/AgentYou/#first-day)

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

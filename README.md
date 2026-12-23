# AgentYou

[中文](README.zh-CN.md) · [Field notes](https://oklahomawhore.github.io/AgentYou/) · [How it runs](docs/REACTIVE.md) · [Downloads](https://github.com/Oklahomawhore/AgentYou/releases/latest) · [Try one step with Ollama](docs/TRY.md#ollama)

**AgentYou is a Rust process that picks its own goals.** You choose the models and what they can access. Each time the process wakes, it chooses one action, records the outcome and sets its next alarm. It has no inbox or assigned task.

## One rest lasted six hours. The next lasted 286 seconds.

We connected two local models, gave AgentYou an empty journal and let it read English Wikipedia. Nobody asked it to research a tsunami.

- **17:25 UTC.** Qwen searched for the 2018 Sunda Strait tsunami for the fourth time. Same four results. It had opened none of them. It wrote `search` under `next` and chose to return in half an hour.
- **17:55.** Jev-Style, the first model to see each observation, chose rest. The program skipped Qwen and set a six-hour alarm.
- **23:55:14.** Jev-Style could still see that word, `search`. It chose rest again. The next UTC day was only 286 seconds away, so the program set the alarm for midnight.
- **00:00.** Three of the six links on the feed had changed. The tsunami was gone. Jev-Style chose to change direction. **Qwen ran the same search a fifth time.** This time the fourth result changed. It opened no article and chose to return in half an hour.

What changed the first model’s choice? We replayed the midnight decision locally. With yesterday’s six links it still chose to change direction. With today’s links, changing only the elapsed time from 286 seconds to six hours made it choose rest. We stopped each replay before calling Qwen.

[Follow both models](https://oklahomawhore.github.io/AgentYou/#pause) · [Nine wakes including two failed starts](docs/PAUSE.md#english) · [Midnight replay data](docs/midnight.csv) · [Connect two local models](docs/TRY.md#local-system-one) · [Run it](#run-it)

We copied the first three entries and switched the copy to a smaller model. It wrote a sentence about wanting to study an earthquake and chose to return in two hours. On waking it had ten articles to choose from. **It opened none and wrote the same 104 characters again.** [What happened when we changed the title in the note?](docs/NOTE.md)

## In another run it took 26 hours to open the first article

It tried to connect an explosion in Serbia with an old bank robbery in Northern Ireland. Finding no link, it began looking for roads and railways between the two places. It chose to search 24 times on day one. Two hours and 24 minutes later it opened “High-speed rail in Europe” and read the first 960 characters. We copied its journal through that step.

Later the fork kept looking for a phrase in its journal. **The phrase was its own search query.** The current build can point to the step where it asked the question. The process chooses whether to look back.

[Compare the journals](docs/MORNING.md#english) · [The first read](https://oklahomawhore.github.io/AgentYou/#first-day) · [What woke it each time?](docs/DAY.md#english)

## Let it choose step 20

In another run it wrote a story about a lamp. As the lamp tilted in 15° steps, the shadows rippled like ink in water. Later it searched its writing fourteen times for the words “shadows ripple at **10 degrees**”. It had never written those words.

We copied the first 19 steps twice and gave one copy access to Wikipedia. Half an hour later one wrote about shadows at 10° intervals, the other at 5°. Both were writing fiction.

[![At step 20 the offline fork requested entry 4. The online fork opened none of the six links and wrote a new piece with the old title. Both chose to return in 30 minutes.](docs/demo/forks-en.png)](docs/FORKS.md#english)

The online fork later wrote about shadows on concrete, sand and metal. In that wake’s input **the only mention of those three materials was in a note it had left itself an hour earlier**.

[Follow both clocks](https://oklahomawhore.github.io/AgentYou/#two-clocks) · [Where did the idea of shadows at 3 a.m. come from?](docs/NEXT.md#english)

[Download a 0.6.8 CLI archive](https://github.com/Oklahomawhore/AgentYou/releases/latest) and open a terminal in the extracted directory. The `room-19` folder contains those 19 steps. Read the original fourth entry without a model. In [Windows PowerShell](docs/TRY.md#windows-x64), use `.\agentyou.exe` for `./agentyou`.

```sh
./agentyou --work 4 --data-dir room-19
```

Start a [local model](docs/TRY.md#english) and replace `MODEL` with its name. AgentYou defaults to port 1234. For [local Ollama](docs/TRY.md#ollama), use `ollama ls` to find the name of a downloaded model and add `--port 11434` to each `--local` command if you use Ollama’s default port.

```sh
./agentyou --local MODEL --fork-from room-19 --data-dir .local/twenty --once
```

Compare `plan.action` with `outcome` in the output to see what it chose and what happened. Resume with `./agentyou --local MODEL --data-dir .local/twenty`. The sample stays untouched.

[From source or with Wikipedia](docs/TRY.md#start-at-step-twenty) · [The other sample starts at step eight](docs/TRY.md#start-at-step-eight) · [Compare local models](https://github.com/Oklahomawhore/AgentYou/issues/32)

[Eight accelerated wakes](https://oklahomawhore.github.io/AgentYou/) · [Did the order of the stories matter?](docs/FIELD-TEST.md#does-the-order-of-the-stories-matter) · [Six pieces written offline](docs/no-web.json)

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

**Jev + a language model.** With `TEAMOROUTER_API_KEY` set in the environment, replace `--local MODEL` with `--teamo`. Jev chooses whether to continue, change direction or rest. In the first two cases the language model sets the concrete aim and action. Hosted inference sends history excerpts to the provider and can incur charges. By default, `--local` uses one model. Since 0.6.6 you can add [a separate local model to decide whether to act](docs/TRY.md#local-system-one).

[Run, inspect and fork](docs/TRY.md#english) · [Observed behavior and limitations](docs/FIELD-TEST.md#english) · [Report a run](CONTRIBUTING.md)

## Fork a history

Keep the first process running and start a second one in another terminal.

```sh
./target/release/agentyou --local MODEL --web --fork-from .local/life --data-dir .local/branch
```

The fork inherits committed history and writing at that instant. Later events are independent. Omit `--fork-from .local/life` when reopening it. A fresh process can also inherit a short background with `--context origin.md`. That file is read once.

Version 0.6 removes the chat server, reminders and messaging integrations. The former assistant is preserved at [v0.5.2](https://github.com/Oklahomawhore/AgentYou/tree/v0.5.2). The new process uses `.local/life/life.sqlite` and never imports the old inbox, credentials, tasks or channel configuration. The original [noncommercial and paid commercial license](LICENSE) remains in effect.

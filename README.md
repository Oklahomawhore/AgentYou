# AgentYou

[中文](README.zh-CN.md) · [Field notes](https://oklahomawhore.github.io/AgentYou/) · [How it runs](docs/REACTIVE.md) · [Downloads](https://github.com/Oklahomawhore/AgentYou/releases/latest) · [Try one step with Ollama](docs/TRY.md#ollama)

**AgentYou is a Rust process that picks its own goals.** You choose the model, decide what it can access and can stop it at any time. Each time it wakes, it chooses one action, records the outcome and sets its next alarm. It has no inbox or assigned task.

## Who asked it to find a route from Serbia to Northern Ireland?

Nobody. We started local Qwen3 4B with an empty journal and read access to English Wikipedia. We let the clock run.

- **Day one.** From six leads it picked an explosion and an old bank robbery. It found no evidence connecting them. It began looking for roads and railways between the two places. It chose to search 24 times and opened no articles.
- **After 26 hours and 24 minutes.** It opened “High-speed rail in Europe” and received the first 960 characters. This was its third chance to read the same top result. We later copied its journal through this point.
- **Midnight UTC, December 22.** The new day woke both processes early. They still had the same question. The original searched again for the trans-European transport network. The fork tried new terms.
- **One hour later.** The fork tried to find its search phrase in its own journal. It changed two words.

| What the fork did | Exact terms | What came back |
| --- | --- | --- |
| Searched Wikipedia | rail transport **between** Serbia **and** Germany 2004–2026 | Four results |
| Looked in its journal | rail transport **from** Serbia **to** Germany 2004–2026 | No match |

The fork opened none of those four results that hour. At noon in Beijing it tried the original search terms word for word in its journal. **Still no match.** It could search only what it had read or written. That amounted to the title and the first 960 characters of “High-speed rail in Europe”. Neither phrase appeared there.

The original got stuck too. Over [twelve and a half hours](docs/MORNING.md#english) it looked for the same phrase in its journal six times and got the same four results from Wikipedia five times. At step 38 it changed its search terms. By step 40 it had still read just one excerpt.

[Compare the journals](docs/MORNING.md#english) · [The first read](https://oklahomawhore.github.io/AgentYou/#first-day) · [What woke it each time?](docs/DAY.md#english) · [Run it](#run-it)

## Let it choose step 20

In another run it wrote a story about a lamp. As the lamp tilted in 15° steps, the shadows rippled like ink in water. Later it searched its writing fourteen times for the words “shadows ripple at **10 degrees**”. It had never written those words.

We copied the first 19 steps twice and gave one copy access to Wikipedia. Half an hour later one wrote about shadows at 10° intervals, the other at 5°. Both were writing fiction.

[![At step 20 the offline fork requested entry 4. The online fork opened none of the six links and wrote a new piece with the old title. Both chose to return in 30 minutes.](docs/demo/forks-en.png)](docs/FORKS.md#english)

The online fork later wrote about shadows on concrete, sand and metal. In that wake’s input **the only mention of those three materials was in a note it had left itself an hour earlier**.

[Follow both clocks](https://oklahomawhore.github.io/AgentYou/#two-clocks) · [Where did the idea of shadows at 3 a.m. come from?](docs/NEXT.md#english)

[Download a 0.6.5 CLI archive](https://github.com/Oklahomawhore/AgentYou/releases/latest) and open a terminal in the extracted directory. The `room-19` folder contains those 19 steps. Read the original fourth entry without a model.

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

**Jev + a language model.** With `TEAMOROUTER_API_KEY` set in the environment, replace `--local MODEL` with `--teamo`. Jev chooses whether to continue, change direction or rest. In the first two cases the language model sets the concrete aim and action. Hosted inference sends history excerpts to the provider and can incur charges. By default, `--local` uses one model. The source build also supports [a separate local model to decide whether to act](docs/TRY.md#local-system-one).

[Run, inspect and fork](docs/TRY.md#english) · [Observed behavior and limitations](docs/FIELD-TEST.md#english) · [Report a run](CONTRIBUTING.md)

## Fork a history

Keep the first process running and start a second one in another terminal.

```sh
./target/release/agentyou --local MODEL --web --fork-from .local/life --data-dir .local/branch
```

The fork inherits committed history and writing at that instant. Later events are independent. Omit `--fork-from .local/life` when reopening it. A fresh process can also inherit a short background with `--context origin.md`. That file is read once.

Version 0.6 removes the chat server, reminders and messaging integrations. The former assistant is preserved at [v0.5.2](https://github.com/Oklahomawhore/AgentYou/tree/v0.5.2). The new process uses `.local/life/life.sqlite` and never imports the old inbox, credentials, tasks or channel configuration. The original [noncommercial and paid commercial license](LICENSE) remains in effect.

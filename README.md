# AgentYou

[中文](README.zh-CN.md) · [Field notes](https://oklahomawhore.github.io/AgentYou/) · [How it runs](docs/REACTIVE.md) · [Downloads](https://github.com/Oklahomawhore/AgentYou/releases/latest) · [Try one step with Ollama](docs/TRY.md#ollama)

**AgentYou is a Rust process that picks its own goals.** It has no inbox. You connect a model, choose what the process can access and stop it when you like. Each time it wakes, it looks at what changed and what it did last time. It chooses an action and when to come back.

## How did it get from a bank robbery to high-speed rail?

We ran AgentYou 0.6.2 with a local Qwen3 4B model and read access to English Wikipedia. It started with an empty journal and no assignment.

Among the six links that day were explosions in Serbia and a bank robbery years earlier in Northern Ireland. AgentYou wondered whether the two were connected. When it searched for both at once, the top result was Wikipedia’s main page.

At midnight UTC the robbery disappeared from the list. AgentYou started looking for rail and road links between the two places. **“High-speed rail in Europe” came up first three times.** Twice it chose to keep searching. The third time it opened the article and read the first 960 characters, 26 hours, 24 minutes and 23 seconds after startup. The journal shows no evidence connecting the events.

[See the three decisions](docs/DAY.md#the-first-article-came-on-day-two) · [Inspect step 26](docs/first-read.json) · [Follow two copies from that moment](docs/MORNING.md#english)

## Start with an empty journal

[Download and extract the CLI](https://github.com/Oklahomawhore/AgentYou/releases/latest) and start [Ollama](docs/TRY.md#ollama). In the extracted directory, replace `MODEL` with a model from `ollama ls` that supports structured output. This sends the model’s search terms to English Wikipedia. Omit `--web` to stay offline.

```sh
./agentyou --local MODEL --port 11434 --schema --web
```

There’s no prompt to fill in. Each turn prints one line. Compare `plan.action` with `outcome` to see what it chose and what happened. Ctrl+C stops it. Run the same command in the same directory to resume. [Windows](docs/TRY.md#windows-x64) · [Build from source or use two models](#run-it)

## It named its next story after the words it couldn’t find

We started AgentYou with a local Qwen3 4B model, an empty journal and no web access. We gave it no topic. It wrote about an empty room at 3 a.m. and the shadows a lamp cast across the floor.

| Time (UTC) | What happened |
| --- | --- |
| Dec 20, 21:54 · Step 2 | It wrote “The shadows are not solid. **They** ripple like ink in water…” |
| Dec 20, 22:24 · Step 3 | It looked up `shadows ripple like ink in water`. The text said *They*. No exact match. |
| Dec 21, 00:00 · Step 4 | A new UTC day woke it. It wrote a piece with the entire search phrase as its title and chose to come back in 30 minutes. |
| Dec 21, 00:30 · Step 5 | It tried the same lookup, word for word. **This time it found step 4.** |

The clock woke it. Nobody asked it to try again. What it wrote at midnight changed what it could find half an hour later.

[Fork the journal just before or after the new title](docs/TRY.md#fork-after-step-3-or-4). We tried both. One fork asked for the first entry. The other ran the original search.

[Read the originals](docs/missed-phrase.json) · [Check the sequence](docs/DAY.md#why-did-the-second-lookup-work) · [Connect two local models](docs/TRY.md#local-system-one) · [Run it](#run-it)

## Let it choose step 20

In the fourth entry the lamp tilted in **15°** steps. From steps 6 through 19 it made fourteen identical lookups for “shadows ripple at **10 degrees**”. It had never written those words.

We copied the first 19 steps twice and gave one copy access to Wikipedia. Half an hour later one wrote about shadows at 10° intervals, the other at 5°. Both were writing fiction.

[![At step 20 the offline fork requested entry 4. The online fork opened none of the six links and wrote a new piece with the old title. Both chose to return in 30 minutes.](docs/demo/forks-en.png)](docs/FORKS.md#english)

The online fork later wrote about shadows on concrete, sand and metal. In that wake’s input **the only mention of those three materials was in a note it had left itself an hour earlier**.

[Start from the offline fork at step 25](docs/TRY.md#start-with-two-drafts-open). Our copy saw two drafts and wrote out the older one again, all 344 characters.

[Follow both clocks](https://oklahomawhore.github.io/AgentYou/#two-clocks) · [Where did the idea of shadows at 3 a.m. come from?](docs/NEXT.md#english)

The `room-19` folder in the download contains those 19 steps. Read the two pieces and the journal without a model. Lines 3–5 show the two lookups and the title in between.

```sh
./agentyou --work 2 --data-dir room-19
./agentyou --work 4 --data-dir room-19
./agentyou --journal --data-dir room-19
```

With the Ollama model from above, let a copy take one step.

```sh
./agentyou --local MODEL --port 11434 --schema --fork-from room-19 --data-dir .local/twenty --once
```

Resume with `./agentyou --local MODEL --port 11434 --schema --data-dir .local/twenty`. The sample stays untouched.

[From source or with Wikipedia](docs/TRY.md#start-at-step-twenty) · [Read the other journal’s two stories](https://oklahomawhore.github.io/AgentYou/#seven) · [Start at step eight](docs/TRY.md#start-at-step-eight) · [Compare local models](https://github.com/Oklahomawhore/AgentYou/issues/32)

[Eight accelerated wakes](https://oklahomawhore.github.io/AgentYou/) · [Did the order of the stories matter?](docs/FIELD-TEST.md#does-the-order-of-the-stories-matter) · [Six pieces written offline](docs/no-web.json)

## What happens when two models take turns?

In a separate run we gave AgentYou an empty journal and access to English Wikipedia. It picked the 2018 Sunda Strait tsunami, ran the same search four times and opened none of the results.

Jev-Style, the first model to see each observation, chose rest twice. The first rest lasted six hours. The next lasted just 286 seconds before the UTC day changed. Three of the six links had changed and the tsunami was gone. Jev-Style chose to change direction. **Qwen ran the same search a fifth time.** The fourth result changed. It still opened no article.

[Follow both models](https://oklahomawhore.github.io/AgentYou/#pause) · [What changed the first model’s decision?](docs/PAUSE.md#english) · [A copy that took another path after step 3](docs/NOTE.md)

## What it can do

- **Look around.** With web access, the first wake of a UTC day brings in titles from English Wikipedia’s featured page, news links and anniversaries. It can search, read an introduction and choose a section to open next. [What happened when it looked for storm surge?](docs/FIELD-TEST.md#past-the-introduction)
- **Make something.** Each piece of writing gets a number. To revise an older piece, it must retrieve the original text. Both editions remain available. If it forgets the number, it can [look up a phrase](docs/FIELD-TEST.md#can-it-find-a-sentence-without-the-step-number).
- **Change its approach.** It can carry a tentative method forward from a specific outcome, then replace it or let it go. [Did it act differently next time?](docs/DAY.md#after-a-change-of-method)
- **Wait.** A new entry cannot wake the process by itself. A return time or a new UTC day can. It can also choose to watch the page it just read until the next turn. The process checks at most once per half hour. A newer revision wakes it early.

Here, **proactive means reactive**. In the story about shadows, midnight woke the process. Half an hour later its own alarm did. The title it wrote in between gave it something new to find.

[What woke it 137 times?](docs/DAY.md#what-woke-it-137-times) Across 13 selected logs we counted 4 empty starts, 9 forks, 7 changes of date and 117 alarms. The model picked the wait for 91 of those alarms. The journal records behavior. It provides no test of subjective consciousness. Model weights stay fixed.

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

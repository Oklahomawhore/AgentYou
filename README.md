# AgentYou · 知微

[简体中文](README.zh-CN.md) · [Try the interactive demo](https://oklahomawhore.github.io/AgentYou/) · [How the loop works](docs/REACTIVE.md) · [License](LICENSE)

[![Rust and Python checks](https://github.com/Oklahomawhore/AgentYou/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/Oklahomawhore/AgentYou/actions/workflows/ci.yml)

**What can a personal agent do before you give it a task?**

AgentYou starts from a snapshot of the context you choose to share. As new information arrives, it can set a goal, prepare a draft, offer a suggestion or stay quiet. Start two instances from the same notes and their histories can diverge.

In the demo, all you know about a family photo is “July, at the ferry.” An old ticket suggests a place. When someone in the family remembers the scene differently, what should happen to the caption?

[![A personal note about a ferry ticket leads to a private draft that leaves the location unconfirmed. Open the interactive replay.](docs/demo/preview.png)](https://oklahomawhore.github.io/AgentYou/?lang=en&step=2)

[**Play the day**](https://oklahomawhore.github.io/AgentYou/) · [**Change one fact at the end**](https://oklahomawhore.github.io/AgentYou/?lang=en&step=7&branch=unknown)

The browser replay uses fictional notes and scripted model responses. It runs offline if you open [docs/index.html](docs/index.html) from a checkout. The [Rust test](crates/yourself-server/src/replay_test.rs) runs the same cases through the real observation loop, SQLite, goal runner and local chat. It checks both endings in both languages. No model key is needed.

## Start with your context

**Apple Silicon Mac** · [Download the command-line package on GitHub](https://github.com/Oklahomawhore/AgentYou/releases) and follow [the two-instance exercise](docs/TRY.md). The prebuilt executable has an ad hoc signature and no Apple notarization. You can also build from source.

**From source on macOS or Linux** · Use a recent stable Rust toolchain, Git and a native build toolchain. The local app uses Simplified Chinese. The browser replay is bilingual.

```sh
git clone https://github.com/Oklahomawhore/AgentYou.git
cd AgentYou
cargo run --locked -p yourself-server -- --context examples/personal.md --data-dir .local/album
```

Open [127.0.0.1:4317](http://127.0.0.1:4317). In **记忆** (Memory), search for **渡口** (ferry) in the example or add a new observation. Search runs locally without a model key. It can retrieve older active records beyond the latest 200 shown in the archive.

- **Start your own instance** with a sanitized UTF-8 `.md` or `.txt` file up to 2 MB and a fresh data directory. This is a one-time copy. The example is [a short family album note](examples/personal.md).
- **Resume** after Ctrl+C with `cargo run --locked -p yourself-server -- --data-dir .local/album`. Supplying `--context` again will refuse to overwrite the existing directory.
- **Run the replay test** from this repository with `cargo test --locked -p yourself-server --lib replay_a_day -- --nocapture`.

## Fork a running instance

While the first instance is still running, save a new observation in Memory. Run this in a second terminal.

```sh
cargo run --locked -p yourself-server -- --fork-from .local/album --data-dir .local/branch --port 4318
```

Open [the second instance](http://127.0.0.1:4318). The new observation is there. Add a different note to each instance and compare. Later edits and deletions stay on their own side. To reopen the branch, omit `--fork-from .local/album`.

The fork copies current memories, completed chats as history, working directions and preferences in one local snapshot. It starts with cloud calls off, a fresh workspace and no provider keys, connected accounts, delivery queue or running tasks. Text can still contain sensitive information. See [exactly what crosses the boundary](docs/REACTIVE.md#forking-an-existing-instance).

## Proactive = reactive

A message, an imported record, a tool result or a new public observation can all provide evidence for a decision. Direct requests enter immediately. Background checks compare observations to the previous SQLite cursor. Saving a draft or sending a reply cannot by itself trigger a new decision.

| Stage | What happens |
| --- | --- |
| Observe | Rust identifies the changes and retrieves relevant memories, recent interactions and work. The model sees a bounded selection. |
| Decide | Jev considers the evidence and can wait, draft privately, communicate, explore or choose delegated workspace work. |
| Act | A language model defines a concrete goal and produces a result. Jev checks completion. A private draft has no tools or message delivery. |
| Revise | New evidence can update retained memories, working directions and preferences. You can inspect records and remove a source. Model weights are unchanged. |

In the [quiet-day test](crates/yourself-server/src/tests.rs), 1,440 simulated minute checks with an ongoing direction and no new evidence produce one morning decision, 1,439 local skips and zero messages. This is a controlled test. Live feeds, conversations, context reviews and ongoing goals can cause additional calls.

## Connect live models

A new `--context` instance starts with the local channel and external model calls off. For autonomous decisions, open **设置** (Settings).

1. Under **连接模型服务**, select **TeamoRouter**, enter your own key and choose separate chat and decision models. The defaults are `deepseek-flash` and `jev-1.14.0`. Check [the provider's Jev guide](https://teamorouter.com/zh/docs/jev-api) for availability.
2. Review **工作边界** (Permissions) and **检查上下文变化** (Background checks) before enabling external model calls. Save, then add a note or start a conversation.
3. Open **活动记录** (Activity) to see goals, outputs and model calls. **设置** also shows what triggered each recent background decision.

**Privacy and cost.** The data directory can contain provider keys, personal notes, conversations, traces and output files. Keep it private. Enabling cloud calls can send relevant excerpts to the provider and incur charges, including for background work. There is no default daily call cap. Disabling web search does not disable the separate public context feeds. You can turn off the background loop in Settings.

OpenRouter is available for chat. The autonomous loop requires Jev on TeamoRouter. Optional browser search requires Node.js 22+ and Chrome/Chromium. The sandboxed Read, Write and Bash tools currently require macOS. Feishu and Weixin connections are optional.

## Contribute

A useful test case starts with three things. What was known, what changed, and what should the agent do or avoid? [Share a fictional case](https://github.com/Oklahomawhore/AgentYou/issues/new?template=context-case.md) or [run the development checks](CONTRIBUTING.md). Please keep personal records and credentials out of issues.

## License

[YourSelf Noncommercial and Paid Commercial License 1.0](LICENSE). Source available. Noncommercial use is free under the license. Commercial use requires separate paid written authorization.

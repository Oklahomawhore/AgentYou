# AgentYou · 知微

[简体中文](README.zh-CN.md) · [Try the interactive demo](https://oklahomawhore.github.io/AgentYou/) · [How the loop works](docs/REACTIVE.md) · [License](LICENSE)

[![Rust and Python checks](https://github.com/Oklahomawhore/AgentYou/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/Oklahomawhore/AgentYou/actions/workflows/ci.yml)

**A personal agent that can connect a change of plans to an earlier commitment.**

A few days ago you saved a note about Lin picking you up at nine on Saturday for the neighborhood book swap.

The organizer moves the event to Sunday at 2 pm. You paste the notice into AgentYou, tap **Save update**, and get on with your day.

The notice never mentions Lin. You never ask for a message. AgentYou finds your earlier note about the ride and leaves you **an unsent draft**. Here's a translation of what the model wrote in a local test.

> Lin, no need to pick me up at nine next Saturday morning. The neighborhood group says the book swap moved to Sunday at 2 pm, same place.

Edit the text in place, copy it and decide whether to send it. AgentYou didn't read the group chat or contact Lin.

[See the actual screen and all 11 cases](docs/FIELD-TEST.md#english), including a redundant note for the solo bike trip. This experiment used local Qwen for both roles. The hosted Jev setup remains untested in this run.

[**What changes if you planned to bike there alone?**](https://oklahomawhore.github.io/AgentYou/?lang=en&plan=solo)

[![Two notes and one unsent draft. Change the ride to a bike trip and compare the outcome.](docs/demo/plans-en.png)](https://oklahomawhore.github.io/AgentYou/?lang=en)

This example uses fictional notes and preset replies. In a live run, Jev considers new information alongside related memories and chooses an action. A language model sets a specific goal and writes the result. Doing nothing is also a valid outcome.

## Try it

[Open the interactive example](https://oklahomawhore.github.io/AgentYou/?lang=en) to switch plans, edit the draft and copy the text. No key needed. You can also open [docs/index.html](docs/index.html) offline.

**Apple Silicon Mac** · [Download the CLI on GitHub](https://github.com/Oklahomawhore/AgentYou/releases) and follow [the quick start](docs/TRY.md#english). The executable has an ad hoc signature and no Apple notarization.

**Build from source** on macOS or Linux with stable Rust, Git and a native build toolchain. The local app uses Simplified Chinese.

```sh
git clone https://github.com/Oklahomawhore/AgentYou.git
cd AgentYou
cargo run --locked -p yourself-server -- --context examples/ride.txt --data-dir .local/plans
```

1. Open [the app on 4317](http://127.0.0.1:4317). The [sample note](examples/ride.txt) about Lin’s ride is already there.
2. Paste “社区通知：下周六的换书会改到下周日下午两点，地点不变。” and choose **记下近况** (Save update). The neighboring **发送** (Send) button starts a chat.
3. **Without a model**, the app saves your note and looks for an older one with matching words on your machine. For a live decision, [connect the models](#connect-live-models) and leave the server running. It checks for changes once a minute by default. If it drafts a message, look for **知微写的草稿 · 未发送** in the conversation view. Edit the text and click **复制草稿** to copy it. Your edits stay on this page. Reloading or closing the draft restores the original.
4. Once you have sorted out the ride, click **标为已处理** (Handled) to put away the draft. You can restore it in **活动记录** (Activity). Neither copying nor closing a draft records a message as sent.

To start with your own material, pass a sanitized UTF-8 `.md` or `.txt` file up to 2 MB to `--context` and choose a fresh data directory. After Ctrl+C, resume the example with `cargo run --locked -p yourself-server -- --data-dir .local/plans`.

## Fork a running instance

Keep the first instance running. Open another terminal.

```sh
cargo run --locked -p yourself-server -- --fork-from .local/plans --data-dir .local/branch --port 4318
```

Open [the second instance](http://127.0.0.1:4318). The original plan and notice appear under **分身前的记录** (Before the fork). Save one new note on each side, then open **记忆** (Memory) in both.

| Where you save the note | What you type | What stays after a restart |
| --- | --- | --- |
| [Original](http://127.0.0.1:4317) | Lin can still drive on Sunday. We agreed on 1 p.m. | [Plan, notice and pickup time](docs/demo/fork-parent-zh.png) |
| [Fork](http://127.0.0.1:4318) | Lin works on Sunday. I'll bike to the swap. | [Plan, notice and bike trip](docs/demo/fork-child-zh.png) |

A person entered both updates. The screenshots show the Chinese app with model calls off. Each copy keeps its own later notes. To reopen the fork, omit `--fork-from .local/plans`.

The fork copies current memories, completed chats as history, working directions and preferences in one local snapshot. It starts with cloud calls off, a fresh workspace and no provider keys, connected accounts, delivery queue or running tasks. Text can still contain sensitive information. See [exactly what crosses the boundary](docs/REACTIVE.md#forking-an-existing-instance).

## Proactive = reactive

A message, an imported record, a tool result or a new public observation can all provide evidence for a decision. Direct requests enter immediately. Background checks compare observations to the previous SQLite cursor. Saving a draft or sending a reply cannot by itself trigger a new decision.

| Stage | What happens |
| --- | --- |
| Observe | Rust identifies the changes and retrieves relevant memories, recent interactions and work. The model sees a bounded selection. |
| Decide | Jev considers the evidence and can wait, draft privately, communicate, explore or choose delegated workspace work. |
| Act | A language model defines a concrete goal and produces a result. Jev checks completion. A private draft has no tools or message delivery. |
| Revise | A saved note can affect the decision while leaving long-term directions and preferences intact. New conversation or results from delegated work can prompt a review. Model weights are unchanged. |

In the [quiet-day test](crates/yourself-server/src/tests.rs), 1,440 simulated minute checks with an ongoing direction and no new evidence produce one morning decision, 1,439 local skips and zero messages. This is a controlled test. Live feeds, conversations, context reviews and ongoing goals can cause additional calls.

## Connect live models

A new `--context` instance starts with the local channel and external model calls off. For autonomous decisions, open **设置** (Settings).

1. Under **连接模型服务**, select **TeamoRouter**, enter your own key and choose separate chat and decision models. The defaults are `deepseek-flash` and `jev-1.14.0`. Check [the provider's Jev guide](https://teamorouter.com/zh/docs/jev-api) for availability.
2. Review **工作边界** (Permissions) and **检查上下文变化** (Background checks) before enabling external model calls. Save, then add a note or start a conversation.
3. Open **活动记录** (Activity) to see goals, outputs and model calls. **设置** also shows what triggered each recent background decision.

**Privacy and cost.** The data directory can contain provider keys, personal notes, conversations, traces and output files. Keep it private. Enabling cloud calls can send relevant excerpts to the provider and incur charges, including for background work. There is no default daily call cap. Public feeds are off by default, including after upgrading from a version with no feed preferences. In **设置**, opt in to news, trending topics or GitHub trending projects separately. Web search is a separate permission.

OpenRouter is available for chat. The autonomous loop requires Jev on TeamoRouter. Optional browser search requires Node.js 22+ and Chrome/Chromium. The sandboxed Read, Write and Bash tools currently require macOS. Feishu and Weixin connections are optional.

## Contribute

A useful test case starts with three things. What was known, what changed, and what should the agent do or avoid? [Share a fictional case](https://github.com/Oklahomawhore/AgentYou/issues/new?template=context-case.md) or [run the development checks](CONTRIBUTING.md). Please keep personal records and credentials out of issues.

## License

[YourSelf Noncommercial and Paid Commercial License 1.0](LICENSE). Source available. Noncommercial use is free under the license. Commercial use requires separate paid written authorization.

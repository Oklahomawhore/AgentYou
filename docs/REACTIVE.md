# What wakes AgentYou?

A direct message and a background change both reach the same [task selector](../crates/yourself-server/src/execution.rs). They have different obligations. A user turn enters the dialogue path immediately. In the background, Jev can choose `no_action` before a goal exists. An unchanged observation never reaches Jev.

## From a person's context to an independent goal

Lin is coming to pick you up for a book swap. Later, you paste a notice moving the event to Sunday. Choosing **记下近况** saves the text in your local memory. It does not submit a chat request. At the next eligible check, the host searches for related notes and can bring that earlier promise back into view. If Jev chooses **draft**, the language model can propose a goal such as helping Lin avoid a wasted trip and write a text in your voice. If you planned to cycle there on your own, the same notice might need no follow-up.

Suppose Lin offered you a lift to the pool that morning, and you planned to cycle to the book swap later. A change to the book swap gives you no reason to cancel the swim.

For a note-driven draft, the planner and writer get the latest excerpt, related earlier records, up to four recent user messages and other notes from this check. When there is no word match, they can still see recent personal notes from the general memory view. The host keeps old draft text out of the next decision. It retains a short history of proposed goals and their status so the agent can avoid repeating a suggestion.

When proposing a message to someone, the planner must name that person in a quote from one earlier sentence. The host checks that text against the records and displays the quote above the draft. If the planner quotes an earlier resolution, leaves the goal empty or cannot back up the recipient, the host can stop before writing. When the planner explicitly selects a personal document with no recipient, the writer gets separate instructions to summarize the facts for the user. It no longer receives the request to address someone by name. These checks can miss legitimate links across sentences. Matching a quote cannot establish that two plans are connected or that the model copied the time correctly. Check the text before using it.

When reviewing a background draft or message, Jev sees the observations given to the writer alongside its proposed text. There is no tool step to take. If the review fails, the host records a blocked goal in Activity, withholds the text and stops. It does not automatically ask the writer to try again. The local model call history can still contain the rejected text.

A draft has no tools. Its text is saved in a local Markdown file and Activity. The conversation view also shows the two most recent finished private drafts and recent notes as separate items. They do not enter the chat log or the delivery queue. You can edit the draft directly in the conversation and copy the current text. Those edits are local to the page. Refreshing or closing the draft discards them. The original draft stays in Activity. Only you can send it to Lin. A draft cannot trigger a new decision on its own. If cloud calls are enabled, selected text may still reach the model provider.

Marking a draft **标为已处理** (Handled) removes it from the conversation view and leaves it available in Activity. **恢复草稿** restores it. The status is visible in recent work on the next decision. Neither action starts a model call or means a message was sent.

Suppose you add “Lin already knows” while a draft or unsolicited message is still being generated. Before saving or delivering that text, the host checks for newer notes under the same lock used to save an update. If a note arrived, it cancels the unpublished result without a retry and leaves the note for the next check. Even an unrelated note can delay a result. This does not retract earlier messages or discard a draft that has already been saved.

[Try both plans](https://oklahomawhore.github.io/AgentYou/?lang=en) or run the [Rust replay](../crates/yourself-server/src/replay_test.rs). Both use preset replies. The test checks the observations, records and delivery behavior. [An experiment with a local model](FIELD-TEST.md#english) shows some of the decisions and mistakes a live run can produce.

## Optional public sources

News, trending topics and GitHub trends each have a checkbox in Settings. All three start off, including on upgrade from a profile with no feed choices. They are independent of web search. Disabling one stops future collection and excludes its cached snapshot from new observations. This leaves the local cache and previously saved outputs intact.

A personal note no longer starts weather or tide requests for a hard-coded city. The loop also no longer supplies an estimated lunar phase to the decision model. The time used for the daily check is unchanged.

## One starting point, independent histories

On macOS or Linux, pass a UTF-8 Markdown or text file on first launch. Use a new directory and a different port for each concurrent instance.

```sh
cargo run --locked -p yourself-server -- --context examples/personal.md --data-dir .local/one --port 4317
cargo run --locked -p yourself-server -- --context examples/personal.md --data-dir .local/two --port 4318
```

Run the two commands in separate terminals. Each instance stores a one-time copy of the supplied text in its own SQLite database and starts with no key, a local channel and model access off. Stop a server with Ctrl+C. To reopen it, use the same command without `--context examples/personal.md`. The source is never watched. The two instances can acquire different records even if they started with identical text.

This path copies up to 2 MB of text in 900-character fragments. It skips blank fragments and does no secret detection inside the text. Use a sanitized file. Hidden paths, symlinks, credential paths, invalid UTF-8 and existing destinations are rejected. Memory retrieval and the model window are bounded. If you later enable cloud models, relevant excerpts can be sent to the configured provider.

### Forking an existing instance

You can branch at a later point, while the source is running. Use a new directory outside the source instance.

```sh
cargo run --locked -p yourself-server -- --fork-from .local/one --data-dir .local/branch --port 4319
```

The source is opened read-only. One SQLite transaction captures its committed state. Unfinished writes stay with the original. A pending erasure blocks the copy until it completes.

| Copied once | Starts fresh |
| --- | --- |
| Active memories, current user and agent profiles, and source links between copied records, including links through omitted jobs | Superseded memory versions, source paths, skill library, workspace and files |
| Completed conversation turns and previous suggestions, labeled as history | Unfinished turns, jobs, action goals, call traces and delivery queues |
| Current long-, medium- and short-term directions and feedback weights | Credentials, channel bindings, settings, timers and feed subscriptions |

History is visible in chat and provides background. Old messages do not count as new feedback, pending replies or delivery requests. The loop can still consider an ongoing direction at the next daily check after enabling cloud calls. There is no sync. Removing information from one instance leaves copies in the other. A correction in memory does not rewrite historical chat. Sensitive text in a message or note stays sensitive. To share only a curated excerpt, start with `--context` instead.

Reopen with `--data-dir .local/branch --port 4319`. Use `cargo test --locked -p yourself-server --lib -- fork_` to check a fork while the original has an uncommitted write.

## How old records can matter today

A note about a ferry ticket can bring back the line on the back of an old photo. The loop uses up to three new personal note excerpts as search terms. Without a new note it uses the standing directions. Recent user messages supply a separate query. The search never uses raw headlines or tool responses as direct queries.

Local retrieval scans active memories, including records older than the latest 4,000. It ranks exact phrases first, then counts shared words and adjacent non-ASCII character pairs. More recent records win ties. Long passages are excerpted using overlapping windows. This is lexical matching. A paraphrase with no shared terms can be missed. The model window can omit results. The full source remains local until erased, and selected excerpts may go to the configured model provider.

In Memory, **查找** runs the same ranking over active records and returns up to 30 matches, with full source text available for inspection and deletion. The app keeps search input out of model calls, URLs and durable records. A search does not move the observation cursor. Records with no lexical match are excluded from search results and focused matches. The separate general context can still include recent records. Superseded versions and preference history remain separate from this search.

## The two checks

1. **Can the loop run?** Select TeamoRouter with a [versioned Jev decision model](https://teamorouter.com/zh/docs/jev-api) such as `jev-1.14.0` and a separate chat model. Older profiles keep the `jev` alias. If your provider requires a version, update that field in Settings. The host checks the loop switch, key, cloud permission, pause state, budget, active conversation and outstanding work. Direct replies and queued goals have their own paths.
2. **What changed?** A SQLite transaction advances the next check, stores the input cursor and records the reasons for an actual run. Checks with no changes increment one counter. They create no model traces, messages or new goals. If a decision fails after the transaction, the error remains visible. Check the activity and explicitly wake it again or wait for a new signal. This avoids replaying an ambiguous action.

| Signal | Evidence used by the host |
| --- | --- |
| `user` | A completed user message. An assistant reply cannot reinforce itself. |
| `note` | A user note, a retained manual submission or a retained item from a completed personal import. Superseded records are excluded. |
| `tool` | A tool result from user work. The dedicated goal executor already handles results of autonomous work. |
| `world` | A new headline or repository name from an enabled source relative to the previous snapshot. Title order, fetch timestamps and counts do not create events. A returning title may be considered new after it leaves a snapshot. |
| `direction` | A newly configured public topic or ongoing exploration goal. |
| `day` | The first check with a standing direction or horizon in a daily window starting at 08:00 in Shanghai. Missed days coalesce. |
| `manual` | An explicit wake request. Repeated requests before a check coalesce. |

The cursor stores sequence numbers, fingerprints and scheduling metadata. The run history stores reason codes. The existing local database can still contain sensitive material in messages, memories, tool records and model traces. The configured cloud provider receives selected context. Public feed collection and user-requested web searches are separate from task selection. A quiet check says nothing about those other network operations.

## What changes with feedback

In the AI-driven loop, saving a plan makes it available for recall and task selection. It does not trigger a rewrite of the agent's long-term interests. A new note or public headline on its own skips both review passes below. A completed user message or a tool result from user work can trigger them. Those reviews can still see related notes. This distinction limits how often a model can turn an observation into a lasting assumption.

The [horizon review](../crates/yourself-server/src/drive.rs) uses a language model to propose updated long-, medium- and short-term prose. Jev reviews each change. The [feedback pass](../crates/yourself-server/src/decision_tree.rs) can increase, decrease or keep a prior by up to eight points within 5–95. It uses a separate evidence revision. A manual check or the clock alone cannot reinforce a preference. The priors go to task selection and goal definition as context. They cannot grant a tool permission. No model parameters are trained.

Open **设置 → 自主循环** for the last check, skipped checks, reason codes and outcomes. **活动记录** shows the underlying calls, goals and results.

## Reproduce locally

```sh
cargo test --locked -p yourself-server --lib -- reactive_ recall_
```

The tests use synthetic data, temporary SQLite databases and loopback model fixtures. The quiet-day case drives 1,440 one-minute checks with a standing direction, unchanged snapshots and a fixture that chooses silence. It asserts one decision, 1,439 idle checks and no outbound messages. It measures this branch only. Live traffic, scheduled feed collection and model quality are outside the test.

The recall test places an old detail at the end of a long record, adds 4,050 unrelated notes and then supplies a new clue. It checks the actual request bodies received by both model fixtures, then erases the old source and checks that the derived draft is gone.

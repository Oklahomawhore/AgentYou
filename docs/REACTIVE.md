# What wakes AgentYou?

A direct message and a background change both reach the same [task selector](../crates/yourself-server/src/execution.rs). They have different obligations. A user turn enters the dialogue path immediately. In the background, Jev can choose `no_action` before a goal exists. An unchanged observation never reaches Jev.

## From a person's context to an independent goal

Someone is assembling a family album. The only new input is a note that the location in a photograph is uncertain. No task has been assigned. The new note reaches the same selector as a conversation. Jev may wait, prepare a private draft, communicate, explore or choose delegated workspace work. A language model then proposes a concrete goal for the selected mode. One example is to prepare a question for the next family visit that would verify the place name.

In **draft** mode the runtime gives the model no tools. The resulting text appears under Activity and in a local Markdown file. It never enters chat or the delivery queue. A draft cannot trigger its own next decision. The selected cloud provider can still receive context and generated text. The language model's output is a proposal, not proof of a fact or of an external action.

## The two checks

1. **Can the loop run?** Select TeamoRouter with a [versioned Jev decision model](https://teamorouter.com/zh/docs/jev-api) such as `jev-1.14.0` and a separate chat model. Older profiles keep the `jev` alias. If your provider requires a version, update that field in Settings. The host checks the loop switch, key, cloud permission, pause state, budget, active conversation and outstanding work. Direct replies and queued goals have their own paths.
2. **What changed?** A SQLite transaction advances the next check, stores the input cursor and records the reasons for an actual run. Checks with no changes increment one counter. They create no model traces, messages or new goals. If a decision fails after the transaction, the error remains visible. Check the activity and explicitly wake it again or wait for a new signal. This avoids replaying an ambiguous action.

| Signal | Evidence used by the host |
| --- | --- |
| `user` | A completed user message. An assistant reply cannot reinforce itself. |
| `note` | A user note, a retained manual submission or a retained item from a completed personal import. Superseded records are excluded. |
| `tool` | A tool result from user work. The dedicated goal executor already handles results of autonomous work. |
| `world` | A new headline or repository name relative to the previous snapshot. Title order, fetch timestamps and counts do not create events. A returning title may be considered new after it leaves a snapshot. |
| `direction` | A newly configured public topic or ongoing exploration goal. |
| `day` | The first check with a standing direction or horizon in a daily window starting at 08:00 in Shanghai. Missed days coalesce. |
| `manual` | An explicit wake request. Repeated requests before a check coalesce. |

The cursor stores sequence numbers, fingerprints and scheduling metadata. The run history stores reason codes. The existing local database can still contain sensitive material in messages, memories, tool records and model traces. The configured cloud provider receives selected context. Public feed collection and user-requested web searches are separate from task selection. A quiet check says nothing about those other network operations.

## What changes with feedback

The [horizon review](../crates/yourself-server/src/drive.rs) uses a language model to propose updated long-, medium- and short-term prose. Jev reviews each change. The [feedback pass](../crates/yourself-server/src/decision_tree.rs) can increase, decrease or keep a prior by up to eight points within 5–95. It uses a separate evidence revision. A manual check or the clock alone cannot reinforce a preference. The priors go to task selection and goal definition as context. They cannot grant a tool permission. No model parameters are trained.

Open **设置 → 自主循环** for the last check, skipped checks, reason codes and outcomes. **活动记录** shows the underlying calls, goals and results.

## Reproduce locally

```sh
cargo test --locked -p yourself-server --lib -- reactive_
```

The tests use synthetic data, temporary SQLite databases and loopback model fixtures. The quiet-day case drives 1,440 one-minute checks with a standing direction, unchanged snapshots and a fixture that chooses silence. It asserts one decision, 1,439 idle checks and no outbound messages. It measures this branch only. Live traffic, scheduled feed collection and model quality are outside the test.

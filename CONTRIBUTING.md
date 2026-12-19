# Contributing to AgentYou

English and Chinese are both welcome. A small reproducible example is especially helpful. Please use synthetic context. Private chat histories, keys, local databases, model traces and personal photos do not belong in public issues or commits.

## Bring a case

Describe what the person shared, what changed and what the agent should do. What would count as an unacceptable outcome? A good check can be as simple as “the draft still says the date is unknown” or “the agent did not send another message.”

[Share a fictional case / 提交虚构案例](https://github.com/Oklahomawhore/AgentYou/issues/new?template=context-case.md)

## Reproduce the public demo

Open `docs/index.html` in a browser. No server or package install is required. The [two plans](docs/demo/plans.js) and the [family album](docs/demo/day.js) are also read by the [Rust replays](crates/yourself-server/src/replay_test.rs).

```sh
cargo test --locked -p yourself-server --lib replay_changed_plans -- --nocapture
cargo test --locked -p yourself-server --lib replay_a_day -- --nocapture
```

Each test drives the real local database, cursor and goal runner with scripted replies over loopback. It cannot measure live model quality. For a new case, assert what enters the decision, what gets stored, what gets delivered and what must stay unchanged. Include a repeat observation or a correction when relevant.

To check the local word match, start the [sample app](docs/TRY.md#english) without a key. Save “阳台上的薄荷发芽了。” between the original plan and the new notice. Expand the earlier note below the notice. It should show the ride, with no draft and zero model calls. Reload, delete the ride from **记忆** and return to the conversation. The earlier note should be gone.

## Check a change

Use stable Rust with rustfmt and Clippy, a native build toolchain, and Python 3. Run at the repository root.

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo run --locked -p yourself-server -- --version
(cd reference && python3 -m unittest discover -s tests -q)
python3 -m unittest discover -s scripts -q
```

For browser changes, also run `node --check web/app.js`, `node --check docs/demo/plans.js`, `node --check docs/demo/example.js`, `node --check docs/demo/day.js`, `node --check docs/demo/replay.js` and `node --test scripts/browser.test.mjs` with Node.js 22+ and Chrome/Chromium available. Outside the default macOS location, set `YOURSELF_CHROMIUM` to the browser executable. The normal tests use fixtures. The `scripts/check_jev*.py` utilities are separate **live** probes that use configured credentials and may cost money.

## Open a pull request

Keep the change focused. Describe the behavior before and after, how you checked it, and what remains uncertain. If the change touches memory or delivery, include the failure path. Read the [noncommercial and paid commercial license](LICENSE) before using or redistributing the project.

## 中文说明

欢迎用中文提交问题或 PR。请用虚构资料说明当时有哪些信息、发生了什么变化、分身应该做什么或保持什么不变。改动长期记忆或消息投递时，请同时验证删除、失败或重复输入等情况。公开仓库里请勿附上真实对话、密钥、调用记录或本地数据库。

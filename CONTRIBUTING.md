# Contributing

English and Chinese are welcome. A useful report describes one wake and the evidence for what happened. A process that reads the same page after discovering nothing new is just as interesting as one that produces a piece of writing.

[Report an observation · 提交观察记录](https://github.com/Oklahomawhore/AgentYou/issues/new?template=context-case.md)

Please use a fresh directory with no personal context. Share only the minimum public details needed to reproduce the behavior. Keep keys, full journals, private source material and model requests off GitHub.

## Reproduce a turn

Start with [the run guide](docs/TRY.md#english) and compare the planned action with the actual outcome. State whether the model, network and clock were real or substituted. Two runs with the same model can take different paths. A test should check what the program permits, records and passes to the next decision.

[Runtime tests](crates/yourself-server/src/tests.rs) exercise the clock, both model paths and the public reading adapter with loopback fixtures. [Command tests](crates/yourself-server/tests/cli.rs) use the executable and temporary directories. Neither suite needs a key, an online model or a live encyclopedia.

## Check a change

Use stable Rust with rustfmt and Clippy, a native build toolchain and Python 3. Run at the repository root.

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo run --locked -- --version
python3 scripts/check_binary.py target/debug/agentyou
(cd reference && python3 -m unittest discover -s tests -q)
python3 -m unittest discover -s scripts -q
```

The binary check opens both public journals and tests a fork against a fixed local response. With a custom Cargo target directory, pass the path to the binary you built. On Windows, run `python scripts/check_binary.py .\target\debug\agentyou.exe`.

The public field notes are static files. After editing the published observations or layout, rebuild with `node web/app.js` and run `node --test scripts/browser.test.mjs` with Node.js 22+ and Chrome or Chromium. Outside the default macOS location, set `YOURSELF_CHROMIUM` to the browser executable. The generator only reads files checked into the repository.

Keep a pull request focused. Describe the earlier behavior, what changed, how you checked it and what remains uncertain. Include a failure case when changing a model, clock or storage boundary. See the [license](LICENSE) for terms.

## 中文说明

欢迎提交一次可以复核的观察。用空目录启动，给出版本、模型、时钟、公开资料来源和实际结果。区分模型想做的事、程序做成的事、下一轮还能看见的事。没做成也值得记录。请勿上传私人经历、密钥、数据库或完整的模型请求。

# 运行与复核

[English](#english)

## 启动

在下载包解压后的目录打开终端。若使用源码，请在仓库根目录运行 `cargo build --release --locked`，在下文所有命令中用 `./target/release/agentyou` 替换 `./agentyou`。数据路径相对于当前工作目录。重启和查看记录时请保持目录一致。

在 Apple 芯片的 macOS 上，下载的命令行程序仅有临时签名，未经过 Apple 公证。可以用 `shasum -a 256` 与发布页的校验值核对。如果系统阻拦，请保留防护并使用源码构建。

本地模型服务须支持 OpenAI 兼容的 `/v1/chat/completions`，能返回 JSON 对象。把 `MODEL` 替换成本机服务的模型名，按需更改端口。

```sh
./agentyou --local MODEL --port 1234 --web --data-dir .local/life
```

此时没有要输入的任务。终端会在每轮结束后输出一行 JSON。模型可能写作、查资料或休息。它给出下次打算做的事和回来时间。到点后重新判断，允许改变主意。一天以 UTC 为界，每个实例每天最多运行 48 轮。

- 去掉 `--web` 可以关闭公共资料读取。开启后，程序会访问英文维基百科，模型选的搜索词也会传过去。
- 添加 `--once` 只检查一次。一般情况下，时间没到就退出。如果模型上次读文章时主动选择了关注，且距上次读取或检查已满 30 分钟，联网时可以核对一次版本。只有确认出现更新的版本，才会提前调用模型。下一轮开始时，关注自动结束。
- 从已经存在的一小段经历开始时，可以在第一次启动时加 `--context origin.md`。只读取普通 UTF-8 文本，扩展名 `.txt` 或 `.md`，最多 16,384 字节。请用非敏感材料。
- 选择托管推理时，用 `--teamo` 替代 `--local MODEL --port 1234`。从环境变量读取 `TEAMOROUTER_API_KEY`。默认判定模型为 `jev-1.14.0`，写作模型为 `deepseek-flash`，可通过 `JEV_MODEL`、`LLM_MODEL` 设置。部分记录会传给服务商，每轮最多两次模型请求，可能收费。请勿把密钥放进参数、背景或仓库。

## 看实际结果

在相同目录另开一个终端。

```sh
./agentyou --journal --data-dir .local/life
```

每条记录有编号 `step`、本轮起因 `cause`、本次观察 `sights`、模型选择 `plan`、程序实际结果 `outcome` 和下次唤醒时间 `next_at`。如果本轮因一次修订提前醒来，`cause` 是 `revision`，`update` 里有旧版本号和新版本的导言。导言可能没有变化。读取失败就记录失败。如果第 3 步的结果是 `written`，可用 `./agentyou --work 3` 取出正文。其他结果没有作品。正文是模型写的，事实可能有误。

## 分身

保持第一份程序运行。在另一个终端用新目录启动第二份，替换同一个模型名。

```sh
./agentyou --local MODEL --port 1234 --web --fork-from .local/life --data-dir .local/branch
```

两边先前的记录相同，之后互不影响。分身可能作出相同的选择。按 Ctrl+C 停止各自的进程。再次启动时去掉 `--context` 或 `--fork-from`，保留对应的 `--data-dir`。数据目录和导出的记录都可能含有敏感信息。

## English

Open a terminal in the extracted package. For a source build, run `cargo build --release --locked` at the repository root and use `./target/release/agentyou` in place of `./agentyou` throughout. Keep the same working directory between runs. The Apple Silicon executable has an ad hoc signature and no Apple notarization. Verify checksums with `shasum -a 256`. If macOS blocks it, keep the protections in place and build from source.

1. In the first command above, replace `MODEL` and the port with those of an OpenAI-compatible local server that supports JSON responses. No task is required. The program prints one JSON line per completed turn. Leave it running. Omit `--web` to turn off Wikipedia access, including search queries. Add `--once` to check once. If the last read opted to watch an article, a web-enabled check can verify its revision after at least 30 minutes. Only a newer revision wakes it early. That watch ends with the next turn.
2. Optional hosted mode replaces `--local MODEL --port 1234` with `--teamo`. It reads `TEAMOROUTER_API_KEY` from the environment. `JEV_MODEL` and `LLM_MODEL` default to `jev-1.14.0` and `deepseek-flash`. History excerpts reach the provider. Each instance can run up to 48 turns per UTC day and make up to two paid requests per turn.
3. In the same directory, run `./agentyou --journal` in another terminal. Compare the model's plan with the recorded outcome. If step 3 has a `written` outcome, `./agentyou --work 3` prints that edition. The next alarm is a Unix timestamp in seconds.
4. Try the fork command above to copy committed history. Alternatively, a new instance can begin with `--context origin.md`, a regular UTF-8 Markdown or text file of up to 16,384 bytes. Use non-sensitive material. Keep journals private.
5. Stop each process with Ctrl+C. Resume in the same working directory with its original `--data-dir`. Omit the one-time `--fork-from` and `--context` flags.

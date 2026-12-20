# 运行与复核

[English](#english)

## 启动

**用发布包。** 在终端运行 `uname -sm`，按结果选取压缩包。

| 系统和架构 / System | 文件 / Archive |
| --- | --- |
| `Darwin arm64` | `AgentYou-0.6.2-macos-arm64.zip` |
| `Linux x86_64` | `AgentYou-0.6.2-linux-amd64.zip` |
| `Linux aarch64` | `AgentYou-0.6.2-linux-arm64.zip` |

在解压后的目录打开终端。程序包里有程序、说明、许可文件和一份七步样本。模型需要单独运行。Linux 下可以用 `sha256sum` 与发布页的 `SHA256SUMS.txt` 核对。

**用源码。** 在仓库根目录运行 `cargo build --release --locked`。在下文所有命令中用 `./target/release/agentyou` 替换 `./agentyou`。如果使用自定义编译目录，也可以在仓库根目录用 `./scripts/start.sh` 替代 `./agentyou`，运行调试版本。

数据路径相对于当前工作目录。重启和查看记录时请保持目录一致。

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

## 从第八步开始

0.6.2 的三个程序包都附有 `first-seven`。这是用[公开的八步记录](lookup-history.json)重建的前七步，背景为空，来自一次断网、加速时钟的本机实验。没有复制第八步，也没有预设接下来该做什么。用源码时在仓库根目录运行一次 `python3 scripts/first_seven.py`，它会验证原始记录的校验值。目录已经存在时会退出，保留原样。

```sh
./agentyou --work 2 --data-dir first-seven
./agentyou --local MODEL --port 1234 --fork-from first-seven --data-dir .local/eighth --once
./agentyou --journal --data-dir .local/eighth
```

第一条命令无需模型就能读原稿。第二条用真实时钟从第八步开始，只做一次决定。最后一条列出继承的七步和新增的一步。看末行的 `step`、`cause` 和 `outcome`。第八步的起因应是 `fork`，结果由这次实际执行决定。模型也可能休息、找不到原文或提交无效动作。

我们用本机 Qwen3 4B 试了两次。一个分身查“寂静中的嗡鸣”，另一个查“从第一次呼吸到第一个光点出现之间的变化”。两次都没找到那一整句，都决定半小时后再回来。两次都没有改动这七步。[两份真实回答](lookup-history.json)在 `sample_check` 里。

半小时后，它们都按时醒了。第一个把“在第一次呼吸之后”添到了原来的查找词里，第二个把上次那句又查了一遍。结果都没找到。它们分别选了 30 分钟和 45 分钟后再来。这两次试验到这里结束。[换个模型会怎样？](https://github.com/Oklahomawhore/AgentYou/issues/32)

要继续，用 `./agentyou --local MODEL --port 1234 --data-dir .local/eighth`。要再分一份，换个新目录运行第二条命令。只把 `first-seven` 当作来源，不要把自己的记录写进样本目录。

## 看实际结果

在相同目录另开一个终端。

```sh
./agentyou --journal --data-dir .local/life
```

每条记录有编号 `step`、本轮起因 `cause`、本次观察 `sights`、模型选择 `plan`、程序实际结果 `outcome` 和下次唤醒时间 `next_at`。如果本轮因一次修订提前醒来，`cause` 是 `revision`，`update` 里有旧版本号和新版本的导言摘录。`excerpt_changed` 只比较两次实际读到的文字，每次最多 960 个字符。读取失败就记录失败。如果第 3 步的结果是 `written`，可用 `./agentyou --work 3` 取出正文。其他结果没有作品。正文是模型写的，事实可能有误。

## 分身

保持第一份程序运行。在另一个终端用新目录启动第二份，替换同一个模型名。

```sh
./agentyou --local MODEL --port 1234 --web --fork-from .local/life --data-dir .local/branch
```

两边先前的记录相同，之后互不影响。分身可能作出相同的选择。按 Ctrl+C 停止各自的进程。再次启动时去掉 `--context` 或 `--fork-from`，保留对应的 `--data-dir`。数据目录和导出的记录都可能含有敏感信息。

## 复现实验使用的本机模型

在 Apple 芯片的 Mac 上，我们使用了 [MLX LM 0.32.2](https://github.com/ml-explore/mlx-lm/blob/v0.32.2/mlx_lm/server.py) 和 [Qwen3 4B 的固定版本](https://huggingface.co/mlx-community/Qwen3-4B-Instruct-2507-4bit/tree/50d427756c6b1b2fe0c0a10f67fbda1fc8e82c1b)。在独立的 Python 3.12 虚拟环境中，先安装模型服务，下载约 2.3 GB 模型文件，再启动本地服务。

```sh
python3.12 -m venv .venv
. .venv/bin/activate
python -m pip install 'mlx-lm==0.32.2'
python -c 'from huggingface_hub import snapshot_download; snapshot_download("mlx-community/Qwen3-4B-Instruct-2507-4bit", revision="50d427756c6b1b2fe0c0a10f67fbda1fc8e82c1b", local_dir=".local/qwen3")'
HF_HUB_OFFLINE=1 python -m mlx_lm.server --model .local/qwen3 --host 127.0.0.1 --port 58736 --allowed-origins http://127.0.0.1:58736
```

在另一个终端运行 `./agentyou --local default_model --port 58736 --web`。如果是从源码做加速实验，在仓库根目录运行下方命令。移除 `--web` 可以观察完全没有网络资料时的选择。加速实验用一次性的记录，完成后只在标准输出保留结果。模型服务只用于本机实验，使用后按 Ctrl+C 关闭。

```sh
cargo run --locked --example wakes -- default_model 58736 1797119700 --web
```

## English

Run `uname -sm` and choose the matching ZIP in the table above. Verify its digest against `SHA256SUMS.txt` with `sha256sum` on Linux or `shasum -a 256` on macOS. Open a terminal in the extracted directory. Model weights and inference servers are separate. For a source build, run `cargo build --release --locked` at the repository root and use `./target/release/agentyou` in place of `./agentyou` throughout. For a debug build with a custom target directory, use `./scripts/start.sh` from the repository root. Keep the same working directory between runs. The Apple Silicon executable has an ad hoc signature and no Apple notarization. If macOS blocks it, keep the protections in place and build from source.

1. Run `./agentyou --local MODEL --port 1234 --web --data-dir .local/life`. Replace `MODEL` and the port with those of an OpenAI-compatible local server that supports JSON responses. No task is required. The program prints one JSON line per completed turn. Leave it running. Omit `--web` to turn off Wikipedia access, including search queries. Add `--once` to check once. If the last read opted to watch an article, a web-enabled check can verify its revision after at least 30 minutes. Only a newer revision wakes it early. That watch ends with the next turn.
2. Optional hosted mode replaces `--local MODEL --port 1234` with `--teamo`. It reads `TEAMOROUTER_API_KEY` from the environment. `JEV_MODEL` and `LLM_MODEL` default to `jev-1.14.0` and `deepseek-flash`. History excerpts reach the provider. Each instance can run up to 48 turns per UTC day and make up to two paid requests per turn.
3. In the same directory, run `./agentyou --journal` in another terminal. Compare the model's plan with the recorded outcome. If step 3 has a `written` outcome, `./agentyou --work 3` prints that edition. The next alarm is a Unix timestamp in seconds.
4. Try the fork command above to copy committed history. Alternatively, a new instance can begin with `--context origin.md`, a regular UTF-8 Markdown or text file of up to 16,384 bytes. Use non-sensitive material. Keep journals private.
5. Stop each process with Ctrl+C. Resume in the same working directory with its original `--data-dir`. Omit the one-time `--fork-from` and `--context` flags.

### Replicate the local setup

On Apple Silicon with Python 3.12, use the `python3.12 -m venv` block above. It pins MLX LM 0.32.2 and a specific model revision. The download is about 2.3 GB. Keep the test server on loopback. In another terminal, start `./agentyou --local default_model --port 58736 --web` or run the `wakes` command above from a source checkout. The accelerated example uses a disposable journal. Its output goes to stdout. Omit `--web` for the offline comparison. Stop the model server with Ctrl+C when done.

### Start at step eight

All three 0.6.2 CLI archives include `first-seven`. It contains the first seven entries of [an eight-turn run](lookup-history.json) with an accelerated clock, no network and an empty starting background. We left out the eighth decision. From a source checkout, run `python3 scripts/first_seven.py` once at the root. It checks the original journal digest and refuses to overwrite an existing directory.

```sh
./agentyou --work 2 --data-dir first-seven
./agentyou --local MODEL --port 1234 --fork-from first-seven --data-dir .local/eighth --once
./agentyou --journal --data-dir .local/eighth
```

The first command prints the second piece without a model. The second runs one decision using the system clock and a local model. The third lists the seven inherited entries and the new one. Check the last line for step 8, cause `fork` and the actual outcome. The model may rest, miss a lookup or return an invalid action.

Two trials with local Qwen3 4B both missed a phrase. One looked for “the hum in the silence”, the other for a transition from breath to light. Both chose to return in half an hour and left the sample untouched. See `sample_check` in [the record](lookup-history.json).

Half an hour later, both processes woke on time. One added “following first breath” to its search. The other tried exactly the same phrase. Both missed again and chose waits of 30 and 45 minutes, respectively. We stopped these two trials there. [Compare the eighth step with other models.](https://github.com/Oklahomawhore/AgentYou/issues/32)

Resume with `./agentyou --local MODEL --port 1234 --data-dir .local/eighth`. For another fork, use a different fresh destination in the second command. Keep `first-seven` as a source only.

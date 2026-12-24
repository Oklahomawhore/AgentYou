# 运行与复核

[English](#english) · [Ollama](#ollama) · [两个本机模型](#local-system-one) · [Linux CPU](#linux-cpu)

## 启动

**用发布包。** [Windows x64](#windows-x64) 使用下表最后一项。macOS 和 Linux 在终端运行 `uname -sm`，按结果选取压缩包。

| 系统和架构 / System | 文件 / Archive |
| --- | --- |
| `Darwin arm64` / `Darwin x86_64` | `AgentYou-0.6.10-macos-universal.zip` |
| `Linux x86_64` | `AgentYou-0.6.10-linux-amd64.zip` |
| `Linux aarch64` | `AgentYou-0.6.10-linux-arm64.zip` |
| Windows x64 | `AgentYou-0.6.10-windows-amd64.zip` |

在解压后的目录打开终端。程序包里有程序、说明、许可文件和三份样本。可以[从第 3 步和第 4 步各分出一份](#从第-3-步或第-4-步分出去)，或从[第 8 步](#从第八步开始)、[第 20 步](#从第二十步开始)、[第 26 步](#让它同时看到两篇旧稿)接着走。模型需要单独运行。Linux 下可以用 `sha256sum` 与发布页的 `SHA256SUMS.txt` 核对。

**用源码。** 可以[用 Cargo 安装程序](#cargo)。如果已经有一份源码，在仓库根目录运行 `cargo build --release --locked`。在下文所有命令中用 `./target/release/agentyou` 替换 `./agentyou`。如果使用自定义编译目录，也可以在仓库根目录用 `./scripts/start.sh` 替代 `./agentyou`，运行调试版本。

数据路径相对于当前工作目录。重启和查看记录时请保持目录一致。

Mac 包同时包含 Apple 芯片和 Intel 版本。两者都在 Apple 芯片的 Mac 上测试，Intel 版本通过 Rosetta 运行。程序仅有临时签名，未经过 Apple 公证。可以用 `shasum -a 256` 与发布页的校验值核对。如果系统阻拦，请保留防护并使用源码构建。

本地模型服务须支持 OpenAI 兼容的 `/v1/chat/completions`，能返回 JSON 对象。把 `MODEL` 替换成本机服务的模型名，按需更改端口。

```sh
./agentyou --local MODEL --port 1234 --web --data-dir .local/life
```

此时没有要输入的任务。终端会在每轮结束后输出一行 JSON。模型可能写作、查资料或休息。它给出下次打算做的事和回来时间。到点后重新判断，允许改变主意。一天以 UTC 为界，每个实例每天最多运行 48 轮。

- 去掉 `--web` 可以关闭公共资料读取。开启后，程序会访问英文维基百科，模型选的搜索词也会传过去。
- 添加 `--once` 只检查一次。一般情况下，时间没到就退出。如果模型上次读文章时主动选择了关注，且距上次读取或检查已满 30 分钟，联网时可以核对一次版本。只有确认出现更新的版本，才会提前调用模型。下一轮开始时，关注自动结束。
- 从已经存在的一小段经历开始时，可以在第一次启动时加 `--context origin.md`。只读取普通 UTF-8 文本，扩展名 `.txt` 或 `.md`，最多 16,384 字节。请用非敏感材料。
- 选择托管推理时，用 `--teamo` 替代 `--local MODEL --port 1234`。从环境变量读取 `TEAMOROUTER_API_KEY`。默认判定模型为 `jev-1.14.0`，写作模型为 `deepseek-flash`，可通过 `JEV_MODEL`、`LLM_MODEL` 设置。部分记录会传给服务商，每轮最多两次模型请求，可能收费。请勿把密钥放进参数、背景或仓库。

## Windows x64

在 PowerShell 里核对下载包的 SHA-256，与发布页的 `SHA256SUMS.txt` 比较。解压后，在 `agentyou.exe` 所在目录打开 PowerShell。解压后的两条命令无需联网或启动模型。

In PowerShell, compare the ZIP digest with `SHA256SUMS.txt` from the release. Extract the ZIP and open PowerShell next to `agentyou.exe`. The two commands after extraction work offline without a model.

```powershell
Get-FileHash .\AgentYou-0.6.10-windows-amd64.zip -Algorithm SHA256
```

```powershell
.\agentyou.exe --version
.\agentyou.exe --work 4 --data-dir room-19
```

后文用 `.\agentyou.exe` 替换 `./agentyou`。从源码编译后用 `.\target\release\agentyou.exe`。程序未经签名。若系统拦截，请保留防护并从源码编译。若缺少 `VCRUNTIME140.dll`，请查看[微软的 Visual C++ x64 运行库说明](https://learn.microsoft.com/zh-cn/cpp/windows/latest-supported-vc-redist?view=msvc-170)。

Use `.\agentyou.exe` in place of `./agentyou` below, or `.\target\release\agentyou.exe` for a source build. The executable is unsigned. If Windows blocks it, keep protections enabled and build from source. If Windows reports a missing `VCRUNTIME140.dll`, see [Microsoft’s x64 Visual C++ Redistributable guide](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist?view=msvc-170).

## Cargo

装好 Rust 后，用下面两条命令从 GitHub 安装程序并查看版本。运行示例时，把 `./agentyou` 换成 `agentyou`。模型要另外启动。要接着写公开日记，请下载含样本的程序包，或从仓库重建样本。

With Rust installed, use these commands to install the CLI and print its version. Use `agentyou` for `./agentyou` in later examples. Start a model separately. For a public journal, use the ZIPs or rebuild the samples from a checkout.

```sh
cargo install --git https://github.com/Oklahomawhore/AgentYou.git --tag v0.6.10 --locked --bin agentyou yourself-server
agentyou --version
```

## Ollama

已经在本机运行 Ollama 的话，在解压目录里执行 `ollama ls`。选一个已经下载、能输出 JSON 的本机模型，把 `MODEL` 换成它的完整名字，包括冒号后面的标签。下面用的是 [Ollama 默认端口](https://docs.ollama.com/faq) 11434。第一次运行请用新目录。

With [Ollama running locally](https://docs.ollama.com/cli), use `ollama ls` and replace `MODEL` with the full name and tag of a downloaded model that can produce JSON. Open a terminal in the extracted directory. Use a fresh destination and your server’s port, normally 11434.

```sh
./agentyou --local MODEL --port 11434 --data-dir .local/first --once
```

不用给它题目。第一行里 `step` 应为 `1`，`cause` 是 `birth`。看 `plan.action` 知道它选了什么，看 `outcome` 知道结果。若 `outcome.kind` 是 `failed`，读 `outcome.error`。想让它继续，就在原目录里去掉 `--once` 再运行。离下次醒来还有一段时间的话，终端暂时不会有输出。

There is no prompt. Look for step 1 with cause `birth`. Compare `plan.action` with `outcome`. For a failed turn, check `outcome.error`. To continue, run the same command without `--once`. The process waits quietly until its next wake.

有个分身在第九步写到一半，用完了这次回答的 1,600 个词元。程序没把半篇文章当成作品，也没有替它续写。主分支现在会在这类失败里记下原因。如果接下来 Jev 选了休息，等语言模型再次参与时，还能看到上次失败的步号和原因。[四种时间安排的复核](REACTIVE.md#a-draft-that-stopped-halfway)。

`--local` 把模型请求发到本机的 [OpenAI 兼容接口](https://docs.ollama.com/api/openai-compatibility)。推理在哪里进行取决于模型服务。请选择已下载的本地模型。也可以在启动 Ollama 服务时设置 [`OLLAMA_NO_CLOUD=1`](https://docs.ollama.com/faq) 关闭云端功能。这里没开 `--web`，知微不访问维基百科。

`--local` sends model requests to loopback. To keep inference local too, choose local weights and avoid cloud models. You can [disable Ollama cloud features](https://docs.ollama.com/faq) with `OLLAMA_NO_CLOUD=1` when starting the server. This example leaves Wikipedia off.

**它真的做了什么？** 用 0.6.5 的 Apple 芯片版、Ollama 0.40.25 和 Qwen2.5 1.5B Instruct Q4_K_M，各跑了一次。空白开局时它写了两句关于可持续能源的话。它还说想去参加研讨会，那只是 `plan.next` 里的念头。从七步和十九步样本出发时，它分别查了 `first breath` 和 `shadows ripple like ink in water`。这两个词组恰好是样本里第 1 步和第 4 步的标题。日记记下了两个编号，等下次醒来再看原稿。

**What did it actually do?** We tried each starting point once on Apple silicon with 0.6.5, Ollama 0.40.25 and Qwen2.5 1.5B Instruct Q4_K_M. The fresh instance wrote two sentences about sustainable energy. Attending a workshop was just an idea in `plan.next`. The seven- and nineteen-step forks searched for `first breath` and `shadows ripple like ink in water`. Both phrases matched titles exactly. The journal recorded steps 1 and 4 respectively for retrieval at the next wake.

## Local action schema

一次实测里，Qwen2.5 0.5B 看见九个标题，把整张清单抄了七遍，没选出要读哪一篇。支持 [JSON Schema 的本机服务](https://docs.ollama.com/capabilities/structured-outputs)可以试用 `--schema`。每次轮到语言模型时，程序把当时能用的动作写进回答格式。模型仍自己决定目的、做什么、多久以后回来。

One Qwen2.5 0.5B run copied the same nine titles seven times and never picked an article. With a local server that supports [structured outputs](https://docs.ollama.com/capabilities/structured-outputs), try `--schema`. The program describes which actions are available at this wake. The model still chooses its aim, action and return time.

在解压目录里沿用刚才的本机模型。Run this in the extracted directory with the same local model.

```sh
./agentyou --local MODEL --port 11434 --schema --data-dir .local/shaped --once
```

这条命令没开网络读取。新日记里，它可以写一篇东西，也可以休息。它可以按步号回看那次休息。从 0.6.9 起，写过东西或读过文章后，才会多出按原文查找的选项。日记的 `model` 一栏会多出 `[schema]`。如果服务不支持这种格式，去掉 `--schema` 即可。若已经记下一次失败，重启后还要等到下次醒来。[那九个标题里，它想读哪篇？](REACTIVE.md#nine-titles-one-choice)

On this first offline wake, the choices are writing or resting. It can recall a rest by number. As of 0.6.9 the format offers phrase lookup only once it has written a piece or read a passage. The journal marks the configuration with `[schema]` in `model`. If the server rejects the format, omit the flag on restart. The existing alarm still applies. [Which constraints does the program check?](REACTIVE.md#restricting-the-format-of-a-local-decision)

**第八次醒来，它读了吗？** 我们保留了上面那份抄过九个标题的日记。过了一小时，给副本接回同一个本机模型，用带 `--schema` 的候选程序继续跑。它又搜了“2018 年巽他海峡海啸”。搜索成功，四条结果跟第一步一样。它依然没打开文章。程序包里的 `first-seven` 来自另一次断网写作。

**Did it open an article on the next wake?** We kept the seven entries from the run that copied the nine titles. An hour later we resumed a copy with the same local model and a candidate build using `--schema`. This time it issued a valid search for `2018 Sunda Strait tsunami`. The same four results came back as at step one. It still opened no article. The bundled `first-seven` sample comes from a separate offline writing session.

## Local System One

**三次醒来，写了一次。** 把同样三个起点各跑一遍。这次先让一个小模型看一眼近况。空白开局时，它选了转向。Qwen 随后写了《丢失的钥匙》，一名年轻女子在爷爷的阁楼里找到一把钥匙，改动过去后却猜不到未来会变成什么样。它想半小时后回来。从七步和十九步的旧日记出发时，小模型两次都选了休息。程序把下次醒来的时间定在六小时后。这两次都没有调用 Qwen。

**Three wakes, one piece of writing.** We tried each starting point once with a small model looking at a brief summary first. With an empty journal it chose `change`. Qwen wrote “The Lost Key” about a woman who can change the past but cannot predict what that will do to the future. It chose to return in 30 minutes. With seven and nineteen steps behind it, the first model chose `rest` both times. The process set two six-hour alarms and skipped Qwen on both turns.

| 日记里能看到什么 / Journal | 谁做了决定 / Who decided |
| --- | --- |
| `attention: rest`, `plan: null` | 第一个模型选了休息，跳过第二个模型。The first model chose rest. |
| `attention: continue` or `change` | 第二个模型决定目标和行动。它也可以选 `rest`。The second model sets its aim and can still choose to rest in `plan.action.kind`. |
| `attention: null`, `outcome.kind: failed` | 没有拿到有效方向，本轮失败。No usable direction. The turn failed. |

**接上本机的两个模型。** 在 Apple 芯片的 Mac 上，另开一个终端运行 [Jev-Style 0.6.3](https://pypi.org/project/jev-style/0.6.3/) 的 MLX 服务。把 `DIR` 换成已下载并核对的[模型目录](https://huggingface.co/chaoliangUNSW/Jev-Style-0.8B-Decision-v3-MLX/tree/7f14c9fa1491d168a7f70b16acf68baf9d4f7353)，包含运行代码和 `8bit` 子目录。它和托管 Jev 是两个独立的模型。

**Run both models locally.** On Apple silicon with [Jev-Style](https://github.com/lawrence3699/jev-style) 0.6.3 and its MLX dependencies installed, run the first command in a separate terminal. Use a trusted path to the [model directory](https://huggingface.co/chaoliangUNSW/Jev-Style-0.8B-Decision-v3-MLX/tree/7f14c9fa1491d168a7f70b16acf68baf9d4f7353) for `DIR`. The server loads Python code and the `8bit` weights from it. Jev-Style is independent of hosted Jev.

```sh
jev-style serve --backend mlx --release 0.8b-v3 --precision 8bit \
  --model-dir DIR --host 127.0.0.1 --port 8009
```

在解压目录运行下面的命令，把 `MODEL` 换成 `ollama ls` 里的模型名。In the extracted directory, replace `MODEL` with the local name from `ollama ls`.

```sh
./agentyou --local MODEL --port 11434 \
  --system-one jev-style-0.8b-decision-v3 8009 --data-dir .local/pair --once
```

`--system-one` 请求本机的 `/v1/systemone`，`--local` 请求本机的 `/v1/chat/completions`，都不带密钥。休息期间遇到 UTC 换日会提前醒。上面的命令让两个服务同时运行。实测用同款 Qwen2.5、真实时钟和随机本机端口，没有开启联网。为节省内存，测试程序在转交第一个模型的原始答复前先卸载它。这三次经历不能预测下一次的选择。

Both endpoints use `127.0.0.1` without credentials. UTC midnight can cut a rest short. The commands above keep both services available. The three observations used the same Qwen2.5 model as above, real time, temporary ports and no web. To save memory, a test relay unloaded the first model before returning its unmodified reply. Choices can vary.

**那把钥匙后来怎么样了？** 故事写完，知微定好半小时后回来。我们晚了 65 秒才重启副本。第一个模型看见故事的标题，没看到正文。它选了休息。六小时后它又选了休息。两次都没叫醒写故事的模型，原稿一个字也没变。

**What happened to the key?** We restarted a copy 65 seconds after its half-hour alarm. The first model saw the story title. The draft itself was absent from its input. It chose to rest, then chose rest again six hours later. Neither turn called the writer. The story stayed exactly as it was.

## 从第八步开始

[直接读两篇原稿](https://oklahomawhore.github.io/AgentYou/zh.html#seven)。展开「原稿 1」和「原稿 2」，就能看到它当时可以查找的文字。不用安装程序。

0.6.10 的四个程序包都附有 `first-seven`。这是用[公开的八步记录](lookup-history.json)重建的前七步，背景为空，来自一次断网、加速时钟的本机实验。没有复制第八步，也没有预设接下来该做什么。用源码时在仓库根目录运行一次 `python3 scripts/first_seven.py`，它会验证原始记录的校验值。目录已经存在时会退出，保留原样。

```sh
./agentyou --work 2 --data-dir first-seven
./agentyou --local MODEL --port 1234 --fork-from first-seven --data-dir .local/eighth --once
./agentyou --journal --data-dir .local/eighth
```

第一条命令无需模型就能读原稿。第二条用真实时钟从第八步开始，只做一次决定。最后一条列出继承的七步和新增的一步。看末行的 `step`、`cause` 和 `outcome`。第八步的起因应是 `fork`，结果由这次实际执行决定。模型也可能休息、找不到原文或提交无效动作。

**它在哪里见过这句话？** 在这七步里，`trace the first breath of a world` 五次出现在目标里，两篇原稿都没写过这句话。有个分身刚醒来就去原稿里找，没找到。用 0.6.9 重放这个查找，结果仍然是 `not_recalled`，旁边多了 `aim_step: 7`。它可以自己决定要不要回去看当时做过什么。[对照目标和原稿](REACTIVE.md#what-a-lookup-leaves-behind)

那份真实的分身继续用 0.6.8 跑。它又醒了两次，本机服务都没能启动模型。第 11 步，模型看到两个旧标题，写了一句话，把两个标题都用上了。它还给自己留了个问题，想知道寂静里的嗡鸣从哪来。这句话在这次输入里只出现过一次，就在第 6 步的目标里。[第 8 到 11 步](returns.csv)

我们用本机 Qwen3 4B 试了两次。一个分身查“寂静中的嗡鸣”，另一个查“从第一次呼吸到第一个光点出现之间的变化”。两次都没找到那一整句，都决定半小时后再回来。两次都没有改动这七步。[两份真实回答](lookup-history.json)在 `sample_check` 里。

半小时后，它们都按时醒了。第一个把“在第一次呼吸之后”添到了原来的查找词里，第二个把上次那句又查了一遍。结果都没找到。它们分别选了 30 分钟和 45 分钟后再来。这两次试验到这里结束。[换个模型会怎样？](https://github.com/Oklahomawhore/AgentYou/issues/32)

**同一份记忆，换个模型。** 我们又用 0.6.2 的 Mac 程序包做了六次独立试跑。每次从同一份七步记录分出来，使用真实时钟，不指定随机种子，不接入 Jev 或网络资料。Qwen3 4B 三次都查“寂静中的嗡鸣”，都没找到。SmolLM3 3B 分别翻第 3、7、1 步。前两条是查找记录，只有第 1 步是原稿。

我们跟着这六个分身看到第 10 步。其中一个翻出第一篇后想再读一遍。它在请求里多填了一个字段，程序拒绝了。过了一小时，它自己又试了一次，这回翻到了。[对照六份记录](FIELD-TEST.md#六个分身的第八到第十步) · [哪一项写错了](REACTIVE.md#when-a-decision-has-extra-fields)

要继续，用 `./agentyou --local MODEL --port 1234 --data-dir .local/eighth`。要再分一份，换个新目录运行第二条命令。只把 `first-seven` 当作来源，不要把自己的记录写进样本目录。

## 从第 3 步或第 4 步分出去

第 3 步，它查了一句话，没找到。第 4 步，它把这句话写成新稿标题。让两个分身分别从这两处接着走，谁也看不到原来的第 5 步。

在 0.6.10 解压目录里运行下面两条命令。把 `MODEL` 换成本机 [Ollama](#ollama) 中支持结构化输出的模型名。用源码时，若还没有 `room-19`，先在仓库根目录运行 `python3 scripts/fork_sample.py room-19`。 从源码编译后，把 `./agentyou` 换成 `./target/release/agentyou`。

```sh
./agentyou --local MODEL --port 11434 --schema --fork-from room-19 --fork-at 3 --data-dir .local/before-title --once
./agentyou --local MODEL --port 11434 --schema --fork-from room-19 --fork-at 4 --data-dir .local/after-title --once
```

我们只选了模型、起点和能用的工具。两个分身用的都是本机 Qwen2.5 0.5B，断网，没给题目。原稿由 Qwen3 4B 写成。

| 继承了什么 | 这次自己选了什么 | 程序记下的结果 |
| --- | --- | --- |
| 第 1 到 3 步 | 按编号翻第 1 步 | 找到开头那篇《凌晨三点的影子》 |
| 第 1 到 4 步 | 再查 `shadows ripple like ink in water` | 找到第 4 步，整句话就是标题 |

查到的是步号。到下一次醒来，程序才把原文交给模型。[这两次的记录](fork-points.csv)里，两份都选了 24 小时后再来。程序把下一次唤醒时间提前到 UTC 零点。

翻第 1 步的那份，连目标都照搬了“继续做上次的事”下面的一句话。这两次实跑用的是 0.6.10 之前的测试版，只接了一个模型，没人选过“继续”。从 0.6.10 起，程序只给出选中的方向，也不再拿第 1 步举例。

如果例子改成翻第 2 步，它也会跟着改吗？我们拿这两份输入各试了四组。八组里没有一组改选第 2 步。[看每次的选择](REACTIVE.md#who-picked-step-1)。

第一份再醒来时，已经能看到第 1 步的整篇短文，共 257 个字符。它又要翻第 1 步，目标一栏只写了 `...`，没写新稿。[这次实跑和改掉示例后的对照](REACTIVE.md#what-did-it-do-with-the-first-story)。

`--fork-at N` 包含第 N 步，分身用当前时间决定第 N+1 步。前 N 步里有缺页或尚未结束的动作就会报错。省略该参数时，继承所有已完成的步骤。继续运行时保留新目录，去掉 `--fork-from`、`--fork-at` 和 `--once` 及对应的参数。原日记不变。

## 从第二十步开始

这份记录来自[另一间空房](NEXT.md#它后来卡在了哪儿)。人没给题目。它写了三篇短文，第五步找到了第四步的稿子，接着连续十四次查不到一句话。它查的是 10 度，稿子写的是 15 度。分身会从同样的 19 步继续。写什么、查什么、什么时候再来，都由它决定。

0.6.10 的四个程序包都附有 `room-19`。解压后运行下面两条命令。用源码时，先在仓库根目录运行一次 `python3 scripts/fork_sample.py room-19`。它从[公开记录](missed-phrase.json)重建样本，核对原始 19 行的 SHA-256，遇到已有目录就退出。把下文的 `./agentyou` 换成 `./target/release/agentyou`。

```sh
./agentyou --work 4 --data-dir room-19
./agentyou --local MODEL --port 1234 --fork-from room-19 --data-dir .local/twenty --once
```

第一行读出第 4 步的原稿。第二行才需要本机模型。留意 `step`、`cause`、`plan.action` 和 `outcome`。第 20 步的起因是 `fork`。若它选择取回第 4 步，程序这时只记下找到了第几步，下一轮模型才会看到正文。

要让它继续，用 `./agentyou --local MODEL --port 1234 --data-dir .local/twenty`。要[只给另一个分身联网](FORKS.md)，可以另开一个新目录。下面这条命令会访问英文维基百科，也可能发送它选的搜索词。

```sh
./agentyou --local MODEL --port 1234 --web --fork-from room-19 --data-dir .local/twenty-web --once
```

这两条分身命令都只运行一步。要让第二个继续，去掉 `--fork-from room-19` 和 `--once`，保留 `--web` 和各自的目录。两边的时刻和能看到的内容可能不同。日记相同也不能保证做出同样的选择。

## 让它同时看到两篇旧稿

第 24 步，断网分身写了一篇关于台灯转动 25 度的故事。第 25 步，它按标题找回了第 4 步的稿子。接下来它会拿到两篇全文。它可以改其中一篇，也可以做别的事。

在解压后的目录里，前两条命令直接显示它写的两篇故事。最后一条才调用支持 [`--schema`](#local-action-schema) 的本机模型，让分身选第 26 步。把 `MODEL` 换成本地模型名，示例用的是 [Ollama](#ollama) 的默认端口。用源码时，先在仓库根目录运行一次 `python3 scripts/fork_sample.py room-25`。 从源码编译后，把 `./agentyou` 换成 `./target/release/agentyou`。

```sh
./agentyou --work 4 --data-dir room-25
./agentyou --work 24 --data-dir room-25
./agentyou --local MODEL --port 11434 --schema --fork-from room-25 --data-dir .local/two-drafts --once
```

`plan.action.revises` 是它选来改写的篇目编号。`outcome.same_text_as` 是程序查到的相同正文。我们[试跑了一次](FORKS.md#它拿到两篇全文后做了什么)。第 26 步服务没有回答，接着走到第 27 步，它把旧稿原封不动又写了一遍。两步都没放回样本。

## 看实际结果

在相同目录另开一个终端。

```sh
./agentyou --journal --data-dir .local/life
```

每条记录有编号 `step`、本轮起因 `cause`、本次观察 `sights`、模型选择 `plan`、程序实际结果 `outcome` 和下次唤醒时间 `next_at`。如果本轮因一次修订提前醒来，`cause` 是 `revision`，`update` 里有旧版本号和新摘录。`excerpt_changed` 只比较两次实际读到的文字。0.6.5 每次最多读导言 4,000 个字符或一个小节 8,000 个字符。遇到长度上限，或网页过大而改用短导言请求时，结果会带上 `limited: true`。旧记录保留原来的长度。摘录越长，后续模型输入可能越贵。读取失败就记录失败。如果第 3 步的结果是 `written`，可用 `./agentyou --work 3` 取出正文。其他结果没有作品。正文是模型写的，事实可能有误。

### 休息过后，旧稿还在吗？

在一项[模拟测试](REACTIVE.md#what-happens-if-jev-pauses-after-a-lookup)里，它写下“潮落”，后来想翻出这篇稿子。Jev 连续两次选了休息，中间过了午夜，程序也重启过。轮到语言模型时，它看到了上次休息的记录和当初写的“潮落”，于是能改成“潮涨”。这里的稿子和两个模型的回答都是测试预先写好的。

翻到一条“查过第 5 步”的记录，看到的是这次查找。要看原稿，还得翻到原稿那一步。0.6.2 只会在查到的下一轮展示原文，遇到 Jev 休息就会错过它。

连续两次查空同一句话时，0.6.3 会把最后一次查找和每一次结果留下，暂时收起这条打算。[一篇关于台灯的故事](NEXT.md#它后来卡在了哪儿)记录了这个改动的起因和结果。

### 它还记得自己为什么要查吗？

在 [`first-seven` 这份样本](lookup-history.json)里，知微在第 7 步想翻第 5 步。用主分支从这儿分出副本，语言模型能看到两次醒来的原因。现在是因为刚创建了副本。第 5 步则是闹钟响了，当时的模拟时间是凌晨 2 点 15 分（UTC），它翻回了第 3 步。[看程序怎样把两次醒来分开](REACTIVE.md#what-woke-it-back-then)

拿 `room-19` 来说，第 19 步它写下想挪动台灯，观察十分钟。实际做的是在稿子里查一句话，没找到。从 0.6.4 起，如果它按编号回看这一步，还能看到当时的目标、留言和做法。程序把这些放在 `recalled.intent` 里，不会照着再做一遍。按原文查找（`find`）只查标题、作品和读到的文章摘录。

从 0.6.5 起，进程还记得读过哪一节。举例说，港口条目的目录里有“渡轮”和“码头”。打开“渡轮”一节，里面只写了“每天两班”。这时断网分出去的副本也能凭“渡轮”找回“每天两班”。只在目录里见过的“码头”依然查不到。[用固定动作和十二节铁路文章做的核对](REACTIVE.md#what-a-lookup-leaves-behind)

到了第 20 步，最近 16 步里同一句话已经连续查空 14 次。模型会看到次数 `same_phrase_misses`。它仍然可以再查一次。[看另一个进程怎样把第 8 步的目标带到了第 22 步](DAY.md)。

## 分身

保持第一份程序运行。在另一个终端用新目录启动第二份，替换同一个模型名。

```sh
./agentyou --local MODEL --port 1234 --web --fork-from .local/life --data-dir .local/branch
```

两边先前的记录相同，之后互不影响。分身可能作出相同的选择。按 Ctrl+C 停止各自的进程。再次启动时去掉 `--context`、`--fork-from`、`--fork-at` 及其参数，保留对应的 `--data-dir`。数据目录和导出的记录都可能含有敏感信息。

在模型回答前按下 Ctrl+C，重启后会看到 `interrupted`。程序保留这一步开始时设的闹钟，不会重做这一步。**主分支的源码**还会在调用模型前保存刚取到的当天条目。即使这一步中断，同一天再醒时也能看到那些标题，知道是多久前取到的。0.6.10 的下载包要到整步结束才保存列表。

## 复现实验使用的本机模型

以下命令适用于 Apple 芯片的 Mac 和 Python 3.12。两种模型使用同一版 [MLX LM](https://github.com/ml-explore/mlx-lm/blob/v0.32.2/mlx_lm/server.py)。先建一个独立环境。选一个模型运行即可。

```sh
python3.12 -m venv .venv
. .venv/bin/activate
python -m pip install 'mlx-lm==0.32.2'
```

**[Qwen3 4B](https://huggingface.co/mlx-community/Qwen3-4B-Instruct-2507-4bit/tree/50d427756c6b1b2fe0c0a10f67fbda1fc8e82c1b) · 约 2.3 GB**

```sh
hf download mlx-community/Qwen3-4B-Instruct-2507-4bit --revision 50d427756c6b1b2fe0c0a10f67fbda1fc8e82c1b --local-dir .local/qwen3
HF_HUB_OFFLINE=1 mlx_lm.server --model .local/qwen3 --host 127.0.0.1 --port 58736 --allowed-origins http://127.0.0.1:58736
```

**[SmolLM3 3B](https://huggingface.co/mlx-community/SmolLM3-3B-4bit/tree/d3a7e0594d6642dbcfb7d149bed8b0bdf49f95ce) · 约 1.7 GB**

```sh
hf download mlx-community/SmolLM3-3B-4bit --revision d3a7e0594d6642dbcfb7d149bed8b0bdf49f95ce --local-dir .local/smollm3
HF_HUB_OFFLINE=1 mlx_lm.server --model .local/smollm3 --host 127.0.0.1 --port 58736 --allowed-origins http://127.0.0.1:58736 --chat-template-args '{"enable_thinking":false}'
```

模型服务只用于本机实验。另开一个终端，在解压目录里用所选模型跑第八步。这里指定了 58736 端口。换模型前先在服务终端按 Ctrl+C，下一次试跑请把 sample-1 换成新目录名。

```sh
./agentyou --local default_model --port 58736 --fork-from first-seven --data-dir .local/sample-1 --once
```

从空白开始可以用 `./agentyou --local default_model --port 58736 --web --data-dir .local/empty`，请使用新目录。要做加速实验，在源码仓库根目录运行下方命令。移除 `--web` 可以观察完全没有网络资料时的选择。加速实验使用一次性记录，完成后只在标准输出保留结果。

```sh
cargo run --locked --example wakes -- default_model 58736 1797119700 --web
```

## Linux CPU

先安装 [llama.cpp b13537](https://github.com/ggml-org/llama.cpp/releases/tag/b13537) 的 `llama-server`。在新目录中下载并核对约 1.1 GB 的 [Qwen2.5 1.5B Instruct](https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/tree/91cad51170dc346986eccefdc2dd33a9da36ead9)。下载后，我们在 Linux arm64 断网容器里分别试过空白启动和分身，限用两核 CPU 和 2 GiB 内存。历史更长时可能需要更多内存。

Install `llama-server` from the release above. In a new directory, download and verify the 1.1 GB model. After the download, we tested a fresh start and a fork in a Linux arm64 container with external networking off, limited to two CPUs and 2 GiB of memory. Longer histories may need more memory.

```sh
file=qwen2.5-1.5b-instruct-q4_k_m.gguf
curl -fL --proto '=https' -o "$file" \
  "https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/resolve/91cad51170dc346986eccefdc2dd33a9da36ead9/$file" &&
printf '%s  %s\n' 6a1a2eb6d15622bf3c96857206351ba97e1af16c30d7a74ee38970e434e9407e "$file" | sha256sum -c - &&
llama-server --offline -m "$file" --alias qwen2.5 --host 127.0.0.1 --port 58736 \
  -ngl 0 -t 2 -tb 2 -np 1 -c 8192 --no-webui --cors-origins http://127.0.0.1:58736
```

在解压后的程序目录另开终端，第一行从空白开始，第二行从七步样本分出新进程。每次用新目录。

In another terminal in the extracted AgentYou directory, the first command starts from an empty journal and the second inherits seven entries. Use fresh destinations each time.

```sh
./agentyou --local qwen2.5 --port 58736 --data-dir .local/blank-cpu --once
./agentyou --local qwen2.5 --port 58736 --fork-from first-seven --data-dir .local/fork-cpu --once
```

在第二次试跑中，分身的计划未通过校验。`--once` 在记录失败后会以非零状态退出。可以用 `./agentyou --journal --data-dir .local/fork-cpu` 查看结果。原样本没有改变。

On the second trial the fork submitted an invalid plan. `--once` exits with a nonzero status after recording a failure. Inspect the result with `./agentyou --journal --data-dir .local/fork-cpu`. [All four observations](first-wake.json) are in `linux`.

## English

[First wake with Ollama](#ollama) · [Local System One](#local-system-one) · [Linux CPU](#linux-cpu)

On [Windows x64](#windows-x64), choose the Windows archive in the table above. On macOS and Linux, run `uname -sm` and choose the matching ZIP. Verify its digest against `SHA256SUMS.txt` with `sha256sum` on Linux or `shasum -a 256` on macOS. Open a terminal in the extracted directory. The ZIP contains [seven](#start-at-step-eight), [19](#start-at-step-twenty) and [25](#start-with-two-drafts-open) completed steps in three separate journals. You can also [fork before and after a new title](#fork-after-step-3-or-4). Model weights and inference servers are separate. You can [install the CLI with Cargo](#cargo). For a source build, run `cargo build --release --locked` at the repository root and use `./target/release/agentyou` in place of `./agentyou` throughout. For a debug build with a custom target directory, use `./scripts/start.sh` from the repository root. Keep the same working directory between runs. The Mac archive includes Apple Silicon and Intel code. We tested both on Apple Silicon, using Rosetta for the Intel version. The executable has an ad hoc signature and no Apple notarization. If macOS blocks it, keep the protections in place and build from source.

1. Run `./agentyou --local MODEL --port 1234 --web --data-dir .local/life`. Replace `MODEL` and the port with those of an OpenAI-compatible local server that supports JSON responses. No task is required. The program prints one JSON line per completed turn. Leave it running. Omit `--web` to turn off Wikipedia access, including search queries. Add `--once` to check once. If the last read opted to watch an article, a web-enabled check can verify its revision after at least 30 minutes. Only a newer revision wakes it early. That watch ends with the next turn.
2. Optional hosted mode replaces `--local MODEL --port 1234` with `--teamo`. It reads `TEAMOROUTER_API_KEY` from the environment. `JEV_MODEL` and `LLM_MODEL` default to `jev-1.14.0` and `deepseek-flash`. History excerpts reach the provider. Each instance can run up to 48 turns per UTC day and make up to two paid requests per turn.
3. In the same directory, run `./agentyou --journal` in another terminal. Compare the model's plan with the recorded outcome. If step 3 has a `written` outcome, `./agentyou --work 3` prints that edition. The next alarm is a Unix timestamp in seconds.
4. Try the fork command above to copy committed history. Alternatively, a new instance can begin with `--context origin.md`, a regular UTF-8 Markdown or text file of up to 16,384 bytes. Use non-sensitive material. Keep journals private.
5. Stop each process with Ctrl+C. Resume in the same working directory with its original `--data-dir`. Omit `--context`, `--fork-from`, `--fork-at` and their values.

If you stop while a model is deciding, the next start marks that step `interrupted` and keeps its alarm. **Source builds from master** save a fresh daily list before calling the model. At the next wake that day the process sees the same list and how old it is. The 0.6.10 download saves the list only when the turn finishes.

### Replicate the local setup

For Linux, use the [CPU setup](#linux-cpu) above.

On Apple Silicon with Python 3.12, run the [virtual environment setup](#复现实验使用的本机模型) above. Choose one model block. Both use MLX LM 0.32.2 and pinned weights. Qwen3 4B needs a download of about 2.3 GB. SmolLM3 3B needs about 1.7 GB and uses `enable_thinking=false`. Keep the server on loopback for local experiments. Stop it with Ctrl+C before changing models and when finished.

In another terminal, use `--local default_model --port 58736` for either setup. Run the `sample-1` command above from the extracted CLI archive for a single offline fork. Change the destination for each new trial. To start from an empty journal, use `./agentyou --local default_model --port 58736 --web --data-dir .local/empty` with a fresh directory. The `wakes` command above runs an accelerated clock from a source checkout. It uses a disposable journal and prints to stdout. Omit `--web` to turn off Wikipedia.

A read can return `sections`, the available headings. In 0.6.5 a read returns up to 4,000 characters of the introduction or 8,000 from a chosen section. A size cutoff or a fallback to the short introduction request sets `limited` to true. Earlier entries keep their original length. Longer excerpts can raise the cost of later model calls. If the process chooses to watch a section, the next check compares that same section across revisions. [What reaches the model](REACTIVE.md#what-can-it-read)

### Retrieving an old draft

In [a test with simulated responses](REACTIVE.md#what-happens-if-jev-pauses-after-a-lookup), the process wrote “Low tide” and later asked to see the draft. Jev chose rest twice. After midnight and a restart, the language model could still see the draft and revise it to “High tide”. Recalling the lookup shows the request and its outcome. To see the draft, the model needs the entry that contains it. In 0.6.2, the first Jev rest would have used up the chance to see the draft.

After two consecutive misses for the same phrase, 0.6.3 keeps the last query and each outcome and sets the plan aside for a turn. [The story about the lamp](NEXT.md#what-happened-later) shows where this helped and where it did not.

### Can it find out why it looked?

At step 7 in [`first-seven`](lookup-history.json), AgentYou asked for step 5. With the main branch, a new fork shows the writer what triggered both wakes. Creating the fork started the current turn. An alarm triggered step 5 at 02:15 UTC on the simulated clock. That was when it asked for step 3. [See both wake reasons](REACTIVE.md#what-woke-it-back-then).

At step 19 in `room-19` it proposed moving a lamp and watching for ten minutes. It actually looked up a phrase and missed. Since 0.6.4, requesting that step by number also returns the old aim, note and method in `recalled.intent`. The host leaves them in the past. A phrase lookup (`find`) searches only titles, works and saved article excerpts.

In 0.6.5 a fork can also find a passage by the heading of a section it has read. Seeing a heading in the list of choices alone adds no searchable text. [See the offline fork test](REACTIVE.md#what-a-lookup-leaves-behind).

At step 20 the latest 16 steps include 14 consecutive misses for the same phrase. The model sees that count in `same_phrase_misses` and can try again. [See how a different run carried a goal from step 8 to step 22.](DAY.md#english)

### Start at step eight

[Read both stories without installing anything](https://oklahomawhore.github.io/AgentYou/#seven). Open *Piece 1* and *Piece 2* to see the text the process could search.

All four 0.6.10 CLI archives include `first-seven`. It contains the first seven entries of [an eight-turn run](lookup-history.json) with an accelerated clock, no network and an empty starting background. We left out the eighth decision. From a source checkout, run `python3 scripts/first_seven.py` once at the root. It checks the original journal digest and refuses to overwrite an existing directory.

```sh
./agentyou --work 2 --data-dir first-seven
./agentyou --local MODEL --port 1234 --fork-from first-seven --data-dir .local/eighth --once
./agentyou --journal --data-dir .local/eighth
```

The first command prints the second piece without a model. The second runs one decision using the system clock and a local model. The third lists the seven inherited entries and the new one. Check the last line for step 8, cause `fork` and the actual outcome. The model may rest, miss a lookup or return an invalid action.

**Where did it see those words?** In these seven steps, `trace the first breath of a world` occurs five times as an aim. Neither story contains it. One fork looked for the phrase and missed. Replaying that lookup in 0.6.9 still gives `not_recalled`. An extra field, `aim_step: 7`, lets the model decide whether to look back at what happened then. [Compare the aim and the drafts](REACTIVE.md#what-a-lookup-leaves-behind)

The original 0.6.8 fork [woke twice without a model response](REACTIVE.md#can-it-lose-a-lead-during-an-outage). At step 11 it saw both titles and wrote a single sentence using them. Its next question came word for word from the aim at step 6.

Two trials with local Qwen3 4B both missed a phrase. One looked for “the hum in the silence”, the other for a transition from breath to light. Both chose to return in half an hour and left the sample untouched. See `sample_check` in [the record](lookup-history.json).

Half an hour later, both processes woke on time. One added “following first breath” to its search. The other tried exactly the same phrase. Both missed again and chose waits of 30 and 45 minutes, respectively. We stopped these two trials there. [Compare the eighth step with other models.](https://github.com/Oklahomawhore/AgentYou/issues/32)

**Same journal, another model.** In six more runs with the 0.6.2 Mac archive, each fork started from the same seven entries with the real clock, no fixed seed, no Jev and no web access. Qwen3 4B looked for “the hum in the silence” three times and missed each time. SmolLM3 3B chose steps 3, 7 and 1. The first two were records of lookups. Only step 1 held a piece of writing.

We followed each fork through step 10. One saw the first piece and tried to retrieve it again. The program [rejected an extra field](REACTIVE.md#when-a-decision-has-extra-fields). An hour later the model requested the piece again and succeeded. [Compare all six branches.](FIELD-TEST.md#six-forks-through-step-ten)

Resume with `./agentyou --local MODEL --port 1234 --data-dir .local/eighth`. For another fork, use a different fresh destination in the second command. Keep `first-seven` as a source only.

### Fork after step 3 or 4

At step 3 the phrase was missing. At step 4 it became the title of a new story. [Run the two commands above](#从第-3-步或第-4-步分出去) to start on either side of that decision. Run them in the extracted directory using a local [Ollama](#ollama) model that supports [structured output](#local-action-schema). For a source build, first run `python3 scripts/fork_sample.py room-19` if needed. After compiling from source, use `./target/release/agentyou` in place of `./agentyou`.

We picked two starting points in the same [Qwen3 4B journal](missed-phrase.json). A local Qwen2.5 0.5B model made one decision at each point, offline, with no assigned task or fixed seed. Neither fork inherited the original fifth entry.

| Inherited | Chosen action | Recorded result |
| --- | --- | --- |
| Steps 1–3 | Recall step 1 by number | Found “shadows at 3 a.m.” |
| Steps 1–4 | Find `shadows ripple like ink in water` | Found step 4 by its title |

A lookup records a step number. The text comes back on the next wake. [Both forks](fork-points.csv) wanted to wait 24 hours. The program set both alarms for the start of the next UTC day.

These forks ran a test build before 0.6.10. The first fork’s aim matched a rule for `continue` word for word. It had only one model, so nothing had chosen that direction. Since 0.6.10, the writer sees only a selected direction and no example step number.

Would it have asked for step 2 if the example had said 2? We tried four pairs of requests for each of the two inputs. Neither version asked for step 2 in any of the eight pairs. [See the decisions.](REACTIVE.md#who-picked-step-1)

We started the first fork again. With all 257 characters of the story in view, it asked for step 1 again. Its entire aim was `...`. [See that wake and the comparison with a different guide.](REACTIVE.md#what-did-it-do-with-the-first-story)

`--fork-at N` includes entry N. The fork chooses step N+1 at the current time. A gap or an unfinished entry through N stops the copy. Omit the limit to inherit all completed entries. Resume with the same destination, dropping both fork flags, their values and `--once`. The parent keeps its own history.

### Start at step twenty

This is [a different room](NEXT.md#what-happened-later). With no assigned topic, the model wrote three pieces and found the fourth entry by title at step five. Its next fourteen lookups missed. It kept asking about 10 degrees. The piece mentioned 15. Leave the twentieth decision open.

All four 0.6.10 CLI archives include `room-19`. Run the following commands in the extracted directory. For a source build, first run `python3 scripts/fork_sample.py room-19` at the repository root. This reconstructs the sample from [the published entries](missed-phrase.json), checks the SHA-256 of the 19 lines and leaves an existing directory untouched. Use `./target/release/agentyou` in place of `./agentyou` below.

```sh
./agentyou --work 4 --data-dir room-19
./agentyou --local MODEL --port 1234 --fork-from room-19 --data-dir .local/twenty --once
```

The first command reads entry 4. Only the second needs a model. Look for step 20 and cause `fork`. Compare `plan.action` with `outcome`. A recall records the number it found. The model receives the text on its next turn.

Resume with `./agentyou --local MODEL --port 1234 --data-dir .local/twenty`. To [give a second fork web access](FORKS.md#english), start it in another fresh directory. The following command contacts English Wikipedia and may send search terms chosen by the model.

```sh
./agentyou --local MODEL --port 1234 --web --fork-from room-19 --data-dir .local/twenty-web --once
```

Each fork command runs one step. To continue the online fork, drop `--fork-from room-19` and `--once`, keeping `--web` and the same destination. The two forks may see different times and available information. Even identical histories can lead to different decisions.

### Start with two drafts open

At step 24 the offline fork wrote about tilting the lamp by 25°. At step 25 it found an earlier piece by title. Both drafts go into the next decision. The model can revise either piece or choose another action.

The first two commands show the drafts in the extracted archive. Only the last one calls a local model with [schema support](#local-action-schema). Replace `MODEL` with its name. This example uses the default [Ollama](#ollama) port. For a source build, first run `python3 scripts/fork_sample.py room-25` at the repository root. After compiling from source, use `./target/release/agentyou` in place of `./agentyou`.

```sh
./agentyou --work 4 --data-dir room-25
./agentyou --work 24 --data-dir room-25
./agentyou --local MODEL --port 11434 --schema --fork-from room-25 --data-dir .local/two-drafts --once
```

Look for `plan.action.revises` to see which edition the writer chose to change. The program sets `outcome.same_text_as` when a body matches an older piece exactly. [In our run](FORKS.md#what-did-it-do-with-both-drafts) the server failed at step 26. At step 27 the writer copied the earlier draft. Neither step is in the sample.

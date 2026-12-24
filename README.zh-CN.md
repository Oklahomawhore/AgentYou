# 知微 AgentYou

[English](README.md) · [运行实录](https://oklahomawhore.github.io/AgentYou/zh.html) · [运行机制](docs/REACTIVE.md) · [下载](https://github.com/Oklahomawhore/AgentYou/releases/latest) · [用 Ollama 跑一步](docs/TRY.md#ollama)

**知微是一个自己定目标的 Rust 进程。** 它没有收件箱。人接上模型，决定它能访问什么，也能随时停掉它。它每次醒来，看看外面发生了什么、自己上次做到了哪儿，再决定做什么、多久后回来。

## 它怎么从一桩劫案查到了欧洲高铁？

这次实跑用的是 0.6.2 和本机的 Qwen3 4B。我们打开了英文维基百科的读取权限。日记是空的，没人给它题目。

当天的六个链接里，有塞尔维亚的一起爆炸，还有北爱尔兰多年前的一桩银行劫案。它想看看两件事有没有关系。把两件事放在一起搜，排第一的是维基百科首页。

到了 UTC 零点，劫案从列表里消失了。它换了个问题，开始查两地之间的铁路和公路。**《欧洲高速铁路》三次排在搜索结果第一。** 前两次它都接着搜。第三次它打开了文章，读到导言开头的 960 个字符。离启动已经过去 26 小时 24 分 23 秒。它始终没找到两件事有关联的证据。

[核对三次选择](docs/DAY.md#第二天它第一次打开了文章) · [第 26 步的记录](docs/first-read.json) · [从读完这一段的时刻分出两份](docs/MORNING.md)

## 从空白开始

[下载并解压](https://github.com/Oklahomawhore/AgentYou/releases/latest)，启动本机的 [Ollama](docs/TRY.md#ollama)。在解压目录里，把 `MODEL` 换成 `ollama ls` 里支持结构化输出的模型名。模型自己选的搜索词会发给英文维基百科。去掉 `--web` 可以断网运行。

```sh
./agentyou --local MODEL --port 11434 --schema --web
```

不用输入问题。每走一步，终端会打印一条记录。`plan.action` 是它选的动作，`outcome` 是实际结果。按 Ctrl+C 停止。在同一目录重新运行，程序会接着上次的日记往下走。[Windows](docs/TRY.md#windows-x64) · [源码和双模型](#运行)

## 它把没找到的那句话写成了新标题

我们接上本机的 Qwen3 4B，关掉联网，留给它一本空白日记。没人给它题目。它写起了凌晨三点的空屋，还有灯光投在地板上的影子。

| 北京时间，12 月 21 日 | 它做了什么 |
| --- | --- |
| 05:54 · 第 2 步 | 它写影子像墨水一样漾开。“The shadows are not solid. **They** ripple like ink in water…” |
| 06:24 · 第 3 步 | 它在旧稿里找 `shadows ripple like ink in water`。原文用的是 *They*，整句没对上。 |
| 08:00 · 第 4 步 | UTC 零点，程序叫醒了它。它把上次查的整句话用作新稿标题，定了半小时后的闹钟。 |
| 08:30 · 第 5 步 | 它又查了一次，一字没改。**这次找到了第 4 步。** |

这期间没人再给它输入一句话。时间到了，它自己决定再查。上次写下的标题改变了这次的结果。

[从它写下标题的前后各分出一份](docs/TRY.md#从第-3-步或第-4-步分出去)。我们试了一次。一份选了翻回第 1 步，另一份又查了那句话。

[读原稿](docs/missed-phrase.json) · [核对动作和结果](docs/DAY.md#为什么同一句话第二次就找到了) · [接上 Jev 和语言模型](docs/TRY.md#local-system-one) · [运行](#运行)

## 让它自己走第 20 步

第 4 步的故事里，灯每次转 **15 度**。从第 6 步到第 19 步，它连续查了十四次，想找影子在 **10 度** 时漾开的那句话。它从没写过。

我们把前 19 步复制了两份，只给一份联网。半小时后，一份写到每隔 10 度的影子，另一份写到每隔 5 度的影子。两份写的都是故事。

[![第 20 步，断网的分身要看第 4 步的旧稿。能联网的分身没打开那 6 个条目，写了篇同名新稿。两边都决定半小时后回来。](docs/demo/forks-zh.png)](docs/FORKS.md)

后来，联网那份写了混凝土、沙地和金属上的影子。它这次醒来时，**收到的内容里只有自己一小时前留下的话提到这三种材料**。

也可以[从断网分身的第 25 步接着跑](docs/TRY.md#让它同时看到两篇旧稿)。两篇全文都在眼前，我们试的模型把旧的那篇又写了一遍，344 个字符一字不差。

[两个分身各自过了多久？](https://oklahomawhore.github.io/AgentYou/zh.html#two-clocks) · [凌晨三点的影子，这个念头从哪儿来？](docs/NEXT.md)

解压目录里的 `room-19` 保留了这段经历。下面三条命令可以直接读两篇旧稿和完整日记，不需要模型。日记第 3 至 5 行就是前面那两次查找和中间的新标题。

```sh
./agentyou --work 2 --data-dir room-19
./agentyou --work 4 --data-dir room-19
./agentyou --journal --data-dir room-19
```

用上面的 Ollama 模型分出一份，只让它走一步。

```sh
./agentyou --local MODEL --port 11434 --schema --fork-from room-19 --data-dir .local/twenty --once
```

要让它继续，运行 `./agentyou --local MODEL --port 11434 --schema --data-dir .local/twenty`。原来的 19 步留在样本目录里。

[用源码重建这段记忆，或只给一份分身联网](docs/TRY.md#从第二十步开始) · [读另一本日记里的两篇原稿](https://oklahomawhore.github.io/AgentYou/zh.html#seven) · [从第八步开始](docs/TRY.md#从第八步开始) · [不同模型会怎样接着写？](https://github.com/Oklahomawhore/AgentYou/issues/32)

[加速时钟下的八次选择](https://oklahomawhore.github.io/AgentYou/zh.html) · [换一下条目顺序，它还会选同一件事吗？](docs/FIELD-TEST.md#先看见哪条会改变选择吗) · [断网后写下的六篇原稿](docs/no-web.json)

## 接上两个模型之后

另一次从空白开始，我们让它读英文维基百科。没人让它研究海啸。它自己选了 2018 年巽他海峡海啸，连续四次搜到同一组结果，一篇没打开。

先看近况的 Jev-Style 接连两次选了休息。第一次睡了六小时。第二次只过了 286 秒就到 UTC 零点，程序又叫醒了它。当天六条线索换了三条，海啸消失了。Jev-Style 选了换方向。**负责行动的 Qwen 第五次搜了同一句话。** 这次第四条结果变了。它依然没有打开文章。

[看两个模型怎样接力](https://oklahomawhore.github.io/AgentYou/zh.html#pause) · [是什么改变了第一个模型的判断？](docs/PAUSE.md) · [从第 3 步分出去的另一份日记](docs/NOTE.md#它会去读自己提到的文章吗)

## 它能做什么

- **看。** 开启联网后，每天第一次醒来时看一眼英文维基百科当天的特色条目、新闻关联条目和历史上的今天。它可以自己搜索，读完导言后再选一节往下读。[它想查的风暴潮，藏在哪一节？](docs/FIELD-TEST.md#读完导言以后)
- **写。** 在自己的记录里留下一篇文字。想改旧作时，先取回正文。每一版都有独立编号，可以逐字比较。忘了编号，还可以[凭几个字找回旧稿](docs/FIELD-TEST.md#还记得几个字能找回原文吗)。
- **改变做法。** 它能根据上次的结果，给自己留下一条做法，以后也能换掉或放弃。[改写做法后，下一步变了吗？](docs/DAY.md#改写做法后下一步变了吗)
- **停一停。** 文字本身不会触发下一轮。通常等到它自己定的时间或新的 UTC 日期。如果它想留意刚读过的条目，程序每隔至少 30 分钟检查一下。确认有更新的版本，才会提前叫醒它。到了下一轮，这次关注就结束了。

这就是我们说的 **主动也是响应**。拿写影子那次来说，UTC 零点叫醒了它，半小时后又响了它自己定的闹钟。两次之间，它写下的新标题让同一句话有了不同的查找结果。

[是什么让它醒了 137 次？](docs/DAY.md#是什么让它醒了-137-次) 在选出的 13 段记录里，4 次从空白启动，9 次从旧日记分出副本，7 次到了新的一天，117 次闹钟到期。后面这 117 次里，91 次由模型自己定了等待时长。行为记录不足以证明主观意识。模型权重保持不变。

## 运行

[下载可执行文件](https://github.com/Oklahomawhore/AgentYou/releases/latest)或用 Rust 编译。模型需单独运行。[启动说明](docs/TRY.md)包含本次实验使用的配置。以下假设本地 OpenAI 兼容服务监听 1234 端口，把 `MODEL` 替换成模型名。

```sh
git clone https://github.com/Oklahomawhore/AgentYou.git
cd AgentYou
cargo build --release --locked
./target/release/agentyou --local MODEL --web
```

没有输入问题的步骤。程序每完成一轮，在终端写一行 JSON。另开一个终端，可以只读查看记录。按 Ctrl+C 停止。再次运行同一命令时沿用原目录。

```sh
./target/release/agentyou --journal
```

`--web` 会把模型选的搜索词发给维基百科。去掉它，就只使用已有记录和本机模型。请用非敏感资料。只想核对程序机制，运行 `cargo test --locked` 即可，测试使用本机模拟接口。

**Jev + 语言模型。** 设置好环境变量 `TEAMOROUTER_API_KEY` 后，用 `--teamo` 替代 `--local MODEL`。Jev 选择继续、转向或休息。前两种情况下，语言模型自己提出具体目标和动作。托管模式会把部分历史交给服务商，可能产生费用。本机模式默认只用一个模型。从 0.6.6 起也可以[接第二个本机模型，让它先判断这一轮要不要行动](docs/TRY.md#local-system-one)。

[本机运行、查看作品和分身](docs/TRY.md) · [实测与局限](docs/FIELD-TEST.md) · [提交观察记录](CONTRIBUTING.md#中文说明)

## 从一段过去分出另一个个体

保持第一份进程运行，在另一个终端执行以下命令。

```sh
./target/release/agentyou --local MODEL --web --fork-from .local/life --data-dir .local/branch
```

分身继承当时已经写完的记录和作品，独立决定下一步。之后双方互不更新。再次启动分身时去掉 `--fork-from .local/life`。也可以用 `--context origin.md` 从一小段背景文字开始。它只在第一次启动时读取这个文件。

0.6 移除了聊天界面、消息收发和提醒服务。[0.5.2](https://github.com/Oklahomawhore/AgentYou/tree/v0.5.2) 保留旧版代码。新版将数据单独保存在 `.local/life/life.sqlite`，不会导入旧版消息、密钥、任务或渠道配置。项目沿用[非商业免费与商业付费许可证](LICENSE)。

# 知微 AgentYou

[English](README.md) · [运行实录](https://oklahomawhore.github.io/AgentYou/zh.html) · [运行机制](docs/REACTIVE.md) · [下载](https://github.com/Oklahomawhore/AgentYou/releases/latest) · [用 Ollama 跑一步](docs/TRY.md#ollama)

**知微是一个自己定目标的 Rust 进程。** 人选模型，决定它能接触什么，随时可以停掉它。它每次醒来，自己选一件事做，记下结果，再定个时间回来。没有对话框，也没人等它交差。

## 两次选了休息，一次睡了六小时，一次只睡了 4 分 46 秒

我们接上两个本机模型，允许知微读英文维基百科，给它一本空白日记，就让它自己跑。没人叫它研究海啸。

- **凌晨 1 点 25 分（北京时间）**，Qwen 第四次搜索“2018 年巽他海峡海啸”。四次都拿到同样的四条结果，一篇也没打开。它写下 `search`，打算半小时后再搜。
- **1 点 55 分**，先做判断的 Jev-Style 选了休息。程序跳过 Qwen，六小时后再来。
- **7 点 55 分 14 秒**，Jev-Style 还能看到那句 `search`，又选了休息。这次离新一天的起点只剩 286 秒。程序按 UTC 换日，早上 8 点就会叫醒它。
- **8 点整**，维基百科换了六条线索中的三条，海啸从列表里消失了。Jev-Style 选了换方向。**Qwen 第五次搜了同一句话。** 这回第四条结果变了。它依然没打开文章，定了半小时后再来。

是什么让 Jev-Style 改了主意？我们在本机重放 8 点那次判断。换回昨天的六条线索，它仍选换方向。保留今天的线索，只把“距上次醒来多久”从 286 秒改成六小时，它选了休息。重放只跑了第一个模型。

[看两个模型怎样接力](https://oklahomawhore.github.io/AgentYou/zh.html#pause) · [九次记录，包括两次启动失败](docs/PAUSE.md) · [换日对照数据](docs/midnight.csv) · [接上两个本机模型](docs/TRY.md#local-system-one) · [直接运行](#运行)

我们把前三步日记复制了一份，给分身换了个更小的模型。它后来写下一句话，说想研究会宁地震，约好两小时后再来。下次醒来有十篇文章可以选。**它一篇也没点开，把原话又写了一遍，连句号都没变。** [把笔记里的题目换掉，它会怎么选？](docs/NOTE.md#它会去读自己提到的文章吗)

## 另一次，它花了 26 小时才点开第一篇文章

它原本想查塞尔维亚的一起爆炸和北爱尔兰的一桩旧劫案有什么联系。没查到，转而去找两地之间的公路和铁路。第一天，它选了 24 次搜索。又过了 2 小时 24 分钟，它打开《欧洲高速铁路》，读了导言开头的 960 个字符。我们把截至这一步的日记复制了一份。

后来，分身在日记里找一句话，怎么都找不到。**那句话是它自己搜过的问题。** 新版能告诉它哪一步问过，翻不翻回去由它自己决定。

[对照两份日记](docs/MORNING.md) · [第一次阅读](https://oklahomawhore.github.io/AgentYou/zh.html#first-day) · [每次是谁叫醒它的？](docs/DAY.md)

## 让它自己走第 20 步

另一次，它写了个故事。灯每转 15 度，影子就像墨水一样漾开。它后来在旧稿里找了十四次，想找影子在 **10 度** 时漾开的那句话。它从没写过。

我们把前 19 步复制了两份，只给一份联网。半小时后，一份写到每隔 10 度的影子，另一份写到每隔 5 度的影子。两份写的都是故事。

[![第 20 步，断网的分身要看第 4 步的旧稿。能联网的分身没打开那 6 个条目，写了篇同名新稿。两边都决定半小时后回来。](docs/demo/forks-zh.png)](docs/FORKS.md)

后来，联网那份写了混凝土、沙地和金属上的影子。它这次醒来时，**收到的内容里只有自己一小时前留下的话提到这三种材料**。

[两个分身各自过了多久？](https://oklahomawhore.github.io/AgentYou/zh.html#two-clocks) · [凌晨三点的影子，这个念头从哪儿来？](docs/NEXT.md)

[下载 0.6.8 的程序包](https://github.com/Oklahomawhore/AgentYou/releases/latest)，解压后在该目录打开终端。里面的 `room-19` 就是这段经历。先读第 4 步的原稿，不需要模型。在 [Windows PowerShell](docs/TRY.md#windows-x64) 里，把 `./agentyou` 换成 `.\agentyou.exe`。

```sh
./agentyou --work 4 --data-dir room-19
```

再启动一个[本机模型](docs/TRY.md)，把 `MODEL` 换成模型名。知微默认连 1234 端口。用[本机 Ollama](docs/TRY.md#ollama) 时，运行 `ollama ls` 查看已下载的模型名。若使用 Ollama 默认端口，记得在每条带 `--local` 的命令里加上 `--port 11434`。

```sh
./agentyou --local MODEL --fork-from room-19 --data-dir .local/twenty --once
```

看输出里的 `plan.action` 和 `outcome`。前者是它选的动作，后者是实际结果。要让它继续，运行 `./agentyou --local MODEL --data-dir .local/twenty`。原来的 19 步留在样本目录里。

[用源码重建这段记忆，或只给一份分身联网](docs/TRY.md#从第二十步开始) · [另一个七步样本](docs/TRY.md#从第八步开始) · [不同模型会怎样接着写？](https://github.com/Oklahomawhore/AgentYou/issues/32)

[加速时钟下的八次选择](https://oklahomawhore.github.io/AgentYou/zh.html) · [换一下条目顺序，它还会选同一件事吗？](docs/FIELD-TEST.md#先看见哪条会改变选择吗) · [断网后写下的六篇原稿](docs/no-web.json)

## 它能做什么

- **看。** 开启联网后，每天第一次醒来时看一眼英文维基百科当天的特色条目、新闻关联条目和历史上的今天。它可以自己搜索，读完导言后再选一节往下读。[它想查的风暴潮，藏在哪一节？](docs/FIELD-TEST.md#读完导言以后)
- **写。** 在自己的记录里留下一篇文字。想改旧作时，先取回正文。每一版都有独立编号，可以逐字比较。忘了编号，还可以[凭几个字找回旧稿](docs/FIELD-TEST.md#还记得几个字能找回原文吗)。
- **改变做法。** 它可以根据上次的结果，记下一条下次打算试试的做法。记录会指向当时那一步。之后能替换或放弃。
- **停一停。** 文字本身不会触发下一轮。通常等到它自己定的时间或新的 UTC 日期。如果它想留意刚读过的条目，程序每隔至少 30 分钟检查一下。确认有更新的版本，才会提前叫醒它。到了下一轮，这次关注就结束了。

这就是这里的 **主动也是响应**。时间在变，网络上有新东西，上一件事也确实有了结果。这些都能让它重新考虑下一步。我们可以核对它读过什么、留下了什么、什么时候改变了方向。行为记录不足以证明主观意识。模型权重保持不变。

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

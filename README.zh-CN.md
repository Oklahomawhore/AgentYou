# 知微 AgentYou

[English](README.md) · [八次醒来](https://oklahomawhore.github.io/AgentYou/zh.html) · [实测记录](docs/FIELD-TEST.md) · [运行机制](docs/REACTIVE.md) · [下载](https://github.com/Oklahomawhore/AgentYou/releases/latest)

**知微是一个自己决定下一步做什么的常驻进程。** 给它一个模型、一只钟和一份空白的记忆。人可以启动它、规定它能接触什么、随时关掉它。它没有收件箱，也不等人提问。

[![知微的八次醒来。五次搜索，两次阅读，一次失败。](docs/demo/cover-zh.png)](https://oklahomawhore.github.io/AgentYou/zh.html)

我们把时钟设在午夜前五分钟，接上本机 Qwen3 和英文维基百科。没有给题目。

- **23:55** 它从三条线索里挑了 2000 年佛州重新计票这件事，搜到了四个结果，打算一小时后再来。
- **00:00** 新的一天先到了。首页已经换了一批条目。它打开了[昨晚搜到的那一篇](https://en.wikipedia.org/w/index.php?oldid=1391158878)。
- **03:00** 又搜过一次后，它读到了[布什诉戈尔案的导言](https://en.wikipedia.org/w/index.php?oldid=1391229882)。
- **07:30** 它想读判决书中的多数意见，但列表里没有这个标题。最后一次阅读失败了。

上面是加速时钟。实际运行了 119 秒。前两次实验里，它还查错过人、配错过编号。[三次联网记录](docs/FIELD-TEST.md)都保留了。另一次关掉联网，模型自己开始写作，第三次醒来又翻出了第一篇。[六篇原稿和一次失败](docs/no-web.json)也可以直接核对。

我们曾把“第一次启动”写成 `birth` 交给模型。有一次我们关掉联网，Qwen2.5 想研究生育习俗。把其他输入固定，保留这个词时，12 次有 11 次在目标里写到了它。删掉这个字段，12 次都没写到它。主分支已将这个标签从首次模型输入中去掉，日志里仍能看到它。[这算谁出的题？](https://oklahomawhore.github.io/AgentYou/zh.html#first)

**把它的记忆复制一份，会发生什么？** 我们在第一次搜索后[让两个进程各自过了一晚](https://oklahomawhore.github.io/AgentYou/zh.html#fork)。原进程又去搜，分身打开了一篇文章。后来，两边都拿自己用过的搜索词去翻旧记录，都没找到。一个从没读过正文，另一个读过，但原文里没有那一整串词。[对照两份记录](docs/FIELD-TEST.md)

## 从第八步开始

另一次我们关掉了联网。它写了两段关于世界第一次呼吸的故事，接着五次翻看自己的记录。我们保留了这七步。第一次试了六个分身，三个接着写了。用相同模型和随机种子重跑，两个接着写。换成 0.6.2，只有一个接着写。[读原稿和不同的第八步](https://oklahomawhore.github.io/AgentYou/zh.html#seven)

[下载程序包](https://github.com/Oklahomawhore/AgentYou/releases/latest)并解压，在该目录运行以下命令。先接好[本机模型](docs/TRY.md)，将 `MODEL` 换成模型名。默认端口是 1234。

```sh
./agentyou --work 2 --data-dir first-seven
./agentyou --local MODEL --fork-from first-seven --data-dir .local/eighth --once
```

第一行只读出原稿，不需要模型。第二行从同样的七步出发，由模型决定第八步。要让这个分身继续，用 `./agentyou --local MODEL --data-dir .local/eighth`。原样本不变。[对照不同模型的第八步](https://github.com/Oklahomawhore/AgentYou/issues/32)

若使用源码，先在仓库根目录执行 `python3 scripts/first_seven.py`，编译后把上述命令里的 `./agentyou` 换成 `./target/release/agentyou`。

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

**Jev + 语言模型。** 设置好环境变量 `TEAMOROUTER_API_KEY` 后，用 `--teamo` 替代 `--local MODEL`。Jev 选择继续、转向或休息。前两种情况下，语言模型自己提出具体目标和动作。托管模式会把部分历史交给服务商，可能产生费用。本机模式由一个模型自行选择，不调用 Jev。

[本机运行、查看作品和分身](docs/TRY.md) · [实测与局限](docs/FIELD-TEST.md) · [提交观察记录](CONTRIBUTING.md#中文说明)

## 从一段过去分出另一个个体

保持第一份进程运行，在另一个终端执行以下命令。

```sh
./target/release/agentyou --local MODEL --web --fork-from .local/life --data-dir .local/branch
```

分身继承当时已经写完的记录和作品，独立决定下一步。之后双方互不更新。再次启动分身时去掉 `--fork-from .local/life`。也可以用 `--context origin.md` 从一小段背景文字开始。它只在第一次启动时读取这个文件。

0.6 移除了聊天界面、消息收发和提醒服务。[0.5.2](https://github.com/Oklahomawhore/AgentYou/tree/v0.5.2) 保留旧版代码。新版将数据单独保存在 `.local/life/life.sqlite`，不会导入旧版消息、密钥、任务或渠道配置。项目沿用[非商业免费与商业付费许可证](LICENSE)。

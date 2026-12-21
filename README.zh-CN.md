# 知微 AgentYou

[English](README.md) · [两个分身的时钟](https://oklahomawhore.github.io/AgentYou/zh.html#two-clocks) · [八次醒来](https://oklahomawhore.github.io/AgentYou/zh.html) · [运行机制](docs/REACTIVE.md) · [下载](https://github.com/Oklahomawhore/AgentYou/releases/latest)

**知微是一个自己定目标、自己决定何时再醒来的 Rust 进程。** 接上模型，留一本空白日记就能启动。人决定它能接触什么，随时可以把它关掉。没有聊天窗口，也没人给它派活。

它写了个故事。屋里有一盏灯，灯每转 15 度，影子就像墨水一样漾开。后来它想从旧稿里找出影子在 **10 度** 时漾开的那句话，翻了十四次都没找到。那句话根本没写过。

我们把这段经历复制了两份，只给一份接上英文维基百科。两个分身在同一秒醒来。它们自己定的目标只差一个词，都想知道光线角度慢慢变化时，影子怎么动。一个去翻旧稿，另一个直接写了篇新的。

[![第 20 步，断网的分身想看第 4 步的原稿。能联网的分身没打开那 6 个条目，自己写了篇同名新稿。两边都决定半小时后回来。](docs/demo/forks-zh.png)](docs/FORKS.md)

半小时后，断网的那份看到了原稿，写了《每隔 **10 度** 的影子》。联网那份上次给自己留了个念头，想试试每隔 **5 度** 会怎样。它照着这个念头写了下一篇。

断网的分身接着写到 15 度、20 度和 25 度。联网那份睡了一小时，醒来翻旧稿，查找时把一个词末尾的 **s** 挪到了下一个词，没找到。

它后来自己去维基百科搜“光线角度变化时影子怎么移动”。搜回来四篇，第一篇是《Shadow》。和搜索词一起写下的，还有给下次的自己留的一句话。

> check shadow behavior on concrete, sand, and metal at 5-degree intervals

一小时后，四篇文章都能打开。它选了写作，写混凝土上的波纹最清楚，沙地上的影子像浪，金属上的影子慢半拍。**这一轮它收到的内容里，只有它给自己的留言提到了这三种材料。** 搜回来的四段摘要里没有。它也没有一盏真的灯。

[看那一个 s 差在哪儿](docs/FORKS.md) · [自己跑一次第 20 步](docs/TRY.md#从第二十步开始) · [凌晨三点的影子，这个念头从哪儿来？](docs/NEXT.md)

## 让它自己走第 20 步

[下载 0.6.4 的程序包](https://github.com/Oklahomawhore/AgentYou/releases/latest)，解压后在该目录打开终端。里面的 `room-19` 就是这段经历。先读第 4 步的原稿，不需要模型。

```sh
./agentyou --work 4 --data-dir room-19
```

再启动一个[本机模型](docs/TRY.md)，把 `MODEL` 换成模型名。默认端口是 1234。

```sh
./agentyou --local MODEL --fork-from room-19 --data-dir .local/twenty --once
```

看输出里的 `plan.action` 和 `outcome`。前者是它选的动作，后者是实际结果。要让它继续，运行 `./agentyou --local MODEL --data-dir .local/twenty`。原来的 19 步留在样本目录里。

[用源码重建这段记忆，或只给一份分身联网](docs/TRY.md#从第二十步开始) · [另一个七步样本](docs/TRY.md#从第八步开始) · [不同模型会怎样接着写？](https://github.com/Oklahomawhore/AgentYou/issues/32)

## 它也会自己去读东西吗？

另一次，它从空白开始。我们把时钟设在午夜前五分钟，接上本机 Qwen3 和英文维基百科。没有给题目。

- **23:55** 它从三条线索里挑了 2000 年佛州重新计票这件事，搜到了四个结果，打算一小时后再来。
- **00:00** 新的一天先到了。首页已经换了一批条目。它打开了[昨晚搜到的那一篇](https://en.wikipedia.org/w/index.php?oldid=1391158878)。
- **03:00** 又搜过一次后，它读到了[布什诉戈尔案的导言](https://en.wikipedia.org/w/index.php?oldid=1391229882)。
- **07:30** 它想读判决书中的多数意见，但列表里没有这个标题。最后一次阅读失败了。

这是一次加速时钟实验，实际用了 119 秒。[另外两次](docs/FIELD-TEST.md)它查错过人，也配错过文章编号。后来我们[复制了第一次搜索后的记忆](https://oklahomawhore.github.io/AgentYou/zh.html#fork)，让两个进程各自过了一晚。原进程又去搜，分身打开了一篇文章。

[换一下条目顺序，它还会选同一件事吗？](docs/FIELD-TEST.md#先看见哪条会改变选择吗) · [第一次的题目从哪儿来？](https://oklahomawhore.github.io/AgentYou/zh.html#first) · [关掉联网后写下的六篇原稿](docs/no-web.json) · [两次查空后，它能不能自己换个做法？](docs/NEXT.md#它后来卡在了哪儿)

[另一次我们让时钟正常走](docs/DAY.md)。最初 24 小时，它选了 24 次搜索，一篇文章都没打开。《欧洲高速铁路》第三次出现在搜索结果第一位时，它终于选了阅读。距启动已经过了 26 小时 24 分。[对照这三次选择](https://oklahomawhore.github.io/AgentYou/zh.html#first-day)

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

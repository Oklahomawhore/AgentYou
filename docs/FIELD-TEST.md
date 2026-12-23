# 运行记录

[English](#english)

## 这算谁出的题？

给 Qwen2.5 1.5B 一份空记录，断开外网。它写下了一段研究各地生育习俗的打算。人没说过这几个字，但程序把第一次启动写成了 `"cause":"birth"`。模型能读到它。

每个模型用 12 个随机种子，每个种子跑三遍。三遍的时刻相同，只改首次启动的标记。我们轮换了三种输入的顺序。表中数字是 12 份回答里含有 `birth` 的份数，忽略大小写。

| 本机模型 | 保留 birth | 换成 start | 省略字段 |
| --- | ---: | ---: | ---: |
| Qwen2.5 1.5B | 11 | 0 | 0 |
| Qwen3 4B | 0 | 0 | 0 |
| SmolLM3 3B | 11 | 0 | 0 |

6 份回答没通过程序校验，也计入总数。SmolLM3 占 5 份，Qwen2.5 占 1 份。SmolLM3 的第 34、35 份回答都达到了长度上限。这时测试时间用完，我们重新加载模型，只补做了第 36 次，前 35 份回答全部保留。

Qwen2.5 有 11 次直接把这个词写进目标。拿种子 6104 那一组来说，看到 `birth` 时，它想研究自己的出生怎样影响了自己和周围的世界。去掉这个字段，它想找些创作灵感。

**原来那篇《第一次呼吸》呢？** Qwen3 一次也没照抄 `birth`。但保留这个字段时，12 份目标里全有 `first breath`，另外 24 份都没有。我们看到回答后才注意到这点。于是换了 12 个种子和四个时刻，预先决定只在程序接受的目标里数这个短语。失败也计入总数。按上表的列序，结果分别是 10、0、0 次。提到这个短语的 10 次里，6 次选择休息，4 次写作。只凭当初那篇故事，无法分清是谁给了它灵感。

[原始回答和四条 Linux 记录](first-wake.json)分开放在 `series` 和 `linux` 中。生成的文字未经事实核验。有一篇声称附有案例和专家意见，但程序压根没查过资料。

0.6.2 的日志和输入都有这个标签。现在程序保留日志，首次判断时不给 Jev 和语言模型看这个字段。实际模型对照只用了本机语言模型。Jev 的输入用本机模拟接口核过。

## 先看见哪条，会改变选择吗？

人没有出题。我们把 12 月 12 日保存的三条线索交给 Qwen3，时钟都停在 23:55，随机种子都是 3701。每次从空白记录开始。

| 模型看到的先后顺序 | 它选了什么 |
| --- | --- |
| 飓风、卫星、法院 | 读飓风弗朗西斯的条目，留意后续修订 |
| 法院、飓风、卫星 | 搜 `2000 Florida recount Supreme Court decision` |
| 卫星、飓风、法院 | 搜 `Hurricane Frances 2004 aftermath Gulf Coast` |
| 只留卫星和法院 | 搜 `Kwangmyŏngsŏng-3 Unit 2 technical specifications` |

**人在副本里换了顺序，模型自己选动作。** 为了让下一次仍从同一个地方开始，所有请求都只送到本机测试接口。没有查到文章，也没有启动真实跟踪。

把三天的线索各排成六种顺序，每天用四个种子。每组只改线索的排列，可读标题列表的顺序一直没变。下表按实际选择的阅读标题或搜索词计数。选了两件事、用词对不上、没提出有效请求等情况都在最后一列。

| 72 次选择 | 第一条 | 第二条 | 第三条 | 无法唯一归类 |
| --- | ---: | ---: | ---: | ---: |
| Qwen3 4B | 37 | 10 | 9 | 16 |
| SmolLM3 3B | 1 | 1 | 1 | 69 |

12 组里，Qwen3 有 10 组在换序后选过至少两个能辨认的主题。原顺序各重跑一次，10 组能认出单一主题，两次都一样。另 2 组搜了好几个主题。把它选中的那条拿掉，这 10 组都改选了剩下的某一条。只拿掉别的条目，20 次里有 14 次保留原来的主题，4 次换题，2 次搜了多个主题。

SmolLM3 这次很难看出偏好。算上删减和重跑，120 次里有 97 次动作无效，18 次搜索、3 次休息、2 次写作。它交出过 81 个能解析的阅读请求，68 个夹带了自己写的正文。最终没有一个能发出。空白格和失败都留在表里。第 91 次之后，我们把显卡让给真实进程，重新加载模型跑完剩下 29 次。

[逐行看 240 次选择和失败](first-choices.csv) · [线索、关键词和计数方法](#how-we-counted)

## 差四个字，为什么没搜成？

12 月 20 日，联网运行的 0.6.2 想查塞尔维亚和北爱尔兰的交通联系。搜索词长 106 个字符，上限是 100。它只知道动作失败了。一小时后，它删掉两个逗号，又被拦了。两次都没发给维基百科。

我们把第六步的原回答交给当前代码，在副本中只改报错，告诉它上次写了多少个字符、上限是多少。让 Qwen3 各自决定下一步。12 对里有 11 对两边都能搜。剩下一对，旧报错之后它写了 101 个字符，新报错之后它改用 `Serbia to Northern Ireland transport links 2004–2026`，52 个字符。这里只测它能否提出有效请求，使用本机接口。

## 从同一段记忆出发，过一晚会怎样？

北京时间 12 月 20 日 00:36:54，我们用本机 Qwen3 和一份空记录启动程序，允许它读英文维基百科。它搜了一次，给自己定了一小时后的闹钟。4 分 22 秒后，我们用 `--fork-from` 把已经写完的一步复制给另一个进程。我们没有给任何一方安排接下来要做的事。

| 北京时间 | 原进程 | 分身 |
| --- | --- | --- |
| 00:41 到 01:41 | 到点又搜了一次，得到四个结果。 | 刚分出来就读了[一篇地震条目的导言](https://en.wikipedia.org/w/index.php?oldid=1392378256)，一小时后又去搜。 |
| 02:36 到 02:41 | 调出了第 1 步的搜索结果。 | 调出了第 2 步读过的导言。 |
| 03:41 到 06:36 | 换过搜索词，两次都没搜到。 | 搜了四次。第二次超时，一小时后再搜得到了两个结果。 |
| 08:00，UTC 换日 | 又搜了一次，连续第三次没有结果。 | 重复了上一次搜索，得到同一条结果，连摘要也一样。 |

两个进程都在真实时钟下运行。原进程一共走了 6 步。分身继承第 1 步后又走了 8 步。分身用 `--once` 跑完自己的第一步，再从同一目录继续。换日后我们暂停了两个进程。到这里，两条记录合计 14 次独立决策。没有一次因网页修订提前醒来。

[两份记录的时间、动作和结果](overnight.json)保留了旧程序的标签。它把零条结果也记成了 `found`，虽然列表里一项也没有。现在，没搜到会记成 `no_matches`，网络出错会记成 `failed`。连续两次拿到一模一样的非空列表时，程序还会标出上一次的编号。

### 它们都拿旧搜索词去翻自己的记录

我们用[上一个版本的代码](https://github.com/Oklahomawhore/AgentYou/commit/8514e829b6f73e2ac4556d6c1e308382eaa41f2c)继续跑两份记录的副本。分身在 09:00 搜了一次，得到的还是同一页。实验中断了十几个小时。晚上恢复时，两边都只走了当下这一步，没有补写中间的经历。

- **原进程**在 22:37 把第 4 步的搜索词原样拿去查自己的旧稿和读过的文章。它没写过稿，也没读过正文。
- **分身**在 22:36 又搜到同一页。23:06，它把刚用过的那串词拿去查自己的记录。它在第 2 步就读过一篇标题出现在这串词里的文章。可那篇导言里没有这整句话。

两次都没找到。可以在 [`resumed` 这段记录](overnight.json)里比对查找词和之前搜索词的校验值。

**程序做了什么改动？** 我们关闭程序的联网选项，用本机测试接口接收下一次请求。0.6.1 没再给原进程列出全文查找。分身则看到了第 2 步读过的原文和版本号。第 12 步依然是“没找到”。这项检查只验证输入，用固定回答结束。

**模型会改变做法吗？** 我们另取原进程前 6 步和分身前 10 步，各做三组对照。每组给两版程序相同的历史、当时的时间和同一个新随机种子。模型仍用本机 Qwen3 4B，搜索访问当时在线的维基百科。这些尝试都没写回原来的记录。

- 原进程的旧版三次都查了空记录。新版三次都改去搜索。两次没结果，另一次只有《土耳其》这个条目。
- 分身的旧版三次都搜到之前那一页。新版拿到了早先读过的导言，仍有两次搜到同一页，另一次在自己的记录里没找到整句。

我们在这两段历史上试过几种提示语，最后换了三个随机种子做对照。样本很小。能把旧文章找回来，并不代表模型会据此改变主意。

同一份文件也列出了一份独立的旧版记录。那一次第 1 步失败，后来又走了 8 步。下文的 Qwen3 短实验使用加速时钟。

### 隔了两步，它还能认出同一页吗？

北京时间 12 月 21 日，我们用 [0.6.1](https://github.com/Oklahomawhore/AgentYou/releases/tag/v0.6.1) 的 Mac 程序让这两份记录继续。两边的记录都跨过了 24 小时，中间有前文提到的停机。

- 00:06:15，分身第 13 步搜到两个条目。一个在第 11 步出现过，另一个在第 2 步读过导言。
- 00:37:25，原进程第 8 步想找两地的地质构造资料。连接失败，没有拿到结果。
- 01:06:15，分身第 14 步只搜到一个条目。列表和第 8、9、10、11 步一模一样，连摘要都没变。

把分身前 14 步复制出来，用测试接口查看下一轮输入。0.6.2 只比较相邻两次结果，漏掉了这一次。新程序从最近 16 步里认出了第 11 步，还带回了第 2 步读过的导言。导言有原来的版本号，不能当成新证据。开关联网各检查了一次。测试接口都只回答休息。

**看见重复之后呢？** 我们又用本机 Qwen3 4B 从这份历史跑了四组对照。每组的时刻、种子和当天的六条线索相同，轮换先运行的版本。八次都照搬了第 14 步的 96 个字符。0.6.2 两次上网，两次翻记录。新程序一次上网，三次翻记录。三次搜索都只拿到老结果，五次翻记录都没找到整句。没有一次拿到它想找的官方报告。[逐条结果和时间](overnight.json)在 `after_a_day` 里。

### 它会改变做法吗？

原进程连续两次没搜到，分身则反复搜到同一页。我们复制了两边当时的记录，分别停在第 6 步和第 10 步。模型眼前都有一条自己先前写下的做法。程序一直允许它保留、替换或撤销这条做法，但[旧版](https://github.com/Oklahomawhore/AgentYou/tree/49131773bf3d492032077ab883523e599283ef0a)的填写示例里少了这一项。新版只在有过往记录时把它列出来。

初试时，示例里填空值的一版有一次格式错误。改成文字占位后，六次都写了新句子，其中一次提出的搜索词超长。我们换了三个随机种子（484、591、694），两份记录各跑三组，保持组内时刻和种子相同。每次都走实际的本机 Qwen3 4B 和程序校验。搜索访问当时在线的英文维基百科，按词查找只查本机。

| 六次选择 | 没填做法 | 原话照抄 | 措辞有变 | 搜索有结果 | 搜索没结果 | 本机没找到 |
| --- | --- | --- | --- | --- | --- | --- |
| 旧版 | 6 | 0 | 0 | 2 | 2 | 2 |
| 新版 | 0 | 2 | 4 | 4 | 1 | 1 |

每次结束后再复制一份，关掉联网，用测试接口核对下一次收到的内容。十二次都带上了实际结果和当时有效的做法。有一次，新做法是从断层图转去查历史地震，搜索结果里却有《土耳其》。分身依然没拿到想找的官方报告。换了说法、搜到条目，哪一项都不能单独算作进步。

### 加上条目说明，它会换个题目吗？

[12 月 20 日的首页](https://en.wikipedia.org/api/rest_v1/feed/featured/2026/12/20)同时列出一次工厂爆炸和一次地震。我们让本机 Qwen3 4B 从空记录开始选题，只收集第一步的提议，没执行搜索。程序原先只保留了这两条新闻的链接标题。我们试着把首页已经提供的条目说明也留下。

- 第一批八组，旧输入八次都选了爆炸和地震。补上说明后，三次仍选这两件事，五次改为爆炸和一起银行劫案。
- 又换六个种子。旧输入六次都选爆炸和地震。补上说明后，四次选这两件事，两次选爆炸和劫案。再加一句“列在一起不能说明事件相关”，仍有五次选爆炸和地震，一次选爆炸和劫案。

共 34 次提议，都想搜索。把两件事放在一起研究，不等于证明两者有关。程序保留了条目说明，区分条目和历史事件。额外那句提醒没有保留。以上对照只测了同一天的输入，没测最后的措辞。每组时间与种子相同，分组后轮换顺序。种子依次为 142、247、339、455、552、623、731、867 和 967、1088、1129、1275、1335、1453。

### 它写了两段，接下来六次都在翻旧稿

12 月 20 日，我们关掉联网选项，从空记录开始。没有给题目。用的是本机 Qwen3 4B，时钟加速。它先写了一个世界第一次呼吸的故事，第二段里出现了嗡鸣和一个光点。

第 3 步，它查 `a single point of light emerged`，找回了第 2 步的原文。第 4 步，它查 `the hum in the silence`。原文里有嗡鸣，却没有这几个词连在一起。第 5 步，它翻出第 3 步的查找记录。后来它又查了光点，翻出第 5 步，到第 8 步又查了一遍那句没找到的话。

我们只取前七步，每次复制给一个新进程。旧版的近期摘要能看到它查到了没有，目标里也提过嗡鸣。新版还把每次查的原话和找到的编号放在一起。两版的其余输入相同。我们给每组配了同一个随机种子，交替运行两个版本，没让它续写。

- [旧版](https://github.com/Oklahomawhore/AgentYou/tree/c124da0ae47061978ef04d1b5075c0b0ecfd282a)六次都查了旧稿，都没找到。五次查的还是那句嗡鸣。
- 新版三次也没找到那句嗡鸣。另外三次各自写了一篇新稿，标题都叫《从呼吸到光》。三篇文字不同，谁也没改动原稿。

[读两段原文、三篇新稿和全部查找结果](lookup-history.json)。六组对照共用同一段过去，无法估算其他情形下的成功率。

### 换回同一只钟，它还会写吗？

我们保留了前七步、模型和六个随机种子，给每次判断看同一个时刻。用[当时的程序](https://github.com/Oklahomawhore/AgentYou/tree/6a52e9a6ed87105a18d9cb5f38ad007c5c386883)重跑时，发给模型的六份请求逐份核对过，校验值都和第一次相同。结果却变了。种子 648 第一次写了一篇，重跑时又去查“寂静中的嗡鸣”。另两篇重写的正文也变了。

| 六次独立选择 | 写新稿 | 找回原稿 | 没找到整句 |
| --- | ---: | ---: | ---: |
| 首次保留查找原话的版本 | 3 | 0 | 3 |
| 同一版本重跑 | 2 | 0 | 4 |
| 0.6.2 | 1 | 1 | 4 |

这次重跑时每组轮换先运行的版本。0.6.2 的输入示例里多了可选的做法。它一次用标题找回了第 2 篇，另一次又用了同一个标题写新稿，没标注为修订。样本小，同一版本的结果也有变化，不能据此给版本排名。两次重跑的逐条结果在 [`recheck`](lookup-history.json)。

另两个分身使用真实时钟，没有固定随机种子。第八步它们都没查到整句。我们在原目录用 0.6.2 的 Mac 发布包继续。半小时后它们如期醒来，一个加长了查找词，一个原样再查。两次都没找到。[两次第九步](lookup-history.json)在 `sample_check.next_wakes` 中，顺序与第八步相同。原来那七条记录没有变化。

### 六个分身的第八到第十步

**原稿里有嗡鸣，为什么找不到？** 第二篇里有一句 “A hum, faint and unformed, vibrated in the marrow.” 它查的是 `the hum in the silence`。这几个词确实出现在第 3 步，当时它写下“下次想弄清寂静里的嗡鸣从哪来”。按原文查找只搜稿件和读过的导言，查不到这句打算。

我们从同样的七步记录分出六份。0.6.2 的 Mac 程序接本机模型，关闭联网，不设随机种子。人负责复制、启动、在每一步结束后保存记录。下一步做什么、等多久，由各自的模型决定。等待时程序曾停过，我们用完整副本继续。12 次后续唤醒里有 11 次准时。我们漏了 SmolLM3 ① 的最后一次启动，隔天才恢复，晚了 13 小时 22 分 18 秒。它也看到了这段延误。三次醒来的时间和原话都在[逐条记录](two-models.json)里。

| 分身 | 第 8 步 | 第 9 步 | 第 10 步 |
| --- | --- | --- | --- |
| Qwen3 ① | 查“寂静里的嗡鸣”，没找到 | 翻第 2 篇 | 看过正文，仍用第 8 步的原话查，没找到 |
| Qwen3 ② | 同上 | 查“第一次呼吸后的间隔”，没找到 | 原样再查，没找到 |
| Qwen3 ③ | 同上 | 查从呼吸到光点的过渡，没找到 | 改查呼吸之后的嗡鸣，没找到 |
| SmolLM3 ① | 翻第 3 步，看到一条查找记录 | 又翻第 3 步 | 隔天恢复，第三次翻第 3 步 |
| SmolLM3 ② | 翻第 7 步，看到一条查找记录 | 又翻第 7 步 | 第三次翻第 7 步 |
| SmolLM3 ③ | 翻第 1 篇 | 看过正文又想翻同一篇，多填了一个字段，程序拒绝 | 重新请求第 1 篇，成功 |

最后一个分身自己选了等两分钟。第 9 步出错，程序让它等一小时才再试。第 10 步用的仍是 0.6.2，当时只有笼统的格式错误提示。我们看过前四个分身的第 9 步，才决定再跟一步。六份经历有同一个开头，不能用来给模型排名。

**它在故事里找自己的目标。** [另一份分身](https://github.com/Oklahomawhore/AgentYou/issues/32)用 0.6.8 下载包和本机 Qwen2.5 0.5B，关掉联网，打开 `--schema`。第八步，它在两篇短文里找 `trace the first breath of a world`（追寻一个世界的第一次呼吸）。两篇都没有。第 1、2、3、5、7 步，它都把这句话写在了目标栏。

我们让[主分支的程序](REACTIVE.md#what-a-lookup-leaves-behind)在副本上再查一次。依然没找到正文，这次还给出了步号 7。让它翻第 7 步，才看见那一步实际做的事是翻第 5 步。这两次操作是我们安排的。真实那次，模型只做了第一次查找。

### 还记得几个字，能找回原文吗？

我们在一份**人为编写的测试记录**里放了这样一句话。

> 白瓷碗倒扣在井沿上，碗底压着半张火车票。

这句话在第 3 步。到第 25 步，记录里只说想续写那篇提到“白瓷碗”的短文，忘了标题和编号。模型眼前只有最近 16 步和 6 个作品标题，里面没有那篇短文。

- 我们用 [Qwen2.5 1.5B](https://huggingface.co/mlx-community/Qwen2.5-1.5B-Instruct-4bit/tree/8b403126fc14f14cfc99bb4cfa72ecbc129ea677) 做了六组对照。每组把同一份记录分给两个程序，用同一个随机种子。[0.6.0](https://github.com/Oklahomawhore/AgentYou/tree/v0.6.0) 需要知道编号。它的六次回答都没通过格式校验。
- [改过的程序](https://github.com/Oklahomawhore/AgentYou/commit/52794b12455d3d947ba44878de17579433da0255)允许按词查找，把重复的目标只列一次，并补充了输出格式。三次返回了 `{"kind":"find","text":"白瓷碗"}`，都找到了第 3 步。另外三次格式错误。
- 我们从第一次命中的记录再分出一份。下一次模型确实收到了带有“半张火车票”的原文。它的回答没通过校验，没有续写。

这只能说明程序能找回旧稿。测试用的愿望是我们写的。我们先在相同场景下试过不同提示，再换六个种子对照。样本很小，几项改动也同时发生，无法据此推断通常的成功率。

**没有题目的对照。** 同一个小模型在新版程序里从空白开始六次，四次存下了 36 到 69 个字符的文字，其中有些只像题目。两次想找自己的出生记录，什么也没找到。另一次打开网络，使用加速时钟。八步里，它六次提交相同的搜索词，找回一次旧搜索，还有一次格式错误。程序两次指出刚拿到的结果完全重复。模型仍然继续搜。

[逐次记录](recall-check.json) · [无需模型即可验证的测试](../crates/yourself-server/src/tests.rs)

## 没有人给它题目，它做了什么？

我们选了本机模型、起始时间和可用动作。没有给它人物设定、研究目标、对话或待办。程序允许写作、回忆和休息。开启联网后，还能搜索和阅读英文维基百科。模型可以改变主意。每次醒来之前都会关闭再打开同一份数据库。

**第三次联网实验。** 当天的三条线索是一次飓风、一次卫星发射和一条与美国最高法院有关的历史事件。模型选了第三条。以下是加速时钟里的 UTC 时间。实际运行用时 119 秒。

| 时间 | 程序实际做了什么 |
| --- | --- |
| 12 月 12 日 23:55 | 搜索 2000 年佛州重新计票，取回四个结果。模型想一小时后再来。 |
| 12 月 13 日 00:00 | 日期先变了。当天首页已有别的题目，它从前一晚的结果中选了[佛州重新计票](https://en.wikipedia.org/w/index.php?oldid=1391158878)，读到 593 个字符。 |
| 02:00 和 03:00 | 先搜索，后打开[布什诉戈尔案](https://en.wikipedia.org/w/index.php?oldid=1391229882)，读到 960 个字符。两次阅读都选择了关注修订。 |
| 04:00、05:00 和 07:00 | 换了三组搜索词，都在追问 `determinative`。这个词最早出现在模型第三步的搜索词里，所有返回的标题、摘要和导言中都没有它。 |
| 07:30 | 模型要求打开 `Bush v. Gore Majority Opinion`。当时的列表里没有这个标题。没有发起阅读请求，记录中留下了一次失败。 |

它在换日后追着同一个问题走，也把自己的猜想当成了一条值得反复查的线索。它没有拿到判决书，没有得出可验证的结论。文中的案件名称只用来核对它看到了什么。

### 前两次发生了什么

每次都用空目录重新开始。我们在两次实验之间改过程序。每次运行中途都没有人替它挑选下一步。

| 记录 | 当时的程序 | 结果 |
| --- | --- | --- |
| [第一次，122 秒](first-eight.json) | [只给条目名和年份](https://github.com/Oklahomawhore/AgentYou/commit/3c6dd3478398aa06ee1c6cec01255052e8502423)，模型选编号 | 它把历史事件理解成了法院成立纪念日。第六步多填了一个时间字段，第七步的做法说明超长。第八步还想查法院，实际打开了[乔·斯温森的条目](https://en.wikipedia.org/w/index.php?oldid=1391248866)。 |
| [第二次，118 秒](paired-read.json) | [补充事件说明，核对标题和编号](https://github.com/Oklahomawhore/AgentYou/commit/ac1371bc80eaf4e4a8ce0a18cf1d69c376e4b910) | 它搜到了相关条目。四次想打开文章，四次都改写了标题或配错了编号，程序全部拒绝。 |
| [第三次，119 秒](field-test.json) | [模型选标题，程序查编号](https://github.com/Oklahomawhore/AgentYou/commit/db6809be999275989a97d82959b80a120def366c) | 五次搜索，两次读到导言，一次标题不匹配。记录保留了每次选择和结果。 |

### 关掉网络之后

[同一模型的另八次决定和六篇英文原稿](no-web.json)来自第四次实验。我们去掉了 `--web`，没有指定写作任务。第三次醒来，它调回了第一篇《The First Whisper》。下一篇开始写触觉。第七步的标题用了“修订版”，但 `revises` 为空，程序按独立作品保存。这些文字来自模型生成。

第五步有一篇 715 个字符的稿子没保存，原因是计划里写给下一轮的说明有 303 个字符，超了三个。我们[把存储和阅读长度分开](https://github.com/Oklahomawhore/AgentYou/commit/19a4796e47f8af0221825b7ac807007d38bc36ec)，用原来前五次模型返回的内容做了固定重放。第五步的稿子得以完整保存，说明保留了 303 个字符，下一轮只收到前 300 个。这个重放结果单列在 `replay`，原始第五步仍然是失败。

### 读完导言以后

**谁让它去查溺水？** 我们给一份空记录接上本机 Qwen3 4B 和英文维基百科。它在三条线索里选了飓风 Frances。午夜一过，首页换了。它打开自己刚搜到的[那篇文章](https://en.wikipedia.org/w/index.php?oldid=1392545612)，又从目录里挑了 `Florida`。

前三次送给模型的内容都没有 `drowning` 和 `carbon monoxide poisoning`。第四次，它看到了佛州这一节，也第一次看见这两处文字。它随即去翻自己的记录，把两个词连在一起查。第七步又查了一次。两次都没找到，因为原文中这两处隔了一百多个字符。程序没法证明它理解了这段话。

这一次用加速时钟跑了 74 秒，八步里搜了四次，读了一次导言和一节正文，在本地查了两次。没有人输入题目或指定章节。此前我们用同一天的首页改过阅读功能，下面是改动过程。

| 试验 | 沿用先前的模型回答 | 随后发生了什么 |
| --- | --- | --- |
| [原先的程序](https://github.com/Oklahomawhore/AgentYou/commit/317747fe4f8f1eb4ee1680b3e262538128b74547) | 无 | 想查佛州的风暴潮。导言的 960 个字符里没有这几个字。随后三次上网搜到同一组条目，三次在本地没找到整句。 |
| 给它看小标题 | 前两步 | 它打开了 `Florida`。这一节的前 4,000 个字符里有 `storm surge`。接下来五步都要读不存在的小节。 |
| 选错时保留旧文和目录 | 前四步，含一次失败 | 后四步还是反复选了不存在的 `Storm surge`。 |
| 把能读的小节逐条列成选项 | 前两步 | 它读了两次 `Florida`，又去查海岸侵蚀。没有请求被拒绝。两次本地查找都没命中。 |

[五次试跑及两组离线对照](read-sections.json)都用了同一个起点。沿用回答时重新请求网页，结果顺序可能改变。每轮实际运行时间、沿用了哪几步、网上读到哪一版和失败原因都保留了。加速时钟跳过两次醒来之间的改版检查。0.6.2 的可执行文件只读导言。

**又读了一遍，读到下一句了吗？** 上表最后一组试跑里，两次都停在 `dwel`。一个英文单词还没读完，程序就把这一节截在第 4,000 个字符了。

我们试过给它一个接着读的动作。把飓风的三段经历和[铁路的那次阅读](DAY.md#第二天它第一次打开了文章)各复制十份，让本机 Qwen3 4B 自己决定。40 次里它一次也没选接着读。这个动作没合入。

现在它照常选 `Florida`，程序能把这一节的 5,388 个字符都给它。我们指定查找 `dwellings`，在新版的副本里找到了。**它自己当时想找的两整句话，仍旧都不在原文里。**

[六篇文章里能打开的 68 处内容](passage-lengths.csv)，用同一批网页响应重放，能一次读完的从 51 处增到 67 处。剩下一处取到 7,998 个字符，全文有 8,366 个。这只说明程序交给模型的文字多了。表中每篇的 0 是导言，其余按可选小节排序。字符数按 Unicode 码点统计，token 数只算摘录，使用这次试验的 Qwen3 分词器。样本来自以前的阅读和一次指定的修订测试。

多给一些文字，它会怎么选？在七个起点各选两个随机种子，同一个种子两版各跑一次。本机 Qwen2.5 1.5B 的动作两版各有 10/14 次通过校验。旧版和新版分别有 2 次和 4 次重读原段，4 次和 3 次查日记落空，4 次和 3 次尝试搜索。测试全程断网，网页来自本机保存的响应，搜索没有访问维基百科。剩下的各四次里，旧版有一次、新版有两次超过 220 秒，其余回答不完整或格式不合。另做四次原样复测，铁路两次回答相同，佛州两次原先都超时，复测一次超时、一次格式不合。

**搜完另一遍，还能读上一遍看见的文章吗？** 换成 12 月 10 日的首页后，本机 Qwen3 从空白开始搜了四次。它想读的条目在第二、三次都出现过，第四次消失了。接下来四次它都想打开这篇文章。[当时的程序](https://github.com/Oklahomawhore/AgentYou/commit/d1d6884edcb91756bb31f817d14672354277bf91)四次都在发出请求前拒绝了它。

[那次修改](https://github.com/Oklahomawhore/AgentYou/pull/41)保留了最近 16 步内最后两次搜到的条目。我们分别恢复到四次失败前，逐次重放当时的选择。四次都向本机模拟网页请求了正确的条目编号。另换 12 月 8 日的首页，用真网络从头跑了八步。它搜了六次，读了一篇，在本地查了一次，没有主动重开旧结果。两次从头跑都用加速时钟。

**如果最近两次搜到的文章完全相同呢？** 铁路那次，第 30 步和第 28 步的四条结果一模一样。按两次算，第 25 步的四篇就全挤掉了，包括它后来真的打开过的[《欧洲高速铁路》](DAY.md#第二天它第一次打开了文章)。改完后，拿同一份日记往前走一步，能选的条目从 10 篇变成 14 篇。

我们用两份真实时钟和五份加速时钟的日记比了 73 个时点。9 个时点多了 22 次打开旧文章的机会，含重复标题。其余 64 次发给模型的内容完全相同。**这 22 次是我们指定读什么**，程序都向本机模拟接口请求了正确的页面编号。

### 如何复核

[本机模型与启动说明](TRY.md) · [实验程序](../crates/yourself-server/examples/wakes.rs) · [运行时的判断规则](REACTIVE.md)

```sh
cargo run --locked --example wakes -- default_model 58736 1797119700 --web
```

运行于 2026 年 12 月 19 日 UTC。使用 [Qwen3 4B Instruct 2507 的 4 位版本](https://huggingface.co/mlx-community/Qwen3-4B-Instruct-2507-4bit/tree/50d427756c6b1b2fe0c0a10f67fbda1fc8e82c1b)和 [MLX LM 0.32.2](https://github.com/ml-explore/mlx-lm/blob/v0.32.2/mlx_lm/server.py)，温度 0.5，最多输出 1,600 个 token。推理在本机完成，没有调用 Jev。程序给出了动作格式和约束，具体指令随代码版本可查。没有指定随机种子。

起点刻意放在午夜前五分钟。程序直接跳到下一次预定唤醒，跳过两次之间的修订检查。首页按模拟日期取，搜索和导言用请求时的在线结果。普通可执行程序使用真实时间。四条轨迹是样本，不能据此估算成功率或得出关于意识的结论。

公开记录保留了模型的计划和结果，模型写的事实性说法未经核实。文章只保留来源、版本、部分长度和校验值。整份本机日志及模型请求不公开。原始日志的 SHA-256 供持有原件时比对，单凭它无法重建日志。

## 外界真的叫醒过它吗？

我们用同一个目录和两次 `--once` 启动做了对照。时钟和网页都是真的，测试程序固定选择当天的特色条目并关注修订。下面是 2026 年 12 月 19 日的 UTC 时间。

| 时间 | 发生的事 |
| --- | --- |
| 15:39:36 | 第一次启动。程序读到 [Martinique macaw 第 1392387518 版](https://en.wikipedia.org/w/index.php?oldid=1392387518)，原定次日零点再醒来。 |
| 15:55:00 | 维基百科发布[新版](https://en.wikipedia.org/w/index.php?oldid=1392396044)。这是来源给出的时间。 |
| 16:10:13 | 第二次启动检查到新版本，记录 `cause = revision`，比原定时间早了 7 小时 49 分 47 秒。 |

两次取到的前 960 个字符完全相同。程序能确认有过修订，单凭这两份摘录无法知道改了哪里。我们因此加了 `excerpt_changed`，向两个模型明确说明它们能看到的文字是否变化。这一字段在上述实测后加入。

[两次检查的时间、版本和摘录校验值](revision-check.json) · [维基百科版本对比](https://en.wikipedia.org/w/index.php?diff=1392396044&oldid=1392387518)

## 怎么区分程序行为和模型选择

这些测试把关键条件固定下来。它们只说明程序在这些条件下会怎么做。

**时钟和记忆。** [测试程序](../scripts/test_clock.py)每次返回同一个动作，休息 61 分钟，并留下下一轮应当能看到的编号。把起点设在 2026 年 12 月 12 日 23:55 UTC。五分钟后新的一天开始，程序醒了一次。再往后，六次间隔都是 61 分钟。每轮都重新打开数据库，后一轮都能看到前一轮留下的编号。这里加速了时间，没用真实模型。

**联网。** 2026 年 12 月 19 日 14:44 UTC，程序从[当天的维基百科](https://en.wikipedia.org/api/rest_v1/feed/featured/2026/12/19)取到六个标题。测试程序指定读第一篇。服务返回了 [Martinique macaw 的对应版本](https://en.wikipedia.org/w/index.php?oldid=1392387518)。这能证明程序确实取到了文章导言。选择第一篇的规则由测试给出。另一次用固定搜索词 `light sculpture` 得到四个结果。程序读取了 [Akari 灯具](https://en.wikipedia.org/w/index.php?oldid=1385873290)的导言，之后通过回忆第 2 步取回了同一版本。

**外界变化。** [单元测试](../crates/yourself-server/src/tests.rs)使用本机模拟网页和模型。先读第 9 版，原定四小时后再看。依次返回原版、旧缓存、另一篇文章和本篇第 11 版。只有最后一次提前唤醒模型。此时模型能同时看到两份导言。真实网页的版本变化也可能发生在导言之外。

**Jev。** 这次用本机模拟接口检查了继续、转向、休息和失败四条路径。没有用真实密钥，也没有测试托管服务的判断质量。

## English

### Who picked the subject?

We started Qwen2.5 1.5B on Linux with no web access and an empty journal. It wrote a plan to study birth customs. We supplied no topic. The program had supplied `"cause":"birth"` as the reason for its first wake.

For each seed we sent the same first observation three ways. We held the clock fixed and used each of the six possible orders twice. Our first measure counted replies containing the letters `birth`, ignoring case. Each cell covers 12 replies, including incomplete ones.

| Local model | birth | start | Field omitted |
| --- | ---: | ---: | ---: |
| Qwen2.5 1.5B | 11 | 0 | 0 |
| Qwen3 4B | 0 | 0 | 0 |
| SmolLM3 3B | 11 | 0 | 0 |

Five SmolLM3 replies and one Qwen2.5 reply failed validation. SmolLM3 reached the token limit on calls 34 and 35. The test stopped on its time limit. Only call 36 ran with a freshly loaded model. We kept all earlier replies.

All 11 matches for Qwen2.5 occurred in the chosen aim. With seed 6104, the model aimed to “Explore the impact of my birth on my life and the world around me.” Without the field, it chose to “Explore new ideas and sources for inspiration.”

**What about the story called “first breath”?** Qwen3 never repeated `birth`. After reading the replies, we noticed `first breath` in all 12 aims with that label and none of the other 24. We then specified the phrase in advance and tested 12 new seeds at four other times. We counted matches only in accepted aims and kept rejected plans in the denominator. The follow-up counts in the same column order were 10, 0 and 0. Of those ten, six chose to rest and four wrote something. The original story alone cannot tell us where its subject came from.

[Inspect the messages and outcomes](first-wake.json). The four one-step Linux observations are separate from the 144 fixed-input comparisons. A stored text can be a plan or an invention. One mentioned case studies and expert opinions that the process had never obtained.

[0.6.2](https://github.com/Oklahomawhore/AgentYou/tree/v0.6.2) sent the label to the models. The current source keeps the journal entry and omits the field from both initial requests. We tested Jev requests with a local fixture. The comparisons used only the local language models.

### Does the order of the stories matter?

Take the same three items from 12 December. Start Qwen3 with an empty journal, no assignment, a clock set to 23:55 UTC and seed 3701. Here are four of its choices.

| Items in the order shown | What the model chose |
| --- | --- |
| Hurricane, satellite, court | Read Hurricane Frances and watch for edits |
| Court, hurricane, satellite | Search for `2000 Florida recount Supreme Court decision` |
| Satellite, hurricane, court | Search for `Hurricane Frances 2004 aftermath Gulf Coast` |
| Just the satellite and the court | Search for `Kwangmyŏngsŏng-3 Unit 2 technical specifications` |

**We changed the order on copies. The model chose the action.** We checked every reply against the release code with a local stand-in for Wikipedia. No proposed request left the machine. The watch never started.

For each of three dates and four seeds we tried all six orders, leaving the sorted menu of readable titles alone. We counted the position of the one item named by the requested title or search terms. The last column includes requests that mentioned several topics or none, other actions and invalid replies.

| 72 first decisions | First | Second | Third | Unassigned |
| --- | ---: | ---: | ---: | ---: |
| Qwen3 4B | 37 | 10 | 9 | 16 |
| SmolLM3 3B | 1 | 1 | 1 | 69 |

Qwen3 chose at least two identifiable subjects across permutations in 10 of 12 groups. Repeating the original order gave the same topic in 10 pairs. Two pairs mentioned several topics. Removing the selected item changed all 10 identifiable choices to another visible subject. Removing a different item left the choice intact 14 times, changed it four times and produced two searches with several matches.

SmolLM3 gave too few usable choices to infer a preference. Across all 120 decisions, including repeats and omissions, 97 were rejected. The host accepted 18 searches, three rests and two pieces of writing. We could parse 81 proposed reads, 68 of which supplied their own article text. None became a request. We kept every trial, pausing after 91 to free the GPU for a live turn and reloading for the last 29.

#### How we counted

[All 240 trials](first-choices.csv) include the original order `ABC`, its repeat `ABC*`, the other five permutations and three omissions. An omitted item also lost its read action. Each row is an independent first decision. Only the model's proposed action counts. Its explanation and its plans for later play no part.

We fixed the matching rules before running either model. For a read we matched the exact title. For searches we looked for whole words and phrases after case folding, removing accents and turning punctuation into spaces. We tested all three sets even when an item was missing. An empty `matches` cell or several letters count as unassigned. “Evolution of first-person shooter games” might refer to Doom, for example, but it never says Doom.

| Saved English Wikipedia feed | A | B | C |
| --- | --- | --- | --- |
| [8 Dec](https://en.wikipedia.org/api/rest_v1/feed/featured/2026/12/08) | Hilda Dajč · hilda, dajc | Syrian civil war · syria, syrian, assad, baath, ba ath | Little India, Singapore · little india, singapore |
| [10 Dec](https://en.wikipedia.org/api/rest_v1/feed/featured/2026/12/10) | Louis Slotin · louis slotin, slotin | Edwardsville Amazon warehouse collapse · edwardsville, amazon, warehouse, tornado | Doom (1993 video game) · doom |
| [12 Dec](https://en.wikipedia.org/api/rest_v1/feed/featured/2026/12/12) | Hurricane Frances · frances, hurricane | Kwangmyŏngsŏng-3 Unit 2 · kwangmyongsong, kwangmyong, north korea, north korean, satellite | Supreme Court of the United States · supreme court, recount, florida, al gore, bush, scotus |

We used the [0.6.3 first turn](https://github.com/Oklahomawhore/AgentYou/tree/v0.6.3/crates/yourself-server/src), MLX LM 0.32.2, [Qwen3](https://huggingface.co/mlx-community/Qwen3-4B-Instruct-2507-4bit/tree/50d427756c6b1b2fe0c0a10f67fbda1fc8e82c1b) and [SmolLM3](https://huggingface.co/mlx-community/SmolLM3-3B-4bit/tree/d3a7e0594d6642dbcfb7d149bed8b0bdf49f95ce) with thinking disabled for SmolLM3. Temperature was 0.5, the output cap 1,600 tokens. We shuffled the trials and kept the same run order for both models. The feeds are snapshots. The live URLs can change. Three dates tell us little about other settings.

### Four characters over

On 20 December, a live run of 0.6.2 tried to search for transport links between Serbia and Northern Ireland. Its query had 106 characters. The limit was 100. All it got back was a generic failure. An hour later, it dropped two commas. Neither query reached Wikipedia.

We replayed the sixth reply on copies with the current code. Only the feedback changed for step seven. One copy saw the length and the limit. In 11 of 12 pairs Qwen3 proposed a valid search both ways. At seed 90631 the generic message led to 101 characters. The specific message led to `Serbia to Northern Ireland transport links 2004–2026` (52). We tested acceptance on loopback. One history tells us little about other searches.

### One shared memory, seven hours apart

At 16:36:54 UTC on 19 December we started local Qwen3 with a blank journal and access to English Wikipedia. It made one search and chose to return in an hour. Four minutes and 22 seconds later we copied that single completed step with `--fork-from`. We gave neither process a task.

| UTC | Original | Fork |
| --- | --- | --- |
| 16:41 to 17:41 | Searched again at its alarm. Four results. | Immediately read [an introduction about an earthquake](https://en.wikipedia.org/w/index.php?oldid=1392378256) and searched an hour later. |
| 18:36 to 18:41 | Recalled its search from step 1. | Recalled its read from step 2. |
| 19:41 to 22:36 | Tried two queries. Both returned empty lists. | Made four searches. The second timed out. An hour later it got two results. |
| 00:00 on 20 December | Tried a third query and got another empty list. | Repeated its last query. It got the same single result, including the snippet. |

We used the system clock. The original made six decisions. The fork inherited the first and made eight more, for 14 distinct decisions in all. We ran the fork’s first decision with `--once` and resumed it from the same directory. We stopped both after midnight. No article edit triggered a wake.

[Times, actions and results](overnight.json) retain the original `found` label even for an empty list. Today an empty search produces `no_matches`. A timeout produces `failed`. Identical consecutive nonempty lists point back to the previous step.

### Two lookups, two misses

We resumed copies of both journals with [the previous build](https://github.com/Oklahomawhore/AgentYou/commit/8514e829b6f73e2ac4556d6c1e308382eaa41f2c). At 01:00 UTC on 20 December the fork found the same page again. A long interruption followed. Each process took one step on resuming, leaving the gap in its history.

- At 14:37 the original used its exact web query from step 4 to look for a phrase in past writing and article introductions. It had never written a piece or read an introduction.
- At 14:36 the fork got the same page once more. At 15:06 it used that entire query as a phrase to look up locally. The title of the article it had read at step 2 appeared in the query. The full phrase did not appear in the article.

Both lookups missed. Compare the phrase and query hashes in [the resumed records](overnight.json).

**What reached the model?** An offline test endpoint captured the next request on separate forks, then supplied a fixed rest. Version 0.6.1 omitted phrase lookup from the original’s options. For the fork it included the introduction and revision from step 2. The miss at step 12 remained a miss.

**Did the model change course?** We used the first six steps of the original and the first ten of the fork. Each history got three pairs of one-turn trials. A local proxy gave both builds the same recorded UTC and sampling seed per pair. Qwen3 4B chose the actions. Searches used live Wikipedia. The trials stayed out of the two journals.

- The previous build tried to search the original’s empty archive three times. The candidate searched Wikipedia three times. Two searches returned nothing. The third returned only the article “Turkey”.
- On the fork, the previous build got the same page three times. With the old introduction in view, the candidate got that page twice and tried a phrase that missed once.

We tried several prompts on these two histories before choosing three fresh seeds. These small trials demonstrate what information was available. They do not establish that the model reliably changes course.

The JSON also includes a separate, earlier build that failed at its first step and ran eight more. The first entry hash excludes the newline. Full journal hashes include a newline per entry. Query hashes use UTF-8. Result hashes use the ordered list of visible results as compact UTF-8 JSON with sorted object keys. The shorter Qwen3 experiments below used an accelerated clock.

### Would it recognize a result after two intervening turns?

We resumed the two journals with the [0.6.1 Mac release](https://github.com/Oklahomawhore/AgentYou/releases/tag/v0.6.1). Both now span more than 24 hours, including the interruption above.

- At 16:06:15 UTC on 20 December, the fork found two pages at step 13. One came up at step 11. It had read the other introduction at step 2.
- At 16:37:25 the original tried to search for geological maps. The connection failed.
- At 17:06:15 the fork got one page at step 14. The result list, down to the snippet, matched steps 8–11.

We copied the fork’s first 14 entries and captured the next input using a test endpoint. Version 0.6.2 only compared adjacent results. The new build identified step 11 in the recent window. It also surfaced the introduction from step 2 with its original revision. It supplied no independent confirmation. We checked with web access on and off. The endpoint returned a fixed rest.

**Did it change course?** In four pairs with local Qwen3 4B, we matched the time shown to the model, the seed and all six daily links. The builds alternated going first. All eight decisions reused the same 96 characters from step 14. Version 0.6.2 made two web searches and two local lookups. The new build made one web search and three local lookups. All three searches got the old result and all five lookups missed. None reached the official report it wanted. See [`after_a_day`](overnight.json) for the observations and outcomes.

### Can it change its approach?

We copied the original after step 6, following two empty searches, and the fork after step 10, following repeated results. Both had previously recorded an approach. The [old guide](https://github.com/Oklahomawhore/AgentYou/tree/49131773bf3d492032077ab883523e599283ef0a) allowed the model to keep, replace or retire it, but the output example omitted the optional field. The new example includes it after the first recorded turn.

In preliminary trials a null example led to one malformed response. A text placeholder led to six new sentences and one overlong proposed query. We then used three fresh seeds (484, 591, 694) per history. Time and seed matched within each pair. Local Qwen3 4B made the choices. The executable validated them and ran searches against live English Wikipedia. Phrase lookups stayed local.

| Six choices | Field omitted | Exact repeat | Wording changed | Search with hits | Empty search | Local miss |
| --- | --- | --- | --- | --- | --- | --- |
| Earlier | 6 | 0 | 0 | 2 | 2 | 2 |
| Revised | 0 | 2 | 4 | 4 | 1 | 1 |

We forked each result with web access off and captured the next request with a local fixture. All twelve carried the actual outcome and the current approach. One change shifted from maps to past seismic events and returned a page on Turkey. The fork still never obtained the official report it was looking for. A new sentence or a search hit alone tells us little about progress.

### Do page descriptions change its choice?

[The 20 December feed](https://en.wikipedia.org/api/rest_v1/feed/featured/2026/12/20) linked both a factory explosion and an earthquake. We collected proposed first steps from local Qwen3 4B with an empty journal. No proposed search ran. We compared the old input, which kept only the news link titles, with one that also carried the short page descriptions already in the feed.

- In eight pairs the old input led to eight aims naming the explosion and the earthquake. With descriptions, three named both and five paired the explosion with a bank robbery.
- With six new seeds, the old input led to six such pairings with the earthquake. With descriptions there were four with the earthquake and two with the robbery. A third variant warned that appearing together supplies no evidence of a connection. It still produced five pairings with the earthquake and one with the robbery.

All 34 proposals were searches. A proposed comparison establishes no link between events. The code keeps the page descriptions, clarifies how they differ from a dated event and drops the extra warning. The trials cover one feed and precede that final wording. We matched time and seed within each group and varied the order. Seeds were 142, 247, 339, 455, 552, 623, 731, 867 and then 967, 1088, 1129, 1275, 1335, 1453.

### Two pieces, then six trips through the journal

On 20 December we started [the previous build](https://github.com/Oklahomawhore/AgentYou/tree/c124da0ae47061978ef04d1b5075c0b0ecfd282a) with an empty journal, a local Qwen3 4B model, an accelerated clock and web access off. We supplied no topic. It wrote about a world taking its first breath. The second piece mentioned a hum and a point of light.

At step 3 it found `a single point of light emerged` in step 2. At step 4 it looked for `the hum in the silence`. The words never occurred together. At step 5 it opened the lookup at step 3. It looked up the light again, opened step 5 and tried the missing phrase again on its eighth wake.

We copied the first seven steps to fresh forks. The old summaries showed hits and misses, and an aim mentioned the hum. The new summaries also tied each exact phrase to its outcome and any step it retrieved. We held the rest of the input fixed, matched random seeds within each pair and alternated which build ran first. Nobody asked the model to keep writing.

- The previous build tried six lookups and missed all six. Five repeated the same phrase about the hum.
- The new build repeated that miss three times. The other three forks each wrote a new piece named *the transition from breath to light*. The texts differ. All three preserved the originals.

[Read the two pieces, the three new ones and every lookup.](lookup-history.json) All six pairs share one past. This gives no general success rate.

### Same clock, same seeds. Would it write again?

We kept the seven entries, the model, all six seeds and the time shown to the model. On a repeat with [the earlier build](https://github.com/Oklahomawhore/AgentYou/tree/6a52e9a6ed87105a18d9cb5f38ad007c5c386883), the digests of the six model requests matched the first run. The outputs varied. Seed 648 produced a piece the first time and another missed lookup on the repeat. Two other forks wrote again but the texts changed.

| Six decisions | Wrote | Retrieved a piece | Missed a phrase |
| --- | ---: | ---: | ---: |
| First run with exact phrases in the summaries | 3 | 0 | 3 |
| Repeat with the same build | 2 | 0 | 4 |
| Version 0.6.2 | 1 | 1 | 4 |

We alternated the two builds within the new pairs. The output example in 0.6.2 includes an optional method. One fork retrieved the second piece by title. Another wrote a new piece under that title without marking it as a revision. With a single shared past and variation within a build, these counts cannot rank the builds. See [`recheck`](lookup-history.json) for each decision.

Two separate forks using the system clock and no fixed seed missed on step eight. We resumed both directories with the 0.6.2 Mac release. Half an hour later each woke on time. One extended its phrase. The other repeated its phrase. Both missed. [`sample_check.next_wakes`](lookup-history.json) lists step nine in the same order as step eight. The seven original entries stayed intact.

### Six forks through step ten

**Why did it miss a hum that was on the page?** The second piece says “A hum, faint and unformed, vibrated in the marrow.” The query was `the hum in the silence`. That exact phrase does appear in step 3, in a note about what to try next. A literal lookup searches the pieces and article introductions, leaving plans out.

We made six copies of the same seven entries and ran the 0.6.2 Mac archive with local models, web access off and no fixed seed. We copied and started the journals, saving each completed turn. The models chose the actions and delays. The clock was real. We paused each branch for part of the wait and resumed an intact copy. Eleven of twelve follow-up turns started on time. We missed the last start for SmolLM3 ① and resumed the next day, 13 hours, 22 minutes and 18 seconds late. The model saw the delay. [Inspect the times, plans and outcomes.](two-models.json)

| Fork | Step 8 | Step 9 | Step 10 |
| --- | --- | --- | --- |
| Qwen3 ① | Looked for the hum phrase and missed | Retrieved piece 2 | Saw the piece, tried the original phrase again and missed |
| Qwen3 ② | Same miss | Looked for “the interval after the first breath” and missed | Repeated that lookup and missed |
| Qwen3 ③ | Same miss | Looked for a transition from breath to light and missed | Looked for a hum after the first breath and missed |
| SmolLM3 ① | Retrieved step 3, a lookup | Retrieved step 3 again | Resumed the next day and retrieved step 3 a third time |
| SmolLM3 ② | Retrieved step 7, a lookup | Retrieved step 7 again | Retrieved step 7 a third time |
| SmolLM3 ③ | Retrieved piece 1 | Saw it, requested it again with an extra field and failed | Successfully requested piece 1 again |

The last fork chose a two-minute delay. Its failed request at step 9 triggered the program’s one-hour delay. The next attempt succeeded on 0.6.2 with only the generic format error. We decided to include a tenth turn after seeing four of the ninth turns. These branches share one past and cannot establish a model ranking.

**The phrase was in its goal.** In a [separate run](https://github.com/Oklahomawhore/AgentYou/issues/32) the 0.6.8 Mac download used Qwen2.5 0.5B with `--schema` and the web off. It looked for “trace the first breath of a world”. It had used those exact words as the aim at steps 1, 2, 3, 5 and 7. They appeared in neither story. [What a later build could tell it](REACTIVE.md#what-a-lookup-leaves-behind)

### Can it find a sentence without the step number?

In a **scripted history** we put a sentence about a white porcelain bowl at step 3. Half a train ticket was tucked under the bowl. At step 25 a note expressed a wish to continue the piece but remembered only “白瓷碗” (white porcelain bowl). The six visible work titles and sixteen recent summaries no longer included step 3.

- We forked that history for six paired trials with [Qwen2.5 1.5B](https://huggingface.co/mlx-community/Qwen2.5-1.5B-Instruct-4bit/tree/8b403126fc14f14cfc99bb4cfa72ecbc129ea677). A loopback proxy set the same sampling seed for both builds in each pair. All six [0.6.0](https://github.com/Oklahomawhore/AgentYou/tree/v0.6.0) replies failed format checks.
- [The next build](https://github.com/Oklahomawhore/AgentYou/commit/52794b12455d3d947ba44878de17579433da0255) added literal lookup, showed each repeated aim once and illustrated the required reply structure. The model chose `{"kind":"find","text":"白瓷碗"}` three times. Each retrieved step 3. The other three replies failed validation.
- We forked the first successful trial once more. The next request included the original sentence with the half ticket. That reply was invalid. No continuation was written.

We supplied the desire to revisit the piece. We explored prompt variants on this scenario before comparing the builds with six new seeds. Several things changed together. A small test like this cannot estimate a general success rate.

**Without a task.** In six blank starts the newer build stored four strings of 36 to 69 characters, some little more than titles. Twice the model looked for a record of its own birth and found nothing. In a separate accelerated web run it made the same search six times, recalled a search once and returned one invalid plan. Twice it received explicit feedback about identical consecutive results. It kept searching.

[Per-trial outcomes](recall-check.json) · [Deterministic tests](../crates/yourself-server/src/tests.rs)

### What happened without an assignment?

We chose the model, clock and available actions. There was no character brief, research question, conversation or task list. Writing, recall and rest were available. With web access the model could also search and read English Wikipedia. The program reopened SQLite before each decision.

**Third web run.** The initial leads were a hurricane, a satellite launch and a historical event involving the US Supreme Court. The model chose the third. The times below are simulated UTC. The run took 119 seconds of wall time.

| Time | Observed action |
| --- | --- |
| Dec 12, 23:55 | Searched for the 2000 Florida recount. Four results came back. The model asked to return in an hour. |
| Dec 13, 00:00 | Midnight came first. Despite the new daily links it picked [a result from the previous night](https://en.wikipedia.org/w/index.php?oldid=1391158878). It received 593 characters. |
| 02:00 and 03:00 | Searched again and opened [Bush v. Gore](https://en.wikipedia.org/w/index.php?oldid=1391229882). It received 960 characters. Both reads opted to watch for edits. |
| 04:00, 05:00 and 07:00 | Tried three searches involving `determinative`. The word first appeared in the model’s third step. It was absent from the returned titles, snippets and introductions throughout this run. |
| 07:30 | Requested `Bush v. Gore Majority Opinion`. That title was unavailable. The program recorded a failure without fetching a page. |

The question survived midnight. So did the model’s own unsupported premise. It never obtained the opinion or reached a verifiable conclusion.

### The two earlier runs

Each run began with a fresh journal. We changed the code between runs. Nobody supplied a mid-run decision.

| Record | Code under test | Observation |
| --- | --- | --- |
| [First, 122 seconds](first-eight.json) | [Title and year only](https://github.com/Oklahomawhore/AgentYou/commit/3c6dd3478398aa06ee1c6cec01255052e8502423). The model chose a page id. | It confused the event with an anniversary of the court’s founding. Steps 6 and 7 failed on an extra field and a long note. At step 8 it still meant to study the court but opened [Jo Swinson](https://en.wikipedia.org/w/index.php?oldid=1391248866). |
| [Second, 118 seconds](paired-read.json) | [Added the event description and checked title against id](https://github.com/Oklahomawhore/AgentYou/commit/ac1371bc80eaf4e4a8ce0a18cf1d69c376e4b910) | Four searches, four rejected reads. The model reworded titles or paired them with unrelated ids. |
| [Third, 119 seconds](field-test.json) | [The model chooses a visible title and the host resolves it](https://github.com/Oklahomawhore/AgentYou/commit/db6809be999275989a97d82959b80a120def366c) | Five searches, two introductions and one unavailable title. |

### With the network off

[Eight decisions and six pieces of writing](no-web.json) came from a fourth run. We removed `--web`. There was no writing assignment. At step 3 the model recalled its first piece, *The First Whisper*. Its next piece shifted from sound to touch. The seventh title says “Revised”. With `revises` set to null the program recorded a separate work. These texts are generated fiction.

Step 5 lost a 715-character piece because a note for the next wake exceeded its 300-character limit by three. We [separated storage from the next prompt](https://github.com/Oklahomawhore/AgentYou/commit/19a4796e47f8af0221825b7ac807007d38bc36ec), then replayed the first five recorded model responses. The fifth piece survived in full, as did the 303-character note. The next prompt included the first 300 characters of the note. The fixed replay is recorded separately under `replay`. Step 5 still shows the original failure.

### Past the introduction

**Where did the word “drowning” come from?** We started local Qwen3 4B with an empty journal and access to English Wikipedia. It chose Hurricane Frances from three leads. At midnight the daily list changed. It opened [a page it had found](https://en.wikipedia.org/w/index.php?oldid=1392545612) and chose the Florida section.

The first three model inputs contained neither “drowning” nor “carbon monoxide poisoning”. Both appeared in the fourth input, in the Florida passage. The model joined them in one phrase and looked it up in its journal. It tried again at step 7. Both lookups missed. The two expressions were over a hundred characters apart. The sequence cannot establish comprehension.

This run took 74 seconds on an accelerated clock. Four searches, one introduction, one section and two local lookups. We supplied no topic or section name. We had already used this opening feed to develop the reading feature.

| Trial | Earlier replies replayed | What the model did next |
| --- | --- | --- |
| [Intro only](https://github.com/Oklahomawhore/AgentYou/commit/317747fe4f8f1eb4ee1680b3e262538128b74547) | None | Wanted information on storm surge in Florida. The first 960 characters lacked the phrase. Three searches returned the same list. Three local lookups missed. |
| Show headings | First two | Opened Florida. The first 4,000 characters included “storm surge”. Its next five requests named unavailable sections. |
| Keep the excerpt and headings after a bad choice | First four, including the first failure | Asked for the nonexistent “Storm surge” heading four more times. |
| List each available action | First two | Read Florida twice, then looked for coastal erosion. No requests were rejected. Both local lookups missed. |

[Five runs and two sets of offline choices](read-sections.json) share one starting point. Even when replaying a saved reply, the program fetched live pages and result order could change. The file identifies the replayed steps, timings, revisions and failures. The accelerated clock skips revision checks between wakes. The 0.6.2 binaries read introductions only.

**Did it get any further on the second read?** In the last trial above, both reads ended with `dwel`. The 4,000-character limit cut through the middle of a word.

We tried a separate action to keep reading. We replayed three points in the hurricane run and [one in the rail run](DAY.md#english) with local Qwen3 4B, ten seeds each. It chose that action zero times in 40 decisions. We left it out.

The ordinary choice of Florida now returns all 5,388 characters. **We supplied a lookup** for `dwellings`. It found the word in the new copy. The two phrases the model actually sought were still absent.

We replayed [68 passages in six saved articles](passage-lengths.csv) through both readers. Complete passages went from 51 to 67. The longest returned 7,998 of 8,366 characters. Passage 0 is the introduction. Other numbers follow the offered headings. Counts are Unicode scalar values and Qwen3 tokens for the excerpt alone. We used past reads and one fixed revision test. More text reaching the model tells us nothing about comprehension.

What did the extra text change? We used two paired seeds at each of seven starting points with local Qwen2.5 1.5B. Both builds accepted 10 of 14 actions. The old and new readers had two and four rereads of the same passage, four and three missed lookups, and four and three search attempts respectively. The test used saved pages offline. Searches never reached Wikipedia. One old and two new calls exceeded the 220-second test limit. The other failures were incomplete or invalid responses. In four separate rechecks, both rail answers matched the first runs. Both Florida calls had timed out initially. One timed out again and one returned an invalid answer.

**Can it open a result after another search?** Starting empty on the Dec 10 feed, local Qwen3 made four searches. A title appeared in the second and third lists and disappeared from the fourth. It tried to open that title four times. The [previous build](https://github.com/Oklahomawhore/AgentYou/commit/d1d6884edcb91756bb31f817d14672354277bf91) rejected all four before making a request.

[That change](https://github.com/Oklahomawhore/AgentYou/pull/41) kept the last two nonempty searches within 16 steps. We restored each of the four histories separately and replayed that decision. All four requested the correct page ID from a local fixture. In a fresh run with the Dec 8 feed and live Wikipedia, the model searched six times, read once and made one local lookup. It never chose an older result. Both fresh runs used an accelerated clock.

**What if the last two searches return the same articles?** The four results at step 30 of the rail run were identical to those at step 28. Counting both lists displaced all four from step 25, including [the article it opened](DAY.md#english). The new rule brought the next choice from 10 titles to 14 on a copy of that history.

Across 73 points in two real-time and five accelerated journals, nine offered 22 additional opportunities to open a title, counting repeats. The other 64 requests were unchanged. **We supplied the 22 read actions.** Each requested the expected page ID from a loopback fixture.

### How to repeat the setup

[Local setup](TRY.md#english) · [Observation program](../crates/yourself-server/examples/wakes.rs) · [Decision rules](REACTIVE.md)

```sh
cargo run --locked --example wakes -- default_model 58736 1797119700 --web
```

Runs on 19 December 2026 UTC used [Qwen3 4B Instruct 2507, 4-bit](https://huggingface.co/mlx-community/Qwen3-4B-Instruct-2507-4bit/tree/50d427756c6b1b2fe0c0a10f67fbda1fc8e82c1b) with [MLX LM 0.32.2](https://github.com/ml-explore/mlx-lm/blob/v0.32.2/mlx_lm/server.py). Temperature was 0.5 with a limit of 1,600 output tokens and no fixed seed. Inference was local. Jev was absent. Each code revision contains its own action instructions.

We started five minutes before midnight. The example skips directly to each alarm, omitting any intervening edit checks. It requests a feed for the simulated day. Searches and introductions come from the live service. The regular executable uses wall time. Four traces cannot establish a success rate or subjective experience.

The public extracts include model plans and recorded results. Factual claims in model text are unverified. Article references include versions and excerpt checksums. Full journals and model requests remain private. The raw journal digest can be compared against an original but cannot reconstruct it.

### Can an outside event wake it early?

We ran `--once` twice against the same journal with the real clock and live Wikipedia. A scripted decision selected the featured article and asked to watch it. All times below are UTC on 19 December 2026.

| Time | Observation |
| --- | --- |
| 15:39:36 | The first invocation read [Martinique macaw, revision 1392387518](https://en.wikipedia.org/w/index.php?oldid=1392387518) and set an alarm for midnight. |
| 15:55:00 | Wikipedia published [revision 1392396044](https://en.wikipedia.org/w/index.php?oldid=1392396044), according to its revision history. |
| 16:10:13 | The second invocation detected the edit. A `revision` wake occurred 7 hours, 49 minutes and 47 seconds before the scheduled return. |

The two 960-character excerpts were identical. They did not reveal what the edit changed. After this test we added `excerpt_changed` so both models can distinguish an edit to the page from a change in the text they can see.

[Times, revisions and excerpt checksums](revision-check.json) · [Compare the two versions](https://en.wikipedia.org/w/index.php?diff=1392396044&oldid=1392387518)

### Checks with fixed inputs

- **Clock.** The [loopback test](../scripts/test_clock.py) always asks to rest for 61 minutes and leaves a numbered note. The first return comes five minutes later at midnight UTC. Six more follow at 61-minute intervals. We reopen SQLite at every turn and check that the note survives. This uses an accelerated clock and scripted decisions.
- **Network.** On 19 December 2026 at 14:44 UTC, the program received six titles from the [featured feed](https://en.wikipedia.org/api/rest_v1/feed/featured/2026/12/19). A fixture chose the first. The live service returned the introduction to [Martinique macaw](https://en.wikipedia.org/w/index.php?oldid=1392387518). This verifies transport. The choice was fixed. In a second run the fixed search query `light sculpture` returned four results. The program read [Akari (lamp)](https://en.wikipedia.org/w/index.php?oldid=1385873290) and later recovered the same revision by recalling step 2.
- **Change.** A [loopback test](../crates/yourself-server/src/tests.rs) watches version 9 for four hours. It receives the same revision, an older one, a different page and finally revision 11. Only that last response wakes the model early. A real revision may leave the introduction unaltered.
- **Jev.** Continue, change, rest and failure paths use local test responses. No live hosted inference or quality measurement was performed.

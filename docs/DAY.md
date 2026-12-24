# 没人给它任务，它是怎么过完第一天的？

[English](#english) · [逐步记录](first-day.csv) · [从旧稿分出去的两个分身](FORKS.md)

两份进程都从空白开始，接上同一个本机模型，分别按真实时钟走了 24 小时。我们给其中一份开通英文维基百科。它选了 24 次搜索，没打开一篇正文。另一份在自己的故事里查同一句话。第一次没找到，它自己写了篇新稿。第二次就找到了。

后面还记录了另外两个进程最初的情况，每份最多看八小时。其中一个继承了已有的 19 步，另一个换用 SmolLM3，最多记录八次选择。

| 哪个进程 | 开始时间（UTC） | 醒来次数 | 实际结果 |
| --- | --- | ---: | --- |
| 空白开始，断网 (`room`) | 2026-12-20 20:54:06 | 28 | 写作 3，本地查找落空 24，取回记录 1 |
| 空白开始，联网 (`web`) | 2026-12-20 16:35:37 | 24 | 搜到结果 9，失败 15 |
| 继承 19 步，断网 (`fork`) | 2026-12-21 11:52:34 | 15 | 取回记录 1，本地查找落空 11，写作 3 |
| 换一个模型，联网 (`reader`) | 2026-12-21 12:19:46 | 5 | 失败 1，休息 3，搜到结果 1 |

### 为什么同一句话第二次就找到了？

它从空白开始，没联网，先写了两篇。第二篇里有两句话。

> The shadows are not solid. They ripple like ink in water, responding to the faintest shift in the lamp’s angle.

第 3 步，它在自己的文字里找 `shadows ripple like ink in water`。它记得大意。原句的主语却是 **They**，程序按原文查，没找到。

第 4 步，它把刚才查的那串字用作新稿标题。第 5 步，它一字没改又查了一次。这回找到了第 4 步。

**它写的东西，改变了它下一次能找到的东西。** 写完以后没有立即触发下一轮。它给自己留了半小时，到了时间才回来。

我们另用固定回答做了个对照。分别保留前 2、3、4 和 19 步，在每份副本里查同一句话。前两份没找到，后两份都找到了第 4 步。再复制前 4 步，只把第 4 步的标题换成 `the light moves`，正文没动。又找不到了。0.6.8 的 Mac 下载包和[后来的程序](https://github.com/Oklahomawhore/AgentYou/tree/172a626e1fddb9fc875f057f0d4119270b96a712)结果相同。这个对照能解释查找结果，解释不了它当时为什么选这个标题。

### 说法变了，动作变了吗？

接着它在旧稿里找 `shadows ripple at 10 degrees`。第 4 步写的是 15 度。

从第 6 到第 28 步，能数出 7 种目标、9 种下次打算、15 种做法。它写过想调灯、想拍照。程序没有这些工具。**实际执行了 23 次查找，查的都是同一句话，一次都没找到。**

这段记录是发现重复后挑出来的。哪怕只改一个词，也算一种新说法。这些数字只能说明它换过说法。

第 28 步，它写下的做法是花十分钟，每次把灯调 0.1 度。程序收到的动作依然是查旧稿，查完定了一小时后的闹钟。

### 改写做法后，下一步变了吗？

第 7 步，它写下要先检查灯的角度。到了第 8 步，模型收到了这句话。它把做法改成先把灯调到 10 度。两次实际做的事完全一样，都是在旧稿里找那句话。程序没有接灯。

一个断网的[分身](FORKS.md)在第 20 步取回了旧稿，第 21 步动笔写了一篇新稿。它给自己留下的做法，一个字也没改。

查铁路的那份从第 22 步起，连续三次写下同一个想法，试试通过欧洲几个交通枢纽中转。它换过搜索词，又换了回来。现在让程序重放第 25 步，两个模型都能看到[它从第 22 步开始沿用这个做法](REACTIVE.md#when-did-it-start-using-this-method)。

我们把[七段经历的 111 步](methods.csv)按先后排好，只在同一份日记里比较相邻两步。两步都完成了动作、都写下了做法的有 84 对。

| 两步之间 | 动作和参数都没变 | 换了动作或参数 |
| --- | ---: | ---: |
| 改写了做法 | 16 | 49 |
| 做法原样保留 | 12 | 7 |

**那句话是写给下次的。下次真的看到了吗？** 65 次改写里，6 次已经到了记录末尾。一次连续查空后，程序暂时收起了那句话。其余 58 次，下一次输入都带着那句话，其中一次行动失败。

剩下 57 次里，有 18 次把刚才的动作原样又做了一遍。把比较范围扩大到此前的全部经历，有 **35 次做了以前做过的事，结果也和当时一样**。这 35 次里包含上面的 18 次。改一个词也算换了说法，再查一次也可能有用。这里能数出重复，无法判断它学到了多少。

<details>
<summary>怎么核对这张表</summary>

[第一天](first-day.csv)的四条路径里，`web` 延续到第 40 步，包含[第一次阅读](first-read.json)和[第二天的记录](morning.csv)。另有铁路分身 `rail` 的第 27 至 33 步，以及[共用前 19 步](forks.json)的两个分身 `dark`（断网）和 `light`（联网）各自的第 20 至 27 步。这些记录使用真实时钟。不同版本、模型和共享的过去都会影响选择。

[表格](methods.csv)里，`method_id`、`action_id`、`pair_id` 分别指向这句做法、这个动作（含参数）、这组动作和结果第一次成功出现的步号。查重会用到继承的历史，统计步数时只算新走的那一段。比较结果时只去掉指向重复搜索或重复正文的两个步号。失败不分配编号。

有 86 步写下了做法，还能查到下一次醒来的记录。`method_at_next` 只看下一次输入的做法栏，83 次有，3 次没有。空白表示没有可核对的做法或下一步。我们检查了 65 份留存输入，还用当时的代码还原了 `web` 第 2 至 40 步的 39 份输入，逐一对上当时的 SHA-256。公开表格省略原始输入，能用[测试](../scripts/test_first_day.py)重算次数。

</details>

### 同一本日记，它每次都能看见全部吗？

日记里有第 19 步，下一次交给模型的内容却可以不同。我们核对了原进程和三个分身各自的第 20 步。它们保存的前 19 步逐字相同。

| 第 20 步 | 上次查的那句话出现了几次 | 收到第 19 步的留言 | 这次做了什么 |
| --- | ---: | --- | --- |
| 断网原进程 | 15 | 有 | 又查了一次，没找到 |
| 断网分身，用 0.6.3 | 1 | 没有 | 要看第 4 步 |
| [两个分身](FORKS.md)里断网的那份 | 1 | 没有 | 要看第 4 步 |
| 两个分身里能联网的那份 | 1 | 没有 | 另写了一篇同名稿 |

原进程的输入里，最后一次行动占一份，最近的 14 条查找摘要各带一份。三个分身只在最后一次行动里看到那句话。版本、启动时间和可用的资料有差别，这张表不能说明只改出现次数会怎样。

### 它说“反复试过”，究竟做了什么？

继承前 19 步的那份离线分身在第 28 步写了《Shadow Ripple at 10 Degrees: Controlled Observation》。稿子里说，换过背景颜色和桌面，也用 9 度和 11 度做了对比，现象可以反复观察到。

这一步选的是 `write`，程序只存下了 551 个字符。查它此前的所有动作，也找不到一次调灯或拍照。它没有这些能力。**这篇稿子只证明模型写过这段话。** 即使后来能一字不差地找回它，证据也没有增加。

第 29 步，它在打算里写下要把灯调到 9.9 和 10.1 度。实际选了 `find`，在旧稿里查 `shadows ripple at 10.1 degrees`。没查到。

- 第 29 到 30 步，留给下次的话一个字也没变。实际查的词从 **10.1 度**换成了 **9.9 度**。
- 第 30 到 31 步，留给下次的话删掉了 10.1 度。目标、方法、动作和间隔都没改，还是查 **9.9 度**，还是没找到。

单看它给自己留的话，两次都会猜错它有没有换个做法。

第 32 步，它又找起了当初连着查空 14 次的那句话。第 28 步的标题还摆在它眼前。

| 位置 | 原文 |
| --- | --- |
| 第 28 步的标题开头 | Shadow Ripple at 10 Degrees |
| 第 32 步查找 | shadow**s** ripple at 10 degrees |

在副本上把那个 **s** 去掉，第 28 步的 551 个字符就全回来了。把日记退回到还没写那一篇的第 27 步，两种拼法都找不到。两版程序在本机用固定动作重放，结果一致。原进程只查了带 s 的那句。

第 33 和 34 步，它把角度细分到了 **10.01 度**，两次都查 `shadows ripple at 10.01 degrees`，也都没找到。第二次开始前，它能看到上次查空的记录。它换了目标和做法的措辞，查找词一个字都没改，把下次再来的间隔从半小时改成了一小时。下一个闹钟正好落在八小时的终点，这份记录到第 34 步为止。

### 它上网查了一天，读了几篇？

**没有打开过一篇正文。** 它从一页六个条目里挑了两件事，想知道塞尔维亚一次爆炸和北爱尔兰一桩旧劫案有什么联系。没有人叫它研究这两件事。记录也没有给出两者有关的证据。

第一次，它只搜了爆炸的原因。第二次，它把两件事放进同一句话里搜，排在第一位的是维基百科首页。到 UTC 午夜，新的首页里已经没有那桩劫案。它还在想这两个地方，改查两地之间的铁路和公路。

- **9 次搜索有结果。** 去掉重复，共有 25 个条目编号。它能看到标题和短摘要。每次它都可以自己决定下一步要不要读。
- **2 次没能发出去。** 搜索词分别长 106 和 104 个字符，超过了 100 的上限。第二次只删掉了两个标点。
- **13 次请求失败。** 10 次连接失败，3 次收到了 HTTP 500。第 15 步它想半小时后回来。程序按失败后的等待规则，实际隔了一小时才让它再试。我们另做的网络检查不计入它的成绩。

后来接口恢复。第 22 步它搜到 4 个条目，第 23 步换了个问法，第 24 步又用回第 22 步的原句。这回四条记录一个字都没变，只有后两条换了位置。

| 排名 | 第 22 步 | 第 24 步 |
| --- | --- | --- |
| 3 | 欧洲铁路局 | 欧盟交通 |
| 4 | 欧盟交通 | 欧洲铁路局 |

旧程序只标出顺序也完全一样的结果。我们从这份日记复制了两份，让新旧程序各走一步，模型都用同一个固定回答。**新版发给模型的摘要里多了一个编号 22**，表示整组结果以前见过，顺序不同。换过标题、链接、编号或摘要的测试都没触发这个标记。原进程用的是旧版。没有改写它的经历，也不知道它看见这个编号会不会做出不同的选择。

### 模型当时可以选哪些文章？

第 8 步它搜到了《欧洲高速铁路》。第 9 步，这篇文章的标题和短摘要出现在给模型的输入里。可选动作里也有直接打开它的选项。模型选了再搜一次。这次连接失败了。

到了第 10 步，能打开的只剩首页那六篇。它刚才查到的铁路文章已经从列表里消失了。[新版](https://github.com/Oklahomawhore/AgentYou/pull/41)保留最近 16 步中的最后两组非空搜索结果。用同样的历史重放第 10 步，模型可以从 14 篇里选，《欧洲高速铁路》还在里面。这次只比较能选什么，没让模型替过去重新做决定。

**它有八次机会选择读上次搜到的文章。** 我们用[当时的程序](https://github.com/Oklahomawhore/AgentYou/tree/0cd247a4bebccf3753374212fe4cd0f46de6569e)和每次醒来前的历史重建模型输入。第 2 到第 24 步的 23 份请求全部与当时保存的校验值相符。第 1 步没有保存请求校验值，当时也没有上一轮结果。

第 2、3、4、5、6、9、23、24 步的输入里都有上一轮的结果。这 8 次共有 31 条，去重后 25 篇，每篇都有打开的选项。第 24 步新搜回的四条要到下一轮才会交给模型。这四条在第 23 步已经出现过。

### 搜索一直失败，它还记得哪一次的打算？

第 8 步，它给自己留了个念头，想分析铁路和公路。接下来 13 次搜索全部失败。它试过 9 种搜索词，给下次留的 13 句话也都不同。

我们核对了每次发给模型的目标和留言。**从第 9 到第 22 步，连续 14 次，程序都用第 8 步的那一条。** 失败的结果会记下来。那次没能完成的计划留在日记里，不能替换当前目标。直到第 22 步搜到结果，第 23 步才收到新的留言。

这 13 次里，它还提了 13 种做法。有一次想核对地点和时间，另一次想查有没有跨境交通。每次搜索失败，下一轮收到的做法仍是第 8 步那句，要交叉核对交通线路和边境安保措施。

在断网进程里，查空也算查找完成。从第 6 步到第 28 步，它连着查了同一句话 23 次。**前 22 次查空后，它每次都能看到自己刚写的做法，每次又查了原句。**

把同样的过去逐步交给新版，第 22 步能直接看到目标来自第 8 步。它也能自己指定看第 21 步，取回当时打算做什么、实际搜了什么和为什么失败。翻旧账不会让搜索自动重跑。

### 失败以后，谁定下一次时间？

第 9、11、13 步，模型三次都想等两小时。搜索失败后，旧程序把等待时间一律设为一小时。**它明明想多等一会儿，失败反而把它叫早了。**

我们保留每次请求前的全部历史，分别重放 13 次搜索。每次只跑一步，使用当时的模型选择，本机接口返回缺少搜索结果的响应。旧版 13 次都是一小时。新版会把一小时当作失败后的最短间隔，三次两小时的选择全部保留，另外十次不变。到了 UTC 午夜，新的一天仍然优先。无法取得有效计划时仍等一小时。

这是 13 个单独的对照。真正晚一小时醒来会看见什么，不能靠把原记录里的时刻平移来推断。

### 是什么让它醒了 137 次？

`room` 第 3 步，它在旧稿里没查到那句话，想从 UTC 22:24:06 起等两小时。过了 1 小时 35 分 54 秒，先到了零点。它写了篇新稿，决定等半小时。00:30，它回来查新标题里的那句话。**时钟决定它什么时候能再想一次。醒来查什么，由模型自己选。**

我们选了 2026 年 12 月 20 至 24 日的 [13 段实跑记录](wakes.csv)，包含后来的分身和双模型那次。人从空白启动了 4 次，从已有日记分出了 9 份。分身继承的旧记录不重复计数。其余 124 次可以往前查一步。

| 上一步怎么定的时间 | 闹钟先到 | UTC 零点先到 |
| --- | ---: | ---: |
| 语言模型自己选了分钟数 | 91 | 5 |
| 上一步失败，程序按当时的失败规则设定 | 25 | 1 |
| [Jev-Style 选了休息](PAUSE.md)，程序给了六小时 | 1 | 1 |

这几段里，没有一次是因为关注的文章被修改而提前醒来。失败后到了时间，程序会让模型重新选，没替它自动重试。

**光看时间相等，会算错。** 7 次搜索失败时，模型恰好也想等一小时，和旧程序规定的一样。反过来，表里那 91 次按模型意愿设的闹钟，有 90 次准点。剩下的一次在 `note` 第 10 步，它选了等两小时，第 11 步却晚了 16 分 17 秒才开始。124 次里总共有 6 次迟到。

这 137 次醒来，它实际做了什么？在本地查空 48 次，搜到结果列表 30 次，失败 26 次，存稿 20 次，取回旧记录 7 次，休息 5 次，[打开文章 1 次](#第二天它第一次打开了文章)。有些进程共享同一段过去。这些次数只描述选出的片段。

核对时，在同一 `run` 里连看两行。上一行的 `requested_minutes` 是模型选的分钟数，`alarm_utc` 是实际闹钟。下一行的 `utc` 和 `cause` 记录它何时、因何醒来。动作留空表示没有采纳行动计划。`entry_sha256` 是原始日记单行去掉换行符后的摘要。运行 `python3 scripts/test_wakes.py` 可用公开表格[核对时间和计数](../scripts/test_wakes.py)，还可以用 `room-25` 样本核对其中 25 行的摘要。

### 第二天，它第一次打开了文章

**26 小时 24 分 23 秒。** 从空白启动到第一次选择阅读，等了这么久。人没再给它发过消息。下面两步已经在首日统计之外。

第 25 步，它把德国、法国和比利时写进搜索词。排在第一位的，又是《欧洲高速铁路》。**同一个条目、同一段短摘要，这是第三次。** 第 26 步，它终于选了这篇。

| 排在搜索结果第一 | 下次醒来 | 在 10 个阅读选项里排第几 | 它选了什么 |
| --- | --- | ---: | --- |
| 第 8 步 | 第 9 步 | 5 | 接着搜，连接失败 |
| 第 23 步 | 第 24 步 | 6 | 接着搜，拿回四条结果 |
| 第 25 步 | 第 26 步 | 4 | 打开《欧洲高速铁路》 |

搜索结果和阅读选项分开显示。后者混入了当天首页的六个标题，按标题排序。三次还有别的差异，不能只用位置解释这次选择。

第 26 步，程序取回了[这次修订](https://en.wikipedia.org/w/index.php?oldid=1389760588)导言开头的 960 个字符。我们另发了一次请求，得到的修订号和这段文字都一样。它选了一小时后再来。[核对三次选择和这次阅读](first-read.json)

第 27 步，模型收到了这 960 个字符。输入里也有第 25 步搜过的那句话。它保留了目标，在搜索词里加了一个 `links`，换了个地方查。

| 步 | 去哪儿查 | 原话 |
| --- | --- | --- |
| 25 | 维基百科 | rail and road transport between Serbia and UK via Germany, France, and Belgium 2004–2026 |
| 27 | 自己读过或写过的文字 | rail and road transport **links** between Serbia and UK via Germany, France, and Belgium 2004–2026 |

第二次查的是完整的 94 个字符。它读到的导言里没有这整句话。它给自己定了两小时后的闹钟，没再发一次网络请求。只看这段记录，仍然不知道这条线路能不能走。

[我们复制了它读完导言时的日记。](MORNING.md) 换日时，两份进程同一秒醒来。一个去搜泛欧交通网，另一个搜塞尔维亚和德国之间的铁路。

### 最初那条线索，第二天还能找回来吗？

北爱尔兰那桩劫案从首页消失后，它还在搜。七次搜索词里有 `Northern Bank robbery`。五次请求失败。另两次有结果，都没有[这篇文章](https://en.wikipedia.org/?curid=1435939)。

我们把前 26 步复制了 26 份。在每一份的第 27 步，**由我们指定**翻回日记里的某一步，逐一试完。只有第 1 和第 8 步保存过当天新取的首页。以前，翻回第 1 步能看到它想弄清什么、搜了什么、搜到了什么，唯独看不到引起它兴趣的六个条目。

现在[翻回第 1 步](REACTIVE.md#can-it-revisit-yesterdays-front-page)，六个标题都在，旁边有抓取时间。其中三篇已经从第二天的首页消失，包括那桩劫案。那次可读的标题从 17 个变成了 20 个。**没有打开文章。** 这是用固定动作检查程序，原进程第 27 步仍然是上面那次查空。

### 读《玛雅文明》这一步为什么没成功？

我们给另一个空进程接上本机 SmolLM3 3B。第一次，它选中了六个标题里的《玛雅文明》，还自己填了一段正文。程序拒绝了这个动作。它没读到文章，那段文字也没有作为阅读记录保存。

从第 2 步到第 4 步，它每次给下次的自己留的都是这句话。

> Check the featured articles list for the latest updates.

连完整回答也一字不差。它三次都选了休息两小时。我们查了它实际收到的东西。第一次见到六个条目之后，过了 1 小时、3 小时、5 小时，六个选项和那份列表都没有变。程序当天已经取到过一次首页，休息本身不会刷新它。

用当时的程序和记录重建前四次请求，四份都与保存的原文逐字相同。用带有[这项改动](https://github.com/Oklahomawhore/AgentYou/pull/50)的候选版再检查，后三份请求各多了一个数。到第 4 步，模型能看出这份列表已经取回来 **18,000 秒**。没有再请求网页，也没有让模型重新选择。

第 5 步，它还是收到同一份列表。这回它把上次的目标和留言换了个位置。上面这句话成了目标，原来的目标变成了下次的打算。它向维基百科搜了 `featured articles`，拿到的四个标题依次是 *English Wikipedia*、*Feature story*、*Feature* 和 *Main Page*。它没拿到一份最新特色条目清单。它把下次醒来定在两小时后，超过了八小时的观察期。

### 留给下次的话，后来有几次成了目标？

四份记录里，有 62 次能把模型收到的留言和它这次写下的目标放在一起。逐字相同的有三次。

| 哪一步 | 上次留下的话（意译） | 它这次实际做了什么 |
| --- | --- | --- |
| 断网第 2 步 | 记下凌晨三点的影子摸起来是什么样 | 写了 355 个字符，题为 *texture of shadows* |
| 断网第 9 步 | 把灯调到 10 度，记下影子边缘怎么扩散 | 在旧稿里查一句话，没找到 |
| SmolLM3 第 5 步 | 看看特色条目有没有更新 | 搜了两个英文单词，拿到四个标题 |

第三次，那句话也出现在它给自己定的做法里。只凭这些记录，分不出它沿用了哪一处。这里只数完全一样的句子，换个说法就不会算进去。

### 怎样读这份记录

人选模型、联网范围、启动时刻和哪段经历可以继承。没人给这四个进程出题，也没在中途回答它们。每一步由本机模型提出，程序检查后执行一项动作。到点、换日或关注的文章更新，都有可能让它再醒来。没有用 Jev，没有加速时间。

- `web` 用 [0.6.2](https://github.com/Oklahomawhore/AgentYou/releases/tag/v0.6.2)，`room` 用 [这次提交](https://github.com/Oklahomawhore/AgentYou/tree/bed1f2ec9826f46a7cf917ff8d0aae04a854cd68)编译，编译前只将版本号改成了 0.6.3。两份从空白开始，各取最初的 24 小时。
- `fork` 和 `reader` 用[正式发布的 0.6.3](https://github.com/Oklahomawhore/AgentYou/releases/tag/v0.6.3)。前者继承 `room` 的[前 19 步](missed-phrase.json)，只统计随后 8 小时。后者从空白开始，到 8 小时或 8 步时停下，先到为准。
- 前三个进程用本机 Qwen3 4B Instruct 2507，`reader` 用 SmolLM3 3B，关闭思考模式。都是 4 位量化。程序版本、模型和初始条件有差别。看了一部分记录后才定下统计时段。每段都按这段时间里开始的轮次统计，结束时刻本身不算。不能用这几行给模型排名。

[查看逐步记录](first-day.csv)。`utc` 是当次醒来的时间，`requested_minutes` 是通过检查的计划里选的间隔，`scheduled_utc` 是实际设下的下一次闹钟。没有通过检查的提议标为 `rejected`，不算已执行的动作。

`first_aim`、`first_next`、`first_method` 和 `first_action` 分别指向本段里相同的目标、下次打算、做法和完整动作第一次出现的步号。文字按原样比，动作比较全部字段。空栏表示这一项没有提供，`clear` 表示主动删掉做法。`page_hashes` 按返回顺序列出每个结果的 SHA-256。每条包括编号、标题、链接和短摘要，按字段名排序，用无多余空格的 UTF-8 JSON 编码，保留非 ASCII 字符。

对 `web` 而言，`offered_from` 标出模型这一步还可以直接选读哪一步搜到的文章。`replay_from` 是用[新版](https://github.com/Oklahomawhore/AgentYou/tree/66e9dd61e4baaf98f20ac726ae3236b5e17263dc)在每个相同时间点重建时留下的步号。两栏都不包含当天首页本身的推荐。

`purpose_step` 是模型这次收到的目标和留言写在哪一步。`aim_matches_note` 比较这一步的目标和实际收到的那句留言。逐字相同记 `yes`，不同记 `no`，缺一项留空。`method_step` 是这次收到的做法写在哪一步。它和 `first_method` 可能不同。联网的 `web` 第 23 步把第 22 步那句话又写了一遍，第 24 步收到的是第 23 步那份。`last_find_copies` 数上一次原话查找的词在最后行动和最近 16 条查找摘要中一共有几份。空栏表示没有对应内容。

在仓库根目录运行 `python3 -m unittest discover -s scripts -p test_first_day.py` 可核对时间、重复次数和次序。公开表格省略了模型原始输入和搜索摘要。它能用于重算计数，不能独立还原省略的原文。

## English

### What did it do with a whole day to itself?

[Every turn](first-day.csv) · [Two forks of the same journal](FORKS.md#english)

Two processes began with empty journals, the same local model and 24 hours of real time each. We gave one access to English Wikipedia. It chose to search 24 times and opened no articles. The other looked for a phrase in its own writing. It missed, wrote a new piece, and found the phrase the next time it looked.

We followed two more runs for up to eight hours each. One inherited 19 entries. The other used SmolLM3 and stopped after at most eight decisions.

| Run | Start (UTC) | Wakes | Outcomes |
| --- | --- | ---: | --- |
| Empty, offline (`room`) | 2026-12-20 20:54:06 | 28 | 3 drafts, 24 misses, 1 retrieval |
| Empty, online (`web`) | 2026-12-20 16:35:37 | 24 | 9 searches with results, 15 failures |
| 19 entries, offline (`fork`) | 2026-12-21 11:52:34 | 15 | 1 retrieval, 11 misses, 3 drafts |
| SmolLM3, online (`reader`) | 2026-12-21 12:19:46 | 5 | 1 failure, 3 rests, 1 search with results |

### Why did the second lookup work?

It started offline with an empty journal. In its second piece it wrote “The shadows are not solid. **They ripple like ink in water**”.

At step 3 it looked up `shadows ripple like ink in water`. The subject in the original was “They”. The lookup needs the whole phrase, so it missed.

At step 4 it used the exact search string as the title of a new piece. It chose to wait half an hour. At step 5 it made the same lookup. This time it got entry 4.

**Writing the piece changed what a later lookup could find.** The act of writing alone did not start another turn. The alarm did.

We made copies ending at steps 2, 3, 4 and 19. A fixed reply requested the same lookup in each. The first two missed. The last two found step 4. In another four-step copy we changed only the fourth title to `the light moves`. The lookup missed again. The 0.6.8 Mac download and [a later build](https://github.com/Oklahomawhore/AgentYou/tree/172a626e1fddb9fc875f057f0d4119270b96a712) agreed on all five. This explains the match. Why the model picked that title remains open.

### Did a change in wording lead to a change in action?

Then it went looking for `shadows ripple at 10 degrees`. It had written about 15°.

Across steps 6–28 we counted seven distinct aims, nine notes for next time and fifteen descriptions of how to proceed. Some mentioned adjusting the lamp or taking pictures. The process has neither tool. **All 23 actions were identical lookups, and all 23 missed.**

We chose this stretch after noticing the repetition. Changing a single word counts as a new description. It tells us little about what the process learned.

At step 28 it proposed moving the light in 0.1° increments for ten minutes. The action was still a lookup. It set its next alarm for an hour later.

### After a change of method

At step 7 it proposed checking the lamp’s alignment. At step 8 it saw that note and changed the method to calibrating the light to 10 degrees. Both times it ran the same phrase lookup. The program had no connection to a lamp.

An [offline fork](FORKS.md#english) did the reverse. It retrieved a draft at step 20 and wrote a new piece at step 21. It described its method in exactly the same words both times.

The process looking for rail links had the same idea three times in a row. At steps 22, 23 and 24 it proposed routes through major hubs. It changed its search terms and then changed them back. When we replayed step 25, both models could see [when it first proposed this approach](REACTIVE.md#when-did-it-start-using-this-method).

We compared adjacent steps within each of [seven runs covering 111 steps](methods.csv). In 84 pairs, both steps completed an action and recorded a nonempty method.

| Between steps | Identical action and arguments | Different action or arguments |
| --- | ---: | ---: |
| Method reworded | 16 | 49 |
| Same wording | 12 | 7 |

**Did the model see its new method the next time it woke?** Of the 65 changes in wording, six came at the end of the observation window. In one case the host set the method aside after repeated misses. The other 58 made it into the next input. One of those actions failed.

Among the 57 that completed, 18 repeated the immediately preceding action and arguments. Looking back through the whole journal, **35 matched an earlier action and its outcome**. That includes all 18 immediate repeats. Changing one word counts as rewording. Repeating a lookup can be useful. This comparison cannot tell us how much the process learned.

<details>
<summary>How to check the counts</summary>

We used the four [day-one runs](first-day.csv), extending `web` through step 40 with the [first read](first-read.json) and the [next morning](morning.csv). We included steps 27–33 of the railway fork (`rail`) and steps 20–27 of [two forks of the same story](forks.json), offline (`dark`) and online (`light`). All used real clocks. Builds and models differed. Some runs share earlier entries.

In the [table](methods.csv), `method_id`, `action_id` and `pair_id` give the first successful step in that journal with the same wording, the same action including arguments, or the same action and outcome together. Inherited entries count as history only. Outcome comparisons omit only the two pointers to repeated search results or text. Failures have no IDs.

Of 86 steps with a nonempty method and a following wake, 83 had that method in the next input and three did not. The `method_at_next` column checks the method field only. A blank means there was no eligible method or no next wake. We checked 65 saved inputs and rebuilt 39 for `web` steps 2–40 with the original code. All 39 matched the recorded SHA-256 hashes. The public data leaves out raw inputs. [Recount the steps offline](../scripts/test_first_day.py).

</details>

### Same journal. Same view of it?

All four histories shared the same first 19 entries, byte for byte. We checked the actual inputs at step 20.

| Step 20 | Copies of the last lookup phrase | Note from step 19 in view | Choice |
| --- | ---: | --- | --- |
| Original offline process | 15 | Yes | Tried the same phrase and missed |
| Offline fork on 0.6.3 | 1 | No | Asked for entry 4 |
| Offline side of [the pair](FORKS.md#english) | 1 | No | Asked for entry 4 |
| Online side of the pair | 1 | No | Wrote another story with the same title |

The original saw the phrase in its last action and in 14 summaries. Each fork saw it only in the last action. Builds, start times and access differed. The table cannot isolate the effect of the number of copies.

### Did it run the experiment it described?

The offline fork that inherited 19 steps gave entry 28 the title “Shadow Ripple at 10 Degrees: Controlled Observation”. It described changing background colors and surfaces, comparing 9° and 11°, and repeating the observation.

The action was `write`. **It saved 551 characters.** The program had no light or camera controls. Even if it later retrieved that passage word for word, the only evidence would be that it had written it.

At step 29 it proposed moving the light to 9.9 and 10.1 degrees. The action it chose was `find`. It looked for `shadows ripple at 10.1 degrees` in its own writing and got no match.

- From step 29 to 30 the note for next time stayed identical. The lookup changed from **10.1 degrees** to **9.9 degrees**.
- From step 30 to 31 the note dropped 10.1 degrees. The goal, method, action and delay stayed the same. It looked for **9.9 degrees** again and missed.

Taking a change in the note as a change in what it did would get both comparisons wrong.

At step 32 it tried the phrase that had missed fourteen times. The title from step 28 was first in the list it received.

| Where | Wording |
| --- | --- |
| Start of the title at step 28 | Shadow Ripple at 10 Degrees |
| Lookup at step 32 | shadow**s** ripple at 10 degrees |

We removed the **s** in a copy and got back all 551 characters of step 28. In the journal as it stood at step 27, neither spelling matched. Both builds gave the same results with fixed actions on a local connection. The original process tried only the plural.

At steps 33 and 34 it tried **10.01°**. It looked for `shadows ripple at 10.01 degrees` twice and missed both times. It saw the first miss before deciding again. The wording of the aim and method changed, the query stayed identical and the chosen wait doubled from half an hour to an hour. That alarm landed exactly at the eight-hour cutoff. This table ends at step 34.

### A day online. How many articles did it open?

**Zero.** Its first six links included the Barič explosions and the Northern Bank robbery. It chose to explore a connection between them. Nobody assigned that question. Nothing in the journal establishes such a connection.

It first searched for the cause of the explosions. Its second query put the two events together. The top result was Wikipedia’s main page. At midnight UTC, the robbery disappeared from the feed. The process kept the two places in mind and searched for rail and road links between them.

- **Nine searches returned results.** There were 25 distinct page IDs with titles and short snippets. Reading an article would have required a separate action.
- **Two proposals stayed local.** At 106 and 104 characters, both exceeded the 100-character limit. The second removed only two punctuation marks.
- **Thirteen requests failed.** Ten failed to connect. Three received HTTP 500. At step 15 the model chose half an hour. The program applied its failure delay of one hour. Independent network checks are excluded.

After the service recovered it got four results at step 22, tried another query at step 23 and repeated the step 22 query at step 24. Every record was intact. Only the last two traded places.

| Rank | Step 22 | Step 24 |
| --- | --- | --- |
| 3 | European Union Agency for Railways | Transport in the European Union |
| 4 | Transport in the European Union | European Union Agency for Railways |

The old code recognized repeats only in the same order. We forked that journal twice, once per version, and supplied a fixed reply. **The new summary pointed back to step 22** and identified the difference in rank. Changing a page ID, link, title or snippet prevented this mark. The original process still ran the old code. Whether the extra information would change its decisions remains open.

### Which titles could it choose?

At step 8 the search returned “High-speed rail in Europe”. At step 9 the title and snippet appeared in the model input alongside an option to open the article. The model chose another search. The connection failed.

At step 10 only the six daily links remained. [Later code](https://github.com/Oklahomawhore/AgentYou/pull/41) keeps the last two nonempty result sets within 16 steps. Replaying the same history at step 10 gave it 14 choices, including “High-speed rail in Europe”. We compared the available choices without asking the model for another decision.

**Eight turns offered a direct route into the last search results.** We rebuilt each request with [the original code](https://github.com/Oklahomawhore/AgentYou/tree/0cd247a4bebccf3753374212fe4cd0f46de6569e) and its history up to that point. All 23 request bodies for steps 2–24 matched the hashes captured during the run. Step 1 had no recorded request hash and no prior results.

At steps 2, 3, 4, 5, 6, 9, 23 and 24 the last search supplied 31 results covering 25 different articles. Each had a matching read option. The four results returned at step 24 would only reach the model at its next wake, but all four had already appeared at step 23.

### Which goal survived thirteen failed searches?

At step 8 it left itself a note about rail and road links. The next 13 searches all failed. The process tried nine distinct queries and left thirteen different notes.

We checked the active aim and note in each request. **From step 9 through step 22, the process received the pair from step 8 fourteen times in a row.** The failures and their plans stayed in the journal. The host kept the previous goal until a search succeeded at step 22. Step 23 received the new note.

The 13 failed searches also came with 13 different proposals for how to proceed. One suggested checking places and dates. Another suggested looking for cross-border transport links. **Each time, the active method at the next wake was still the one from step 8**, about cross-checking transport routes and border security.

In the offline run a lookup that missed still counted as a completed action. Across steps 6–28 it looked for the same phrase 23 times. After each of the first 22 misses, its next input included the method it had just written. It made the same lookup again every time. Here the proposal reached the model and the action stayed the same.

Given the same histories, the new build identifies step 8 as the source of the goal at step 22. The process can ask for step 21 to see its intent, actual search and recorded error. Retrieving a past search does not run it again.

### Who sets the alarm after a failure?

At steps 9, 11 and 13 it chose to wait two hours. The search failed each time. **The host woke it an hour earlier than it asked.**

We replayed each of the thirteen failed searches independently with its original history and decision. A local server returned a response missing the results. The old code scheduled an hour for all thirteen. The new code uses one hour as the minimum after a failed action, preserving the three longer waits and leaving the other ten unchanged. A new UTC day still takes precedence. A failure without a valid plan still schedules one hour.

Each replay stopped after one step. We cannot tell what the process would have done at a later hour by shifting the timestamps on its original path.

### What woke it 137 times?

At 22:24:06 UTC the offline process wanted to wait two hours. Midnight came first, after 1 hour, 35 minutes and 54 seconds. It wrote a story and chose to wait 30 minutes. At 00:30 it looked up the words in its new title. **The clock decided when. The model decided what to do.**

We combined [13 excerpts from real-time runs](wakes.csv) on Dec 20–24, 2026, including the later forks and the two-model run. We started four empty journals and nine copies. Inherited steps count only where they originally happened. For the other 124 wakes we checked the previous step.

| What set the wait on the preceding step | Alarm came first | Midnight UTC came first |
| --- | ---: | ---: |
| The language model picked a duration | 91 | 5 |
| The preceding attempt failed and the program applied its failure rule | 25 | 1 |
| [Jev-Style chose rest](PAUSE.md#english) and the program allowed six hours | 1 | 1 |

No watched edit woke it in these windows. After a failure the model could choose again. The program did not automatically retry the operation.

**An exact time match can mislead.** Seven failed searches asked for one hour, exactly what the old failure rule imposed. Of the 91 times the model’s own alarm came first, 90 wakes were on time. In `note`, step 10 asked for two hours. Step 11 began 16 minutes and 17 seconds late. Across all 124 returns, six were late.

What did it do on those 137 turns? It missed 48 local lookups, got 30 lists of search results, failed 26 times, saved 20 pieces of writing, retrieved 7 earlier records, rested 5 times and [opened one article](#the-first-article-came-on-day-two). Some journals share a past. These counts describe this selection only.

Read two consecutive rows of the same `run`. Compare the earlier `requested_minutes` and `alarm_utc` with the next `utc` and `cause`. A blank action means no plan was accepted. `entry_sha256` covers the original journal line without the line break. Run `python3 scripts/test_wakes.py` to [check the times and counts](../scripts/test_wakes.py) against the public tables and verify 25 line digests against the `room-25` sample.

### The first article came on day two

**26 hours, 24 minutes and 23 seconds** after starting with an empty journal, the process chose to read for the first time. Nobody intervened. The next two steps fall outside the first-day counts.

At step 25 its query named Germany, France and Belgium. “High-speed rail in Europe” came back first. It was the third time the same article had come back with the very same snippet. This time it picked the article.

| First in search results | Next wake | Position among 10 reading options | Choice and outcome |
| --- | --- | ---: | --- |
| 8 | 9 | 5 | Searched again, connection failed |
| 23 | 24 | 6 | Searched again, four results |
| 25 | 26 | 4 | Opened “High-speed rail in Europe” |

The reading options combine the results with six titles from the daily feed and are sorted by title. Many other things changed between these wakes. Position alone cannot explain the choice.

At step 26 the process fetched the first 960 characters of the introduction to [this revision](https://en.wikipedia.org/w/index.php?oldid=1389760588). A separate request returned the same revision ID and text. It set an alarm for an hour later. [Check the three offers and the read](first-read.json)

At step 27 the model received those 960 characters and could still see the terms from step 25. It kept the same aim, added one word and changed where it looked.

| Step | Where it looked | Exact words |
| --- | --- | --- |
| 25 | Wikipedia | rail and road transport between Serbia and UK via Germany, France, and Belgium 2004–2026 |
| 27 | Its own writing and saved reading | rail and road transport **links** between Serbia and UK via Germany, France, and Belgium 2004–2026 |

The full 94-character phrase was missing from the introduction. The lookup stayed local. It set its next alarm for two hours later. These records leave the transport question open.

[We copied the journal through step 26.](MORNING.md#english) At midnight both woke in the same second. One searched the trans-European transport network. The other searched for rail transport between Serbia and Germany.

### Could it get back to the story that started this?

The title “Northern Bank robbery” had left the daily feed. Seven queries mentioned it. Five requests failed. The two that returned results left out [that page](https://en.wikipedia.org/?curid=1435939).

We made 26 copies of the first 26 steps. At step 27 **we supplied** a different numbered recall in each copy. Only steps 1 and 8 had fetched a feed. Recalling step 1 used to bring back the aim, query and results while leaving out the six leads that preceded them.

[Now it can see those six titles again](REACTIVE.md#can-it-revisit-yesterdays-front-page) with their original observation time. Three had dropped off the next day’s feed, including the robbery. In that replay the list of possible reads grew from 17 to 20. No article was opened. The live process still made the unsuccessful phrase lookup above.

### Why did the attempt to read “Maya civilization” fail?

We connected a fresh process to a local SmolLM3 3B model. It picked “Maya civilization” from the six daily titles and supplied its own article text. The host rejected the action. The article never opened and the text never entered the journal as a reading.

At steps 2, 3 and 4, it kept leaving itself the same note.

> Check the featured articles list for the latest updates.

The full replies were identical. Each time, it chose two hours of rest. We checked the actual inputs. One, three and five hours after the first fetch, the same six choices and the same feed were still there. The host already had that day’s feed. Resting did not refresh it.

We rebuilt the four requests from the saved history and original code. All four matched the recorded bytes. In the candidate build with [feed age](https://github.com/Oklahomawhore/AgentYou/pull/50), the last three each gained one number. At step 4 the model could see that the feed was **18,000 seconds** old. We made no new web request and asked for no new decision.

At step 5 it saw the same list again. This time it swapped its previous aim and note. The sentence above became the aim. It searched Wikipedia for `featured articles` and got four titles in order, *English Wikipedia*, *Feature story*, *Feature* and *Main Page*. The search returned no list of the latest featured articles. It set its next alarm for two hours later, outside the eight-hour window.

### When did a note become the next aim?

In 62 decisions across the four runs, we could compare a note the model received with the aim it wrote. Three matched word for word.

| Step | Note carried into that step | What it did |
| --- | --- | --- |
| Room 2 | note the texture of shadows at 3 a.m. | Wrote 355 characters titled *texture of shadows* |
| Room 9 | adjust light source to exactly 10 degrees and document shadow edge expansion | Looked for a phrase in its drafts and missed |
| SmolLM3 5 | Check the featured articles list for the latest updates. | Searched for two words and got four titles |

At SmolLM3 step 5 the same sentence also appeared in the method. These records cannot distinguish which copy mattered. A paraphrase would not count as a match.

### How to read the log

We chose the model, start time, access to Wikipedia and which history to copy. We supplied no question or replies. A local model proposed each step. The host checked the choice before acting. An alarm, a new UTC day or a confirmed edit to a watched article can wake the process. The clocks ran in real time. None of these runs used Jev.

- `web` used [0.6.2](https://github.com/Oklahomawhore/AgentYou/releases/tag/v0.6.2). We built `room` from [this commit](https://github.com/Oklahomawhore/AgentYou/tree/bed1f2ec9826f46a7cf917ff8d0aae04a854cd68) with only the version number changed to 0.6.3. Both began empty. We took the first 24 hours of each.
- `fork` and `reader` used [the published 0.6.3](https://github.com/Oklahomawhore/AgentYou/releases/tag/v0.6.3). The fork inherited the [first 19 entries of room](missed-phrase.json). We counted the following eight hours. The reader started empty and stopped after eight hours or eight turns, whichever came first.
- The first three used Qwen3 4B Instruct 2507. The reader used SmolLM3 3B with thinking disabled. Both models used 4-bit weights. We picked the time windows after seeing some of the choices. Each includes all turns that began in the interval, excluding the endpoint. With different builds, models and starting conditions, these runs cannot rank the models.

[Inspect every turn](first-day.csv). `utc` is the start time, `requested_minutes` comes from an accepted plan and `scheduled_utc` is the alarm the host actually set. A `rejected` proposal never ran.

`first_aim`, `first_next`, `first_method` and `first_action` point to the first occurrence of that value within the window. Text must match exactly. An action must match in every field. A blank indicates no value. `clear` retires a method. `page_hashes` lists SHA-256 digests in result order. Each digest covers one full record with its ID, title, link and snippet, serialized as compact UTF-8 JSON with sorted keys and unescaped non-ASCII characters.

For `web`, `offered_from` gives the previous search step whose results were offered as read actions. `replay_from` refers to the same history and times replayed with [later code](https://github.com/Oklahomawhore/AgentYou/tree/66e9dd61e4baaf98f20ac726ae3236b5e17263dc). Neither field counts the daily feed itself.

`purpose_step` identifies the source of the active aim and note in the request. `aim_matches_note` is `yes` when the recorded aim exactly matches the incoming note, `no` when they differ and blank when either is missing. `method_step` identifies the step that supplied the active method. In `web`, step 23 repeated the wording from step 22. Step 24 saw the copy from step 23, even though the first use was step 22. `last_find_copies` counts the previous lookup phrase in the last action and matching lookup fields among the 16 recent summaries. Blanks mean the field was absent.

Run `python3 -m unittest discover -s scripts -p test_first_day.py` from the repository root to check the times, counts and ordering. The table omits raw model inputs and search snippets. It lets readers recount the decisions without reconstructing the omitted material.

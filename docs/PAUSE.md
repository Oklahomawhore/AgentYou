# 它还想再搜一次，为什么停了？

[English](#english) · [两次真实判断和 44 次离线重放](pause.csv) · [运行方法](TRY.md#local-system-one)

12 月 23 日凌晨一点二十五分，知微又搜了一次“2018 年巽他海峡海啸”。还是那四条。它在“下次做什么”那一栏只写了一个词，`search`。它打算半小时后接着搜。

一点五十五分，它准时醒了。**这次没搜。**

## 这七次，谁做了决定？

我们启动了 [0.6.6](https://github.com/Oklahomawhore/AgentYou/releases/tag/v0.6.6)，接上两个本机模型，允许读取英文维基百科。日记是空的，没人指定研究海啸。第一眼看见的六个标题里，海啸排第五。在程序按标题排序的可读列表里，它排第一。

以下是同一个进程的前七步，用的是北京时间。第 1 步是 12 月 22 日，零点后是 23 日。时钟没有加速。

| 步 | 醒来 | 第一个模型的选择 | 第二个模型做了什么 | 下次间隔由谁定 |
| --- | --- | --- | --- | --- |
| 1 | 23:00:14 | 换方向 | 搜海啸，拿到四条结果 | 第二个模型，15 分钟 |
| 2 | 23:15:14 | 没有运行 | 没有运行 | 程序，1 小时 |
| 3 | 00:15:14 | 没有运行 | 没有运行 | 程序，1 小时 |
| 4 | 01:15:14 | 换方向 | 又搜海啸，同样四条 | 第二个模型，5 分钟 |
| 5 | 01:20:14 | 换方向 | 又搜一次，结果没变 | 第二个模型，5 分钟 |
| 6 | 01:25:14 | 换方向 | 又搜一次，结果没变 | 第二个模型，30 分钟 |
| 7 | 01:55:14 | 休息 | 没有运行 | 程序，6 小时 |

第 2、3 步，测试机的可用内存低于我们给实验设的门槛。本机测试服务在加载第一个模型前就返回了 HTTP 503。**这两次是故障。** 第 7 步才是模型选了休息。

四次搜索用的是同一句 `2018 Sunda Strait tsunami`。四次都返回了[海啸](https://en.wikipedia.org/?curid=59466638)、[巽他海峡](https://en.wikipedia.org/?curid=177179)、[乐队 Seventeen](https://en.wikipedia.org/?curid=58907002) 和[另一条海啸风险条目](https://en.wikipedia.org/?curid=65263449)。编号、标题、链接、摘要和顺序都相同。**它一篇也没打开。** 第 5、6 步，两个模型都看到了结果重复的标记。

第一个模型选“换方向”时，第二个模型仍能重复上次的动作。选“休息”时，程序直接跳过第二个模型。它们各自能决定什么，可以从这七步里看出来。

## 如果只等了五分钟呢？

我们取出第 7 步发给第一个模型的那份记录，在本机重新算了一遍。然后只改两个数字。把“约好等 30 分钟，实际过了 1,800 秒”换成“约好等 5 分钟，实际过了 300 秒”。现在几点、列表是什么时候看的、之前做了什么，都留在原处。

| 第 7 步的输入 | 换方向 | 休息 | 继续 | 最高分 |
| --- | ---: | ---: | ---: | --- |
| 实际等了 30 分钟 | 0.3832 | 0.3993 | 0.2175 | 休息 |
| 假设只等了 5 分钟 | 0.3960 | 0.3799 | 0.2241 | 换方向 |

这能说明**等待时长会影响这一次判断**。重放只跑了第一个模型，没让第二个模型接着做。它接下来会不会真换个问题，仍然不知道。

## English

### Its plan was to search again. Why did it stop?

At 17:25 UTC AgentYou searched Wikipedia for the 2018 Sunda Strait tsunami. The same four results came back. Under `next` it wrote one word, `search`. It chose to return in half an hour.

At 17:55 it woke on time. **There was no fifth search.**

We started [0.6.6](https://github.com/Oklahomawhore/AgentYou/releases/tag/v0.6.6) with two local models, an empty journal and access to English Wikipedia. Nobody assigned a topic. The tsunami was fifth among six links on the feed and first in the alphabetized list of pages it could open.

These are the first seven turns of one running process on December 22, 2026, UTC. We used the real clock.

| Step | Start | First model | Second model | Who set the delay |
| --- | --- | --- | --- | --- |
| 1 | 15:00:14 | Change | Searched for the tsunami, four results | Second model, 15 min |
| 2 | 15:15:14 | Did not run | Did not run | Program, 1 hour |
| 3 | 16:15:14 | Did not run | Did not run | Program, 1 hour |
| 4 | 17:15:14 | Change | Same search, same four results | Second model, 5 min |
| 5 | 17:20:14 | Change | Same search, same four results | Second model, 5 min |
| 6 | 17:25:14 | Change | Same search, same four results | Second model, 30 min |
| 7 | 17:55:14 | Rest | Did not run | Program, 6 hours |

At steps 2 and 3 our local test relay returned HTTP 503 before loading the first model because available memory was below its threshold. **Both were failures.** At step 7 the first model chose to rest.

The four searches used the exact query `2018 Sunda Strait tsunami`. The same page IDs, titles, links and snippets came back in the same order. **It never opened an article.** Both models saw a repeat marker at steps 5 and 6. Choosing `change` still let the second model repeat an action. Choosing `rest` skipped the second call altogether.

### What if it had waited five minutes?

We replayed step 7 locally. We changed only the requested delay and elapsed seconds, keeping the current time, feed age and journal fixed.

| Input to the first model | Change | Rest | Continue | Highest score |
| --- | ---: | ---: | ---: | --- |
| Observed, 30 minutes and 1,800 seconds | 0.3832 | 0.3993 | 0.2175 | Rest |
| Hypothetical, 5 minutes and 300 seconds | 0.3960 | 0.3799 | 0.2241 | Change |

The wait affected this choice. We ran only the first model in replay. We don't know what the second would have done.

## 怎样核对 / Checking the result

[七次记录 / Seven wakes](pause.json) · [原始分数 / Scores](pause.csv) · [核对程序 / Test](../scripts/test_pause.py) · [模型配置 / Setup](TRY.md#local-system-one)

两个真实输入只有五处不同。我们先把三项时间信息一起换，再分开换。下表里每行都固定另外四项，只替换其中一项。每项有 16 对可以比较。

The two live inputs differed in five places. First we varied the three time fields together, then separately. Each row below compares 16 pairs with the other four fields held fixed.

| 替换哪一项 / Field changed | 第 6 步 / Step 6 | 第 7 步 / Step 7 | 改变选择 / Choices that changed |
| --- | --- | --- | ---: |
| 约定和实际等待时间 / Requested and elapsed | 5 min, 300 s | 30 min, 1,800 s | 9 |
| 留下的做法 / Method | 无 / absent | `research`, from step 5 | 7 |
| 最近四步 / Recent steps | 5, 4, 3, 2 | 6, 5, 4, 3 | 1 |
| 当时时刻 / Clock, UTC | 17:25:14 | 17:55:14 | 1 |
| 首页缓存时长 / Age of the feed | 8,700 s | 10,500 s | 1 |

[表格](pause.csv)里，`live` 是实际运行。取当时第 6、7 步的字段，先做 8 种组合和 2 次复测（`grouped`），再做 32 种组合和 2 次复测（`split`）。相同输入的三项分数每次都相同。这些组合来自同一段经历。混合出来的时间和记忆可能从未一起出现过。它们没有写入日记。

In the [CSV](pause.csv), `live` contains the two recorded decisions. The `grouped` series has eight combinations plus two repeats. The follow-up `split` series has 32 combinations plus two repeats. In each series the final two rows repeat the inputs from steps 6 and 7 in that order. All shared inputs gave identical scores. The rows reuse one episode. Mixed histories can be inconsistent. No replay changed the journal.

本机用的是独立的 Jev-Style 模型。重放时关掉了 MLX 的空闲内存缓存。原始进程用的是默认缓存设置。

The first model was a local Jev-Style build, independent of hosted Jev. The live process used the model’s default cache settings. We disabled MLX’s free buffer cache for the replays.

Apple silicon · Jev-Style 0.8B Decision v3, MLX 8-bit · Qwen2.5 1.5B Instruct Q4_K_M, Ollama 0.40.25 · [程序源码 / Source](https://github.com/Oklahomawhore/AgentYou/tree/3c590aa2d337b88414d320d01bd0057407c475bd)

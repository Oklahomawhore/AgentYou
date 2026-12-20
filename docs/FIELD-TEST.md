# 运行记录

[English](#english)

## 从同一段记忆出发，过一晚会怎样？

北京时间 12 月 20 日 00:36:54，我们用本机 Qwen3 和一份空记录启动程序，允许它读英文维基百科。它搜了一次，给自己定了一小时后的闹钟。4 分 22 秒后，我们用 `--fork-from` 把已经写完的一步复制给另一个进程。我们没有给任何一方安排接下来要做的事。

| 北京时间 | 原进程 | 分身 |
| --- | --- | --- |
| 00:41 到 01:41 | 到点又搜了一次，得到四个结果。 | 刚分出来就读了[一篇地震条目的导言](https://en.wikipedia.org/w/index.php?oldid=1392378256)，一小时后又去搜。 |
| 02:36 到 02:41 | 调出了第 1 步的搜索结果。 | 调出了第 2 步读过的导言。 |
| 03:41 到 06:36 | 换过搜索词，两次都没搜到。 | 搜了四次。第二次超时，一小时后再搜得到了两个结果。 |
| 08:00，UTC 换日 | 又搜了一次，连续第三次没有结果。 | 重复了上一次搜索，得到同一条结果，连摘要也一样。 |

两个进程都在真实时钟下运行。原进程一共走了 6 步。分身继承第 1 步后又走了 8 步。分身用 `--once` 跑完自己的第一步，再从同一目录继续。我们在换日后停掉了实验。两条轨迹合计 14 次独立决策。没有一次因网页修订提前醒来。

[两份记录的时间、动作和结果](overnight.json)保留了旧程序的标签。它把零条结果也记成了 `found`，虽然列表里一项也没有。现在，没搜到会记成 `no_matches`，网络出错会记成 `failed`。连续两次搜到的列表完全相同时，程序会指出上一次的步数。测试确认了模型能看到这些区别。它下回会不会换个办法，还要再观察。

同一份文件也列出了一份独立的旧版记录。那一次第 1 步失败，后来又走了 8 步。下文的 Qwen3 短实验使用加速时钟。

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

### One shared memory, seven hours apart

At 16:36:54 UTC on 19 December we started local Qwen3 with a blank journal and access to English Wikipedia. It made one search and chose to return in an hour. Four minutes and 22 seconds later we copied that single completed step with `--fork-from`. We gave neither process a task.

| UTC | Original | Fork |
| --- | --- | --- |
| 16:41 to 17:41 | Searched again at its alarm. Four results. | Immediately read [an introduction about an earthquake](https://en.wikipedia.org/w/index.php?oldid=1392378256) and searched an hour later. |
| 18:36 to 18:41 | Recalled its search from step 1. | Recalled its read from step 2. |
| 19:41 to 22:36 | Tried two queries. Both returned empty lists. | Made four searches. The second timed out. An hour later it got two results. |
| 00:00 on 20 December | Tried a third query and got another empty list. | Repeated its last query. It got the same single result, including the snippet. |

We used the system clock. The original made six decisions. The fork inherited the first and made eight more, for 14 distinct decisions in all. We ran the fork’s first decision with `--once` and resumed it from the same directory. We stopped both after midnight. No article edit triggered a wake.

[Times, actions and results](overnight.json) retain the original `found` label even for an empty list. Today an empty search produces `no_matches`. A timeout produces `failed`. Identical consecutive nonempty lists point back to the previous step. Tests check the feedback sent to the models. We have yet to see whether this changes their choices.

The JSON also includes a separate, earlier build that failed at its first step and ran eight more. The first entry hash excludes the newline. Full journal hashes include a newline per entry. Query hashes use UTF-8. Result hashes use the ordered list of visible results as compact UTF-8 JSON with sorted object keys. The shorter Qwen3 experiments below used an accelerated clock.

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

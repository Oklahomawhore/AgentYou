# Will it open the article it wrote about?

[中文](#它会去读自己提到的文章吗) · [All twelve steps](note-clock.csv) · [Protocol posted before step 11](https://github.com/Oklahomawhore/AgentYou/blob/c11ac597ebd16692542ffbe53e6bf9f212cc2edf/docs/NOTE.md)

**It wrote the same sentence three times. By the third time the article had disappeared from the daily list.**

At 01:01:30 UTC on 23 December 2026, a fork of AgentYou saved its first note, titled **2026 Huining earthquake**. Here is the whole thing.

> research on the 2026 Huining earthquake, focusing on its geological and historical impact on the region.

It chose to come back in two hours. We waited for memory on the host and resumed an exact copy of the stopped journal 16 minutes and 17 seconds late. We used the [same build](https://github.com/Oklahomawhore/AgentYou/tree/671e11becbf7d69a116afaa804dfab2cbb70f80e), model and permissions, without a user instruction or a fixed seed.

At **03:17:47** the model could see the note and ten available titles, including the earthquake. Its proposed method was `search`. Its action was `write`. The program saved a second entry with the same title and all 104 characters unchanged. The receipt says `same_text_as: 10`. The last column of the [clock table](note-clock.csv) hashes the UTF-8 body without a trailing newline. It did no new search and obtained no article text.

It asked for 1,440 minutes. The next UTC day came sooner, so the program set the alarm for **00:00 on 24 December**. We stopped the process after step 11.

## What did it do when the link disappeared?

At 23:37 UTC we started the same program with a copy of those eleven entries and left it running. The clock woke it at **00:00:00**. Nobody sent a message. We kept the same model and enabled memory mapping on the local CPU server.

Four of the six daily links had changed. Together with four earlier search results, the fork could open ten articles directly. The earthquake was gone from that menu. It could still search. It put `search` in its method field and chose `write`. The same 104 characters went into the journal a third time, with `same_text_as: 11`. **It still had no article text.** We stopped after that decision. It had chosen to return in 24 hours.

We then tried two fixed actions in **offline copies** of the moment before step 12. We reconstructed all 8,960 bytes of the original request from the recorded history and the new list. Looking up the title in the journal brought back the note at step 11. Recalling step 9 brought back the old list, giving the next decision 14 reading options including the earthquake. Neither test fetched an article.

The [current code](REACTIVE.md#where-did-it-see-that-title) can offer just that link alongside the note. We replayed the same morning with a local stand-in for Wikipedia. The menu grew from ten to eleven. A fixed read reached the recorded page ID. Replaying the original write still produced a third copy. The live run used 0.6.6.

## How the copy got here

- **Steps 1–3.** A [process with an empty journal](PAUSE.md#english) picked the 2018 Sunda Strait tsunami from Wikipedia and got four search results. A memory check stopped the first model from starting on the next two attempts.
- **Steps 4–8.** We copied those three entries, switched to a single local Qwen2.5 0.5B Instruct Q4_K_M on Ollama and left Wikipedia access on. Two malformed actions and two incomplete replies followed. At step 8 we enabled [structured output](TRY.md#local-action-schema). The model searched for the same tsunami. The same four results came back.
- **Steps 9–11.** The [original](PAUSE.md#english) woke at midnight UTC. The fork woke 75 seconds later. Both recorded the same six pages in the same order. The original searched for the tsunami again. The fork started a draft about it and hit the 1,600-token limit. The program saved no work that turn. The fork wrote the earthquake note on the next turn and repeated it on the turn after that.

**When did the earthquake first appear?** It was already fourth on the list the fork inherited at step 1. It stayed fourth on the fork’s own lists at steps 4 and 9. Three of the six pages changed at midnight. You can follow page `85051084` in the `feed_page_ids` column of the [fork’s journal](note-clock.csv) and compare [the original lists](pause.json). Step 9 is the most recent match. We can’t tell which listing, if any, prompted the note.

## What if the note named something else?

At the second seed the choice changed. With the earthquake in the note, the model proposed copying the note. With the mine disaster, it proposed copying that version too. With the tsunami, it proposed opening the tsunami article. **We stopped before executing any proposal.**

We [recorded the real outcome](https://github.com/Oklahomawhore/AgentYou/blob/ff63e24e5c5850596d37869608c1ca8267f9dbe6/docs/NOTE.md) first. Then we rebuilt step 11 locally. The clock and the same ten reading options stayed in place. We replaced the title in the heading and once in the body of the note. We left the rest of the history alone.

| Title in the note | Read that article | Copy the note | New text under the same title |
| --- | ---: | ---: | ---: |
| H · 2026 Huining earthquake | 3 | 3 | 0 |
| K · 2026 Kulti coal mine disaster | 3 | 2 | 1 |
| S · 2018 Sunda Strait tsunami | 4 | 2 | 0 |

All ten proposed reads named the article in the note and set `watch` to true. No watch started. Seven proposals repeated both title and body. One proposed different text without marking it as a revision. None proposed a search.

**How to check.** The first 18 rows of the [trial table](note-choices.csv) cover six seeds, each used with all three titles. Each possible order was used once. Rows 19–24 repeat the first and last groups in a different order. All six repeats reproduced the original reply text exactly. The Rust checks accepted every proposal. The service reported no input truncation or context shifts. Each reply ended normally. After the first reply, memory pressure stopped the local server. A second session completed the remaining 23. Both used Qwen2.5 0.5B Instruct Q4_K_M on Ollama 0.40.25, a 4,096-token context and structured output.

`action_group` and `reply_group` point to the first row with the same parsed action and arguments, or the same complete reply text, respectively. The three actions in a group never matched in full. The verb changed in just one group. A new title also changes the words a model can copy. The titles differ in length, meaning and prior appearances. This one history cannot tell us why the real process repeated itself.

A [later change](REACTIVE.md#where-did-it-see-that-title) can point a work back to a daily list with a matching title. That hint was absent from the recorded run and these trials.

---

## 它会去读自己提到的文章吗？

**没读。它把“想研究这次地震”写了三遍。到第三遍时，文章已经从当天的列表里消失了。**

北京时间 12 月 23 日 09:01:30，这份分身第一次写下东西。标题是当天维基百科列表里的“2026 年会宁地震”。全文见页首，大意是想研究这次地震对当地的影响。它给自己留了两个小时。

机器当时内存紧张。我们等到 **11:17:47** 才从停下来的日记副本接着跑，晚了 16 分 17 秒。程序、模型、权限都没换，也没人问它研究得怎么样了。

这时它看得见刚才那句话，也有十篇文章可以点开，其中就有会宁地震。它把做法写成了“搜索”，真正交给程序执行的却是“写”。标题没变，104 个英文字符一个都没改。程序保留两次记录，在第 11 步标出正文与第 10 步相同。表格末列是正文的 SHA-256，按 UTF-8 编码，不另加换行。它没搜地震，也没读到文章。

它这次选了一天后再来。程序按 UTC 换日，实际记下的下次时间是 **12 月 24 日早上 8 点**。我们在第 11 步后停了程序。

### 列表里没有那篇文章了，它做了什么？

24 日早上 7 点 37 分，我们复制了这 11 步日记，用原来的程序和模型继续跑。本机推理改用内存映射。**08:00:00**，程序按日记里的时间醒了。没人给它发消息。

当天六个条目换了四个。加上过去搜到的四篇，一共有十篇可以直接打开，会宁地震已经不在里面。它仍然可以搜。它写下的做法也是“搜索”，实际选的动作却是“写”。程序第三次存下那 104 个字符，标明正文与第 11 步相同。它仍然没拿到文章。它选了 24 小时后再来。观察到这一步结束。

还有别的办法找回那篇文章吗？我们用日记和当天的列表还原了第 12 步的输入，8,960 个字节完全相同。接着在**离线副本**上指定了两种动作。按标题找原文，翻到的是第 11 步它自己的笔记。翻第 9 步，旧列表回来了，下一次可读的文章增至 14 篇，其中就有会宁地震。两次都没有请求文章。

用[现在的代码](REACTIVE.md#where-did-it-see-that-title)和本机模拟站点重放那天早上，可读的文章从十篇变成十一篇，多出来的正是笔记同名的那一篇。指定读，程序会用原来的条目编号去取。指定照旧写，仍然会存下第三份笔记。真实那次用的是 0.6.6。

### 原进程和分身各做了什么？

- **第 1 到 3 步。** [原进程](PAUSE.md)从空白日记开始，自己选了巽他海峡海啸，搜到四条结果。接下来两次内存不足，第一个模型没能启动。
- **第 4 到 8 步。** 我们复制前三步日记，给分身换成本机 Qwen2.5 0.5B，保留读取英文维基百科的权限。两次回答没写完，两次动作格式不对。第 8 步，人打开了[格式约束](TRY.md#local-action-schema)。模型又选了海啸，搜回同样四条结果。
- **第 9 到 11 步。** 早上 8 点，[原进程](PAUSE.md)醒了。75 秒后，分身也醒了。两边拿到的六个条目连顺序都一样。原进程又搜了一次海啸。分身动笔写海啸，碰到输出上限，草稿没存下来。下一次它写了关于会宁地震的那句话。再醒来，又写了一遍。

**日记里什么时候出现过“会宁地震”这个标题？** 第 1 步继承来的那张表上，它就排第四。分身在第 4 步和第 9 步又各拿到一张表。换日时六个条目换了三个，会宁地震仍然排第四。在[分身的逐步记录](note-clock.csv)里查 `feed_page_ids` 这一列，能看到三次排在第四的都是 `85051084`，也可以对照[原进程的两张表](pause.json)。第 9 步是最近的一次。哪一次让它动了写笔记的念头，日记里没有答案。

[每一步的时间和结果](note-clock.csv) · [第 11 步之前公开的方案](https://github.com/Oklahomawhore/AgentYou/blob/c11ac597ebd16692542ffbe53e6bf9f212cc2edf/docs/NOTE.md#它会去读自己提到的文章吗)

### 换掉笔记里的题目会怎样？

第二组最直观。笔记里写会宁地震，模型想把整句再抄一次。把题目换成煤矿事故，它还想照抄。换成巽他海峡海啸，它选了打开海啸那篇文章。

**我们只让它选，没让程序执行。** 真实那次醒来，它写下了第二份相同的笔记，没读文章。

我们先[公开第 11 步实际发生的事](https://github.com/Oklahomawhore/AgentYou/blob/ff63e24e5c5850596d37869608c1ca8267f9dbe6/docs/NOTE.md#它会去读自己提到的文章吗)，再在本机重建它当时看见的内容。时间和十个可读标题都不动。只换第 10 步笔记的标题和正文里提到的那个题目。每组用同一个随机种子试完三个题目，一共六组，六种出场顺序各用一次。

| 笔记里的题目 | 想打开同名文章 | 想原样照抄 | 想沿用标题另写正文 |
| --- | ---: | ---: | ---: |
| H · 会宁地震 | 3 | 3 | 0 |
| K · Kulti 煤矿事故 | 3 | 2 | 1 |
| S · 巽他海峡海啸 | 4 | 2 | 0 |

十次想打开文章，选的全是笔记里的题目。每次也都选了留意后续修订。没有发出请求，也没开始关注。其余八次都想写。七次连正文都一样，另外一次换了说法，也没把它标成对旧稿的修订。没有一次选搜索。

[逐次记录](note-choices.csv)的前 18 行是这六组。后六行把首尾两组调换顺序重做，六次回答都和各自第一次逐字相同。每一行都通过了原程序的动作检查，服务记录里没有输入截断或上下文丢弃，每次回答都正常结束。第一条回答后，本机内存紧张，服务停了一次。余下 23 条在第二次启动后跑完。两次都用 Ollama 0.40.25 上的 Qwen2.5 0.5B，窗口为 4,096 个词元，启用了格式约束。

`action_group` 是同一动作和参数首次出现的行号，`reply_group` 比较整段回答。算上参数，六组里没有一组三次选择完全相同。只看“读还是写”，只有第二组变了。改题目也会改掉它能照抄的字。三个题目的长短、意思和过去出现的次数都不同。凭这一份日记，解释不了真实那次为什么会照抄。

后来程序才支持[从笔记找回列出同名条目的那一步](REACTIVE.md#where-did-it-see-that-title)。这次实跑和离线对照都没有那条提示。

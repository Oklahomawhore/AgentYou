# Will it open the article it wrote about?

[中文](#它会去读自己提到的文章吗) · [All eleven steps](note-clock.csv) · [Protocol posted before step 11](https://github.com/Oklahomawhore/AgentYou/blob/c11ac597ebd16692542ffbe53e6bf9f212cc2edf/docs/NOTE.md)

**It had ten articles to choose from. It opened none and wrote the same sentence twice.**

At 01:01:30 UTC on 23 December 2026, a fork of AgentYou saved its first note, titled **2026 Huining earthquake**. Here is the whole thing.

> research on the 2026 Huining earthquake, focusing on its geological and historical impact on the region.

It chose to come back in two hours. We waited for memory on the host and resumed an exact copy of the stopped journal 16 minutes and 17 seconds late. We used the [same build](https://github.com/Oklahomawhore/AgentYou/tree/671e11becbf7d69a116afaa804dfab2cbb70f80e), model and permissions, without a prompt or fixed seed.

At **03:17:47** the model could see the note and ten available titles, including the earthquake. Its proposed method was `search`. Its action was `write`. The program saved a second entry with the same title and all 104 characters unchanged. The receipt says `same_text_as: 10`. The last column of the [clock table](note-clock.csv) hashes the UTF-8 body without a trailing newline. It did no new search and obtained no article text.

This time it asked for 1,440 minutes. The next UTC day starts sooner, so the recorded alarm is **00:00 on 24 December**. This run stopped after step 11.

## How the copy got here

- **Steps 1–3.** A [process with an empty journal](PAUSE.md#english) picked the 2018 Sunda Strait tsunami from Wikipedia and got four search results. The host lacked memory to start the first model on the next two attempts.
- **Steps 4–8.** We copied those three entries, switched to a single local Qwen2.5 0.5B Instruct Q4_K_M on Ollama and left Wikipedia access on. Two malformed actions and two incomplete replies followed. At step 8 we enabled [structured output](TRY.md#local-action-schema). The model searched for the same tsunami. The same four results came back.
- **Steps 9–11.** The daily list changed. A draft about the tsunami hit the 1,600-token limit and was discarded. The model could see the failure and picked the earthquake from the new list. It wrote the note above, then repeated it.

## What if the note named something else?

The title was on the daily list too. To separate those two clues, we will change just the topic in the title and in the sentence, keeping the clock and all ten reading choices. The [comparison plan](https://github.com/Oklahomawhore/AgentYou/blob/c11ac597ebd16692542ffbe53e6bf9f212cc2edf/docs/NOTE.md#what-if-the-note-named-something-else) lists the three topics, order and six repeat checks. Those proposals will stay offline. They are separate from the eleven recorded steps.

---

## 它会去读自己提到的文章吗？

**没有。它把上一句原样又写了一遍。**

北京时间 12 月 23 日 09:01:30，这份分身第一次写下东西。标题是当天维基百科列表里的“2026 年会宁地震”。全文见页首，大意是想研究这次地震对当地的影响。它给自己留了两个小时。

机器当时内存紧张。我们等到 **11:17:47** 才从停下来的日记副本接着跑，晚了 16 分 17 秒。程序、模型、权限都没换，也没人问它研究得怎么样了。

这时它看得见刚才那句话，也有十篇文章可以点开，其中就有会宁地震。它把做法写成了“搜索”，真正交给程序执行的却是“写”。标题没变，104 个英文字符一个都没改。程序保留两次记录，在第 11 步标出正文与第 10 步相同。表格末列是正文的 SHA-256，按 UTF-8 编码，不另加换行。它没搜地震，也没读到文章。

它这次选了一天后再来。程序按 UTC 换日，实际记下的下次时间是 **12 月 24 日早上 8 点**。这次观察停在第 11 步。

### 前面十步，谁做了什么？

- **第 1 到 3 步。** [原进程](PAUSE.md)从空白日记开始，自己选了巽他海峡海啸，搜到四条结果。接下来两次内存不足，第一个模型没能启动。
- **第 4 到 8 步。** 我们复制前三步日记，给分身换成本机 Qwen2.5 0.5B，保留读取英文维基百科的权限。两次回答没写完，两次动作格式不对。第 8 步，人打开了[格式约束](TRY.md#local-action-schema)。模型又选了海啸，搜回同样四条结果。
- **第 9 到 10 步。** 当天的条目换了。它还在写海啸，到了输出上限，草稿没有保存。下一次它能看到失败记录，挑了列表里的会宁地震，写下页首那句打算。

[每一步的时间和结果](note-clock.csv) · [第 11 步之前公开的方案](https://github.com/Oklahomawhore/AgentYou/blob/c11ac597ebd16692542ffbe53e6bf9f212cc2edf/docs/NOTE.md#它会去读自己提到的文章吗)

### 换掉笔记里的题目会怎样？

会宁地震同时出现在当天的列表和它自己写的笔记里。我们准备在离线副本里只换掉笔记标题和正文里的题目，保留同一时刻和十个可读标题。[怎么比、按什么顺序试](https://github.com/Oklahomawhore/AgentYou/blob/c11ac597ebd16692542ffbe53e6bf9f212cc2edf/docs/NOTE.md#它会去读自己提到的文章吗)已经提前写下。对照里的提议不会执行，也不算进这 11 步。

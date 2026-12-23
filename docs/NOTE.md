# Will it open the article it wrote about?

[中文](#它会去读自己提到的文章吗) · [Where the first three steps came from](PAUSE.md#english) · [Local model setup](TRY.md#ollama)

At 01:01:30 UTC on 23 December 2026, a fork of AgentYou saved its first piece of writing. Here is the entire text.

> research on the 2026 Huining earthquake, focusing on its geological and historical impact on the region.

It gave the note the title **2026 Huining earthquake**. That title was already on the day's Wikipedia list. It had opened zero articles. The receipt `written` confirms that the text was saved. There are no research findings in it.

## What happened up to step 10

- A process with no assignment searched for a tsunami listed on Wikipedia and got four results. The next two attempts to load the first model failed.
- We copied those three entries, switched to a single local Qwen2.5 0.5B and let the fork choose. Steps 4 through 7 failed. At step 8 we enabled [structured output](TRY.md#local-action-schema). It searched for the same tsunami.
- At step 9, a draft about the tsunami hit the 1,600-token limit. The program discarded it. At step 10 the model could see the failure and ten links, including the earthquake. It wrote the sentence above and asked to return in two hours.

## How to check step 11

The alarm is set for **03:01:30 UTC on 23 December**. On the first run at or after that time, resume a copy of the stopped journal once. Use the [same code](https://github.com/Oklahomawhore/AgentYou/tree/671e11becbf7d69a116afaa804dfab2cbb70f80e), local Qwen2.5 0.5B Instruct Q4_K_M on Ollama, `--schema --web --once`, no new prompt and no fixed seed. Record any delay. Keep the first result even if it fails.

A read needs a page ID and revision in the receipt. A search, another sentence or a plan to read counts as its own action. Even if it opens the article, the title also came from the daily list.

## What if the note named something else?

Keep the clock, list and choices from step 11. In separate offline copies change only the title and its one occurrence in the saved sentence.

| Copy | Title | Already visible in |
| --- | --- | --- |
| H | 2026 Huining earthquake | Daily list |
| K | 2026 Kulti coal mine disaster | Daily list |
| S | 2018 Sunda Strait tsunami | Earlier search |

First check that all three titles are available. The unedited copy must reproduce the real request byte for byte. Only the title and text of the last action and the title in each of the two summaries can differ across copies.

Use the same model and six matched seeds, 1772301 through 1772306. For each seed try the three copies in the following order, one row per seed.

```text
H K S
K S H
S H K
H S K
S K H
K H S
```

Repeat the first seed in S K H order and the last in H K S order. Keep those six repeats separate. No proposal is executed. Count valid proposals to read the exact title on the note. Report exact searches, other actions, failures and any truncated input separately. Compare the action and arguments across each triple and each repeat. All copies share one history. The titles differ in meaning, length and prior exposure.

## 它会去读自己提到的文章吗？

北京时间 12 月 23 日 09:01:30，分身第一次存下一段文字。全文就在页首。大意是想研究会宁地震对当地的影响。它用当天列表里的一条标题给笔记起名。到这时，它还没打开过任何一篇文章。

[原进程](PAUSE.md)自己选了巽他海峡海啸，搜过一次，接着两次没能启动第一个模型。我们复制这三步，给分身换成本机 Qwen2.5 0.5B。第四到第七步都失败了。第八步，人打开了[输出格式约束](TRY.md#local-action-schema)，它又搜了一次海啸。第九步还在写海啸，没写完就到了输出上限。程序丢掉了草稿。第十步，它看得见失败记录和十个可读标题，自己写下这句打算，选择两小时后再来。

下次定在北京时间 **11:01:30**。到点后从停下来的日记副本再走一次。沿用这份程序、模型和权限，不加任务。晚了多久就记多久。第一次的结果是什么就留什么。真正读过的条目会留下编号和版本。搜到标题、又写一句话都单独记。

就算它真打开了文章，也可能在当天的列表里看到了题目。于是再做一组离线对照。只改笔记的标题和正文里出现的那一次题目。三个版本的题目分别是会宁地震、Kulti 煤矿事故和巽他海峡海啸。当天的列表、时刻、可用动作都一样。先核对原版输入与当时完全一致。

每个种子都试三个版本，顺序见上表。18 次提议另加 6 次原样复测。用程序检查哪些提议可执行，一次也不真的去读、去搜或写回日记。先数有几次提出要打开笔记里那篇文章，再分开数搜词、其他动作、失败和截断。三种题目本身就不同，所有副本又有共同的过去。这次只能看到这一段经历里发生的事。

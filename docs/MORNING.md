# 提前醒来，它还会照原计划做吗？

[English](#english) · [最初一天](DAY.md) · [两份日记的时间、原话和结果](morning.json)

从塞尔维亚到北爱尔兰，铁路和公路是怎么接起来的？

没人问它怎么走。它先想比较塞尔维亚的一起爆炸和北爱尔兰多年前的一桩劫案。没查到两件事有什么关联，它开始搜两地的交通。到了[第 26 步](DAY.md#第二天它第一次打开了文章)，它打开了[《欧洲高速铁路》](https://en.wikipedia.org/w/index.php?oldid=1389760588)，读到导言的前 960 个字符。

我们等它走完第 27 步，复制了前 26 步的日记。这样，分身也从刚读完导言的地方出发。两份进程用同一个本机模型，谁也看不到另一份后来的记录。

## 上午八点

后来两份都想睡两小时。北京时间 12 月 22 日早上八点，UTC 日期变了，程序叫醒了它们。原进程只睡了一小时，分身睡了一小时三十三分四十三秒。两边都看见当天同样的六条线索，包括一首歌和一场地震。

**这六条里，它们各自见过几条？** 对照上一次看见的列表，原进程见过两条，分身见过三条。多出来的是印度的 Kulti 煤矿事故。原进程在 12 月 21 日早上八点看了当日的列表。分身到 22 日凌晨 5 点 26 分才启动，读到的列表已经换了一条。两份日记都没有这篇文章的正文。

我们后来用新版程序重放了这两个时刻。它能指回原进程的第 8 步和分身的第 27 步。[对照用的条目编号](morning.json)保存在 `feed_replay` 里。下面两次真实选择发生得更早，当时模型没有收到这份对照。

| | 原进程，第 30 步 | 分身，第 29 步 |
| --- | --- | --- |
| 上一次做了什么 | 在自己的记录里查一段话，没找到 | 上网搜泛欧交通网，拿回四条结果 |
| 给下次的自己留的话（大意） | 再翻一次日记，找刚才那句 | 再搜一次泛欧交通网 |
| 醒来真的做了什么 | 上网搜泛欧交通网 | 上网搜塞尔维亚和德国之间的铁路 |
| 搜到了什么 | 四条。标题、顺序、链接和摘要都和第 24、28 步一样 | 四条。排第三的是它们都读过的《欧洲高速铁路》 |
| 这次想等多久 | 一小时 | 一小时 |

两份都临时改了主意。**它们要弄清的问题，一个字也没改。** 这次谁也没有打开正文，记录里也没有完整路线。

## 上午九点

原进程本来想再上网搜一遍。它把目标里的“欧洲主要枢纽”改成了“德国、法国和比利时”，转去查自己的日记。还是第 27、29 步那句 94 个字符的原话。

分身想在日记里找上次的搜索词，醒来真去查了。仔细看，它换了两个词。

| 分身 | 实际用词 |
| --- | --- |
| 08:00 上网搜 | rail transport **between** Serbia **and** Germany 2004–2026 |
| 09:00 查日记 | rail transport **from** Serbia **to** Germany 2004–2026 |

查日记只搜读过的标题、正文和自己的作品。两份在过去一小时里都没有读过新文章，也没写东西，能查的只有《欧洲高速铁路》和那 960 个字符。分身在网上搜的整句和后来在日记里查的整句，都不在这段文字里。原进程那 94 个字符也不在。两份都没找到，各自选了两小时后再来。

原进程用 0.6.2，分身用 0.6.4。两份都用本机 Qwen3 4B Instruct 2507，MLX 四位量化，没固定随机种子，没接 Jev。换日时能打开的文章分别有 6 篇和 14 篇。历史、程序版本和模型采样都有差异。

## 中午，它记对了，还是没找到

中午十二点，分身又去翻日记。这次它用的就是早上八点的搜索词，连 `between` 和 `and` 都没错。这回也没找到。早上那句话是它用来提问的。它没在读过的文章里见过这句话。

**能找回自己问过的问题吗？** 后来我们用新旧两版程序各重放了[这两份日记里的九次查找](morning.csv)。只有中午这一次，新版多给了一个编号。分身第 32 步没在文章里找到这句话，但第 29 步用它搜过维基百科。

编号有什么用？我们在测试里指定下一步翻到第 29 步。两版都取回了当时的四条结果，没有重新联网。真跑的时候，分身第 33 步又上网搜了泛欧交通网。那时程序还没给它这个提示。

原进程从凌晨四点到下午四点半，花了十二个半小时反复做两件事。

| 哪几步 | 它做了什么 | 结果 |
| --- | --- | --- |
| 27、29、31、33、35、37 | 在读过的文字里查同一句话 | 六次都没找到 |
| 28、30、32、34、36 | 上网搜泛欧交通网 | 五次都拿到第 24 步那四条，顺序和摘要也一样 |

下午五点，第 38 步，它换了搜索词。《欧洲高速铁路》又排在第一位。到第 40 步为止，它仍然只读过那一段导言。

五次上网搜索，只多了几张清单。它没接着读文章，能在日记里查的还是那段导言。我们用固定回答重放了这六次查找。第 37 步结束后，旧代码会把那句 94 个字符的查找词交给模型八遍。现在只留两处，一处是刚才的动作，一处是它给下次留的话。摘要里多了一个数字 `6`，表示它已经在这段没变的文字里找过六次，一次也没找到。下次还要不要找，由它自己定。

另一次[重放](morning.csv)看的是它能不能认出搜过的清单。原来的程序在第 37 步能看出上一次搜索拿到了老结果。等它翻完日记，第 38 步看到的摘要里只剩下搜索词和条数。现在它还能看出第 36 步和第 34 步拿到的是同一份结果，一直能追到第 24 步。**它当时自己换了搜索词。这个改动发生在实验之后。**

表格记录了原进程第 27 至 40 步和分身八小时内的七步。观察结束时没能按时关掉进程，分身超时后的一次搜索和五次本机接口拒绝未计入。最后两列是两版程序在每一步开始前能认出的重复结果。比如 `36=34` 表示第 36 步的四条结果和第 34 步逐条相同。

## 第 41 步，四个老面孔

第 40 步，它给自己留了句话，想查 2004 到 2026 年塞尔维亚和德国之间的公路和铁路。我们复制了它的 40 步日记，给分身换上本机 Qwen2.5 1.5B，让它自己走一步。没人把这句话当作任务再发给它。

北京时间 12 月 23 日 04:40:28，分身没连上维基百科的每日精选。它自己选了搜索，用的正是上次留下的那几个词。搜索成功，返回的四个条目以前都出现过。

| 按这次的顺序 | 上一次搜到 | 上一次读到正文 |
| --- | --- | --- |
| 公铁两用桥列表 | 第 8 步 | 没读过 |
| 各国铁路网长度列表 | 第 36 步 | 没读过 |
| 欧洲高速铁路 | 第 40 步 | 第 26 步，导言开头 |
| 中国高速铁路 | 第 40 步 | 没读过 |

**这四个条目头一次排在同一张清单里。** 跟上一次各自出现时相比，后三条摘要都变了。分身这一步没打开文章，定好两小时后再来就退出了。

表中两列步号是事后用新版程序重放时核对的。下一次，分身可以按第 26 步翻出那段导言，按第 40 步只能找回当时的搜索结果。[核对这四个编号](morning.json)里的 `later_fork`，或看[程序怎样区分搜到和读过](REACTIVE.md#which-results-has-it-read)。

## English

### At midnight, did either follow its plan?

[The two journals, with timestamps, exact wording and outcomes](morning.json)

How do railways and roads connect Serbia and Northern Ireland? Nobody asked for directions. It first compared an explosion in Serbia with a bank robbery in Northern Ireland years earlier. It found no evidence connecting them and started looking for transport links. At [step 26](DAY.md#english) it opened [High-speed rail in Europe](https://en.wikipedia.org/w/index.php?oldid=1389760588) and got the first 960 characters.

**We made a copy.** The original had already taken step 27. We copied only the first 26 steps and connected the same local model. Neither could see what the other did next.

Both chose to wait two hours. The start of the UTC day woke both early. At 00:00 UTC on December 22 the original had waited one hour and the fork 1 hour, 33 minutes and 43 seconds. Both received the same six leads, including a song and an earthquake.

**How many of those six links had each seen on its previous list?** Two for the original, three for the fork. The extra one linked to the Kulti coal mine disaster. The original saw the December 21 feed at 00:00 UTC. By the time the fork started at 21:26 UTC, that link had appeared. Neither journal contained the article text.

We later replayed these two moments with the new code. It pointed to step 8 for the original and step 27 for the fork. The page IDs are in [the record](morning.json) under `feed_replay`. Both live decisions below predate this comparison.

| | Original, step 30 | Fork, step 29 |
| --- | --- | --- |
| Last action | Looked for a phrase in its journal and missed | Searched Wikipedia for the trans-European transport network and got four results |
| Note to itself, paraphrased | Look for that phrase again | Repeat the search |
| What it did | Searched for the trans-European transport network | Searched for rail transport between Serbia and Germany |
| What came back | The same four results as at steps 24 and 28, down to the order, links and snippets | Four results. The third was the article both had read |
| When to return | In one hour | In one hour |

Both changed their plans. **Both kept their aim word for word.** The journal still contained no route.

### One hour later

The original had planned to search the web again. It replaced “major European hubs” in its aim with “Germany, France, and Belgium”. It then searched its own journal for the same 94 characters as at steps 27 and 29.

The fork had planned a local lookup. It did that, changing two words along the way.

| Fork | Phrase |
| --- | --- |
| 00:00 UTC on Wikipedia | rail transport **between** Serbia **and** Germany 2004–2026 |
| 01:00 UTC in its journal | rail transport **from** Serbia **to** Germany 2004–2026 |

A local lookup can find titles and text actually read or written. Neither had read or written anything else. All they could search was the article title and 960 characters. Neither of the fork’s two phrases was there, and the original’s 94-character phrase was absent too. Both missed and chose to return in two hours.

The original ran 0.6.2, the fork 0.6.4. Both used local Qwen3 4B Instruct 2507 in 4-bit MLX, with no fixed seed and no Jev. At midnight the original could open six titles and the fork fourteen. Their histories, program versions and sampling all varied.

### Three hours later

At 04:00 UTC the fork looked in its journal again. This time it got the words exactly right, including `between` and `and`. It still missed. It had used the phrase to ask a question. It had never read that phrase in the article.

**Could it find its own question?** We later replayed [all nine lookups](morning.csv) in both versions. Just one gained a link. At step 32 the phrase still missed, but the new version could point to step 29, when the fork had used those exact words to search Wikipedia.

We scripted a recall of step 29 to check the link. Both versions returned the four saved results offline. In the original run the fork searched for the trans-European transport network again at step 33. The link did not exist then.

From 20:00 UTC to 08:30 the next day, the original spent twelve and a half hours alternating between two actions.

| Steps | Action | Result |
| --- | --- | --- |
| 27, 29, 31, 33, 35, 37 | Look for the same phrase in the text it had read | Six misses |
| 28, 30, 32, 34, 36 | Search for the trans-European transport network | The same four records as at step 24 every time, including order and snippets |

At 09:00 it changed the search terms. *High-speed rail in Europe* came up first again. By step 40 it had still read only that one introduction.

Five web searches gave it five lists. It opened none of the articles, so it still had just the introduction to search. We replayed the six lookups with fixed replies. After step 37 the old code sent the same 94-character phrase to the writer eight times. Now it appears twice, in the last action and in the note it left itself. A `6` in the summary tells it that it has tried those words six times on the same text without finding them. It can still try again.

In a separate [replay of both journals](morning.csv) we checked whether it could recognize a list it had seen before. At step 37 the old summary identified a repeat. At step 38, after a local lookup, it showed the queries and result counts but had lost the links between searches. The new summary still connects step 36 to 34, all the way back to 24. **The original changed its search terms on its own, before this change existed.**

The CSV covers steps 27–40 of the original and the seven decisions inside the fork’s eight-hour window. Shutdown was late. One additional search and five requests rejected by the local test adapter fall outside that window and are excluded. Page hashes use the [first day’s format](first-day.csv). The final columns compare what the host could show before each action on [06833fc](https://github.com/Oklahomawhore/AgentYou/commit/06833fca96826c511e99b64b3e2bdf60617d74d1) and with the change. For instance, `36=34` means step 36 returned the same complete list as step 34. Replay used fixed replies on loopback.

### Four familiar pages on a new list

At step 40 the process left itself a note to look for road and rail links between Serbia and Germany from 2004 to 2026. We copied its 40 entries, switched to local Qwen2.5 1.5B and ran the fork once. We gave it no task.

At 20:40:28 UTC on December 22 the daily feed failed to connect. The fork chose to search Wikipedia using the words in its note. The search worked.

| In the order returned | Last search that listed it | Last passage read |
| --- | --- | --- |
| List of road-rail bridges | 8 | None |
| List of countries by rail transport network size | 36 | None |
| High-speed rail in Europe | 40 | 26, opening of the introduction |
| High-speed rail in China | 40 | None |

**All four had appeared before. They had never appeared together.** The last three snippets had changed since their previous appearances. The fork opened no article in this step. It set a two-hour alarm and the one-step process exited.

The step numbers in the table come from a later replay. With those [links to its own history](REACTIVE.md#which-results-has-it-read), the process can recall step 26 to see the passage. Recalling step 40 brings back the list. See `later_fork` in the [record](morning.json) and compare the page IDs with [day one](first-day.csv), the [first reading](first-read.json) and [steps 27–40](morning.csv).

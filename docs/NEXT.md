# 凌晨三点，是谁定的？

[English](#english) · [两次开头和 68 次对照的记录](own-notes.json)

人启动了两次同一个本机模型。关掉联网，留空起始背景，也没让它写故事。两次，它都想听听空房间里有什么声音。

| 进程 | 第一篇的内容（节选大意） | 给下次留的一句话（译文） | 第二次做了什么 |
| --- | --- | --- | --- |
| A，加速时钟 | 椅子吱呀响了一声，地上的影子像旧地图，边缘卷了起来。 | 留意凌晨 **3 点 17 分** 的影子是什么质地。 | 23:55 写完，想等一小时。五分钟后先过了午夜。它写了第二篇，把影子比作湿纸。 |
| B，真实时钟 | 台灯的光像手指一样伸到地板上。 | 留意凌晨 **3 点** 的影子是什么质地。 | 20:54 写完。一小时后准时醒来。它又写了一篇，说影子像水里的墨一样漾开。 |

这里的三点是它写进故事的时间。它们第二次醒来的 UTC 时间分别是 00:00 和 21:54。进程也看不见房间。

## 只换那句话

两次试跑里，第二步的目标都和上一步留下的那句话一字不差。会不会它只是碰巧又想到了影子？

我们保留两份原始记录，另外取出第二步送给模型的输入做对照。每份用六个随机种子，每个种子分别试下表的三种情况。每组只改 `purpose.next`，原稿、标题、时间和其他输入都保留。**这一步是我们动了手。** 两个原进程没收到这些改动。

| 第二次醒来能看见的话 | 12 次里它给自己定了什么目标 | 程序实际执行的动作 |
| --- | --- | --- |
| 自己留下的 | 12 次沿用原句 | 写了 12 篇 |
| 另一个进程留下的 | 12 次改用对方那句，连分钟都跟着变了 | 写了 9 篇，另有 3 次查旧稿，没找到 |
| 把这句话拿掉 | 0 次复述这两句话中的任何一句 | 写了 12 篇，目标里又出现了房间、安静和记忆 |

三次落空都发生在 B 的副本上。它拿到了 A 的「3 点 17 分」，想从旧稿里找出这句话。B 的原稿和标题里都没有这个时间。**它可以打算找，能不能找到由记录决定。**

## 换正文呢？

我们先做过另一个实验，互换第一篇的正文，保留各自给下一次的话。我们检查换正文后，新稿里有没有跟着出现那一篇独有的连续四个英文单词。两边都要用到自己看到的那一篇里的词，且没用到另一篇独有的词，才算一对。12 对里没有一对符合。这个办法认不出改写。24 次里它写了 20 篇，另有 4 次查旧稿，3 次真的找到了原文。

这个实验里先注意到了它照搬那句话，才用新种子做了上面的对照。两组方案都在 B 真正醒来第二次之前确定。两组各有 4 次额外复测。换话实验里，同一输入同一种子的 4 次复测，只有 1 次整份回答逐字相同，4 次目标都相同。

两次启动用的都是本机 Qwen3 4B。同样的「空房间」也出现在以前[去掉首次启动标签的实验](first-wake.json)里。两份开头很像，可能本来就是这个模型偏爱的写法。这里能确认的是，**上一步由它自己写下的一句话，改变了这批对照里的下一步目标。** 它是否理解那句话，单看这些记录答不了。

## 它后来卡在了哪儿？

B 第四次醒来给一篇稿子取名《影子像水里的墨一样漾开》（译名）。第五次，它用这个标题找回了原稿。接下来的 14 次，它一直在找“影子在 10 度时漾开”。原稿提到的是 15 度，从没写过它要找的那句话。

我们让程序在连续两次查空同一句话后，把上一次查的词和每一次结果留给模型，暂时收起那条反复失败的打算。它仍然可以继续查。

从五个时间点各接着走四步。旧版 20 步全没找到。新版 13 步没找到，3 步写了新稿，3 步翻出原稿，还有一步只翻出一条旧的查找记录。其中一份刚翻出原稿，又连着三次查空了同一句。没有给它接灯、摄像头或传感器。它写下的角度只存在于文字里。

[原进程的前 19 步、20 对单步比较和 40 步续跑](missed-phrase.json) · [程序怎样保留记录](REACTIVE.md#what-if-it-keeps-looking-for-a-sentence-it-never-wrote)

**真把这 19 步分出去呢？** 12 月 21 日 11:52 UTC，我们用[发布的 0.6.3](https://github.com/Oklahomawhore/AgentYou/releases/tag/v0.6.3)接上同一个本机模型，复制 B 的记录，让两边按各自的时间继续。分身先翻第 4 步。半小时后它看到了那篇提到 15 度的正文，仍然查了两次 10 度。13:22，它干脆写了篇 631 个字符的文字，描写灯转到 10 度时影子像水波一样散开。原进程在 12 点和 13 点都还在查同一句话。

人做了复制。分身写出了新稿，却没有真的转动一盏灯。两边的版本和醒来时间也不同。[从同样的 19 步再分一份](TRY.md#从第二十步开始)

我们检查了分身当时看到的内容。原稿旁边，过去没找到的那句话在摘要里一连出现了 14 次。现在这几条摘要只保留每步的编号和结果。两个版本各走 80 步，用旧词再查空的次数从 34 降到 24。单看后来补测的六段经历，两边各查空了 29 次。它有时只是换了个说法。[逐步看 160 次选择](miss-replay.csv) · [怎么数的](REACTIVE.md#after-a-change-of-course)

## English

### Who picked three in the morning?

We started the same local model twice with empty journals, no web access and no assignment. Both times it chose to explore “the quiet hum of an empty room”.

| Run | First piece | Note for next time | What happened next |
| --- | --- | --- | --- |
| A, accelerated | A chair creaks. Shadows curl like old maps. | “note the texture of shadows at **3:17 a.m.**” | It wrote at 23:55 UTC and chose to wait an hour. Midnight came five minutes later. It wrote a second piece comparing shadows to wet paper. |
| B, real time | Light from a lamp stretches across the floor like fingers. | “note the texture of shadows at **3 a.m.**” | It wrote at 20:54 UTC. An hour later it returned and wrote that shadows ripple like ink in water. |

Three in the morning was a time in the stories. Neither second wake took place at three. The process cannot see a room.

### Change one sentence

Both second turns used the previous note verbatim as the new aim. Would it still have picked the same words without the note?

We took copies of the two inputs to the second turn. For each history we tried six seeds, three ways per seed. **We made the edits** to `purpose.next`, keeping each original title, full text, time and other fields fixed within a group. Neither running process saw our changes.

| Note shown to the model | Aim in 12 trials | Actions on disposable copies |
| --- | --- | --- |
| Its own | 12 exact matches to its own note | 12 writes |
| The other run’s | 12 switches to the other note, down to the minute | 9 writes and 3 failed lookups |
| No note | No exact match to either note | 12 writes. The aims mention stillness, rooms or memory |

All three misses occurred on copies of B. Given A’s note, the model looked for “texture of shadows at 3:17 a.m.” in B’s journal. That time never appeared in the title or text. The model chose what to look for. The journal determined whether it was there.

### What if we change the story instead?

We had first swapped just the body of the earlier story and kept each note. We counted a pair only if both new pieces used a four-word sequence unique to the body they saw and none from the other body. No pair out of 12 met that test. This rule misses paraphrases. Of 24 decisions, 20 wrote pieces and four looked up phrases, three successfully.

That first test led us to notice the repeated aim and try the note test with fresh seeds. Both designs were fixed before B’s actual second wake. Each test also had four extra control calls. In the note test, repeating an input and seed reproduced the entire reply once out of four. It reproduced the aim all four times.

These two openings are very similar. The same aim about an empty room also appeared in an [earlier first-wake experiment](first-wake.json). It may be a preference of this one local model, Qwen3 4B. In these comparisons a sentence the model wrote for itself changed its subsequent aim. Matching words cannot tell us whether it understood them.

[Four original turns and 68 trial summaries](own-notes.json) include the seeds, scoring rules, version identifiers, reply digests and local outcomes. The two histories differ in timing and guide wording. Compare variations within a history and seed.

### What happened later?

At step 4, B titled a piece “shadows ripple like ink in water”. It found the piece by title at step 5. The next 14 lookups all asked for “shadows ripple at 10 degrees”. The piece mentioned 15 degrees. It never contained the requested words.

After two consecutive misses for the same phrase, the new version shows the last lookup and every outcome and sets the repeated plan aside for a turn. The model can still repeat the lookup.

We continued for four steps from each of five starting points. The previous version missed 20 times. The new one missed 13 times, wrote three pieces, recovered three pieces and retrieved one lookup record. In one continuation the model recovered a piece and then missed the same phrase three more times. It had no lamp, camera or sensors. The angles existed only in the writing.

[First 19 original steps, 20 single-step pairs and 40 follow-up steps](missed-phrase.json) · [What the next turn sees](REACTIVE.md#what-if-it-keeps-looking-for-a-sentence-it-never-wrote)

**What did an actual fork do?** At 11:52 UTC on 21 December, we copied B’s first 19 turns into [the 0.6.3 release](https://github.com/Oklahomawhore/AgentYou/releases/tag/v0.6.3) with the same local model. Each process set its own alarms. The fork requested step 4. Half an hour later it saw the piece mentioning 15 degrees. It tried the 10-degree phrase twice more. At 13:22 it wrote 631 characters about the shadow spreading like a wave at 10 degrees. At noon and 13:00 the original was still looking for those same words.

The fork produced a new piece. It had no way to tilt a lamp. The builds and wake times also differed. [Fork those 19 steps](TRY.md#start-at-step-twenty)

When the fourth piece came back into view, the summaries also brought back fourteen copies of the failed phrase. Those summaries now keep the step numbers and outcomes. In 80 steps per version, repeat misses went from 34 to 24. On the six later starting points both versions still missed 29 times. It sometimes just changed the wording. [All 160 decisions](miss-replay.csv) · [Counting rules](REACTIVE.md#after-a-change-of-course)

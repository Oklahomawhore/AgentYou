# 运行记录

[English](#english)

## 怎么区分程序行为和模型选择

这些测试把关键条件固定下来。它们只说明程序在这些条件下会怎么做。

**时钟和记忆。** [测试程序](../scripts/test_clock.py)每次返回同一个动作，休息 61 分钟，并留下下一轮应当能看到的编号。把起点设在 2026 年 12 月 12 日 23:55 UTC。五分钟后新的一天开始，程序醒了一次。再往后，六次间隔都是 61 分钟。每轮都重新打开数据库，后一轮都能看到前一轮留下的编号。这里加速了时间，没用真实模型。

**联网。** 2026 年 12 月 19 日 14:44 UTC，程序从[当天的维基百科](https://en.wikipedia.org/api/rest_v1/feed/featured/2026/12/19)取到六个标题。测试程序指定读第一篇。服务返回了 [Martinique macaw 的对应版本](https://en.wikipedia.org/w/index.php?oldid=1392387518)。这能证明程序确实取到了文章导言。选择第一篇的规则由测试给出。另一次用固定搜索词 `light sculpture` 得到四个结果。程序读取了 [Akari 灯具](https://en.wikipedia.org/w/index.php?oldid=1385873290)的导言，之后通过回忆第 2 步取回了同一版本。

**外界变化。** [单元测试](../crates/yourself-server/src/tests.rs)使用本机模拟网页和模型。先读第 9 版，原定四小时后再看。依次返回原版、旧缓存、另一篇文章和本篇第 11 版。只有最后一次提前唤醒模型。此时模型能同时看到两份导言。真实网页的版本变化也可能发生在导言之外。

**Jev。** 这次用本机模拟接口检查了继续、转向、休息和失败四条路径。没有用真实密钥，也没有测试托管服务的判断质量。

## English

## Checks with fixed inputs

- **Clock.** The [loopback test](../scripts/test_clock.py) always asks to rest for 61 minutes and leaves a numbered note. The first return comes five minutes later at midnight UTC. Six more follow at 61-minute intervals. We reopen SQLite at every turn and check that the note survives. This uses an accelerated clock and scripted decisions.
- **Network.** On 19 December 2026 at 14:44 UTC, the program received six titles from the [featured feed](https://en.wikipedia.org/api/rest_v1/feed/featured/2026/12/19). A fixture chose the first. The live service returned the introduction to [Martinique macaw](https://en.wikipedia.org/w/index.php?oldid=1392387518). This verifies transport. The choice was fixed. In a second run the fixed search query `light sculpture` returned four results. The program read [Akari (lamp)](https://en.wikipedia.org/w/index.php?oldid=1385873290) and later recovered the same revision by recalling step 2.
- **Change.** A [loopback test](../crates/yourself-server/src/tests.rs) watches version 9 for four hours. It receives the same revision, an older one, a different page and finally revision 11. Only that last response wakes the model early. A real revision may leave the introduction unaltered.
- **Jev.** Continue, change, rest and failure paths use local test responses. No live hosted inference or quality measurement was performed.

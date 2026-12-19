# AgentYou · 知微

[English](README.md) · [免密钥演示](https://oklahomawhore.github.io/AgentYou/?lang=zh) · [运行原理](docs/REACTIVE.md) · [许可证](LICENSE)

[![Rust 和 Python 检查](https://github.com/Oklahomawhore/AgentYou/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/Oklahomawhore/AgentYou/actions/workflows/ci.yml)

**知微是你的个人 Agent。你记下最近发生的事，它结合以前的约定，自己判断能帮上什么忙。**

比如，你先在知微里记下“下周六早上九点，小林来接我去社区换书会。”

后来，群里发了一条通知。你把它贴进知微，点 **「记下近况」**。

> 社区通知：下周六的换书会改到下周日下午两点，地点不变。

通知里没提小林。你也没问知微该怎么办。**它翻出上次的约定，想到小林周六可能会白跑一趟。** 下面是本机测试里它实际写的草稿。

> 小林，不用麻烦你下周六早上九点来接我了，因为社区通知换书会改到下周日下午两点，地点不变。

你可以直接把这段话改成“小林，周六不用来接我啦！换书会改到周日下午两点了。周日你还方便吗？”点 **「复制草稿」**，再去微信里自己发。知微没读群聊，也没联系小林。

[看实际操作截图和 11 组结果](docs/FIELD-TEST.md)。这次用本机 Qwen 做实验，没接线上 Jev。自己骑车去的那组，模型还是多写了一条笔记。

[**把原计划改成“我自己骑车去”，看看有什么不同**](https://oklahomawhore.github.io/AgentYou/?lang=zh&plan=solo)

[![同一条通知，换一种出行方式。左边是你提供的两条信息，右边是知微为你准备的草稿。](docs/demo/plans-zh.png)](https://oklahomawhore.github.io/AgentYou/?lang=zh)

这个例子用的是虚构的近况和预设回答。真实运行时，Jev 根据新情况和已有记忆选择下一步，语言模型拟定具体目标并写出内容。知微也可能选择什么都不做。

## 上手试试

[免密钥网页演示](https://oklahomawhore.github.io/AgentYou/?lang=zh)可以切换原计划、改写和复制草稿。下载仓库后也能直接打开 [docs/index.html](docs/index.html)。

**Apple 芯片 Mac** 可从 [GitHub Releases](https://github.com/Oklahomawhore/AgentYou/releases) 下载命令行包，按[使用说明](docs/TRY.md)启动。程序采用临时签名，未经过 Apple 公证。

**从源码启动**需要 macOS 或 Linux、稳定版 Rust、Git 和本机编译工具。

```sh
git clone https://github.com/Oklahomawhore/AgentYou.git
cd AgentYou
cargo run --locked -p yourself-server -- --context examples/ride.txt --data-dir .local/plans
```

1. 打开[本机对话页](http://127.0.0.1:4317)。之前和小林的约定已经从[示例文件](examples/ride.txt)导入。
2. 粘贴“社区通知：下周六的换书会改到下周日下午两点，地点不变。”点 **「记下近况」**。点「发送」则会发起一次对话。
3. **没接模型也能核对旧记录。** 知微在本机保存原文，尝试找出一条和新近况有相同字词的笔记。要让它自己判断，请先[连接真实模型](#连接真实模型)。保持程序运行，默认每分钟检查一次变化。它如果起草了消息，你会在对话页看到「知微写的草稿 · 未发送」。可以直接改，点「复制草稿」只复制框里的正文。改动留在当前页面，刷新或收起后恢复原稿。
4. 你和小林说好了，或已经安排妥当，就点 **「标为已处理」**。草稿会收起来。点错了可以去「活动记录」恢复。知微不会把复制或标记当作你已经发送了消息。

想换成自己的资料，可以在新目录用 `--context` 导入去掉敏感内容的 UTF-8 文本，支持单个 `.md` 或 `.txt` 文件，最大 2 MB。按 Ctrl+C 停止后，运行 `cargo run --locked -p yourself-server -- --data-dir .local/plans` 继续原实例。

## 从这一刻分出另一个实例

假设你想保留同一段经历，再看看之后两份记录会怎么变化。让原实例继续运行，另开一个终端。

```sh
cargo run --locked -p yourself-server -- --fork-from .local/plans --data-dir .local/branch --port 4318
```

打开[第二份实例](http://127.0.0.1:4318)。对话页会把带过来的约定和通知标为「分身前的记录」。试试在两边各记一句话，再打开各自的「记忆」。

| 在哪里点「记下近况」 | 你输入什么 | 重启后能看到什么 |
| --- | --- | --- |
| [原来的实例](http://127.0.0.1:4317) | 小林说周日也能来接我，我们约好下午一点见。 | [约定、通知和接人的时间](docs/demo/fork-parent-zh.png) |
| [分身](http://127.0.0.1:4318) | 小林周日要上班，我打算自己骑车去换书会。 | [约定、通知和骑车的打算](docs/demo/fork-child-zh.png) |

两种后续都是人输入的。知微保存了两份独立的记录，后来写下的内容不会互相同步。再次启动分身时去掉 `--fork-from .local/plans`。

快照带走当时有效的记忆、已完成的对话、当前方向和偏好。旧对话标注为「分身前」。新实例的工作空间为空，外部调用关闭，不继承模型密钥、渠道账号、待发消息或运行中的任务。对话和笔记本身可能包含敏感信息，请分别保管两份数据。[查看快照范围](docs/REACTIVE.md#forking-an-existing-instance)。

## 主动也是响应

我们把这个想法写成 **proactive = reactive**。用户发来的消息和当下出现的新情况，都会进入同一个判断过程。对话立即处理。后台定期看一眼是否有变化，自己的草稿和回复不会让它循环唤醒自己。

| 阶段 | 实际发生的事 |
| --- | --- |
| 观察 | Rust 比较 SQLite 中上次看到的内容，找出新变化，检索相关记忆、近期对话和工作结果。每轮模型能看到的材料有长度限制。 |
| 决定 | Jev 根据已有证据决定等待、私下起草、主动沟通、探索，或推进用户委托的工作。 |
| 行动 | 语言模型拟定具体目标并产出结果。Jev 再判断目标是否达成。私下草稿没有可执行工具，也不会进入消息发送队列。 |
| 修正 | 单独记下一条近况，知微会拿它和原来的安排对照，保留原有的长期方向和行动偏好。新的对话或受托工作的结果可以触发重新评估。模型参数没有重新训练。 |

[安静一天的测试](crates/yourself-server/src/tests.rs)模拟了已有持续关注、全天没有新证据的情况。1,440 次分钟检查中，早晨做了 1 次判断，另外 1,439 次在本地跳过，没有发送消息。真实使用中的资讯采集、对话、上下文整理和未完成的目标都可能产生额外调用。

## 连接真实模型

用 `--context` 新建的实例默认使用本地对话，关闭外部模型调用。需要自主判断时，进入「设置」。

1. 在「连接模型服务」选择 **TeamoRouter**，输入自己的 Key，分别设置对话模型与判定模型。默认是 `deepseek-flash` 和 `jev-1.14.0`。可用版本请核对 [Jev 接入说明](https://teamorouter.com/zh/docs/jev-api)。
2. 查看「工作边界」和「检查上下文变化」，确认愿意发送相关上下文后再开启外部模型调用并保存。可以先加一条个人近况，观察知微怎么处理。
3. 在「活动记录」查看目标、结果和模型调用。在「设置」查看最近几轮判断分别由哪些变化触发。

**隐私与费用**。本机数据目录可能包含密钥、个人资料、对话、模型调用记录和结果文件，请妥善保管。开启外部调用后，服务商可能收到相关片段，并按用量收费。后台工作也会消耗额度，默认没有每日调用上限。每日新闻、热搜和 GitHub 周榜默认都关闭，从旧版升级时也一样。你可以在「设置」里分别勾选需要的来源。联网搜索另行授权。

OpenRouter 可用于聊天。自主判断依赖 TeamoRouter 的 Jev 接口。可选的浏览器搜索需要 Node.js 22+ 和 Chrome 或 Chromium。Read、Write、Bash 目前需要 macOS 提供的系统沙箱。飞书和微信均为可选连接。

## 参与改进

最有帮助的例子很简单。当时知道什么、后来什么变了、你希望知微做什么或避免做什么？欢迎[用虚构资料提交案例](https://github.com/Oklahomawhore/AgentYou/issues/new?template=context-case.md)或[运行开发检查](CONTRIBUTING.md)。请勿公开个人记录、真实聊天和密钥。

## 许可证

采用 [YourSelf 非商业免费与商业付费许可证 1.0](LICENSE)。源代码可查阅，符合条款的非商业使用免费。商业使用需另行取得书面付费授权。

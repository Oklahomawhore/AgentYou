# AgentYou · 知微

[English](README.md) · [免密钥演示](https://oklahomawhore.github.io/AgentYou/?lang=zh) · [运行原理](docs/REACTIVE.md) · [许可证](LICENSE)

[![Rust 和 Python 检查](https://github.com/Oklahomawhore/AgentYou/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/Oklahomawhore/AgentYou/actions/workflows/ci.yml)

**只给一段个人近况，没布置任务，分身能自己想到做什么？**

知微从你选定的个人上下文出发。随着新情况出现，它可以拟定目标、私下准备草稿、主动给你一个建议，也可以保持安静。同一份起始记录可以启动两个独立实例，之后各自积累经历。

拿一张旧照片来说。背面只写了「七月，渡口」。相册里夹着一张写有地名的旧船票。家人说记得这座渡口，又或者明确说照片拍于别处。两种情况下，相册的说明应该怎么写？

[![一张旧船票提供了新线索，知微先写了一份保留不确定性的草稿。点击进入交互演示。](docs/demo/preview-zh.png)](https://oklahomawhore.github.io/AgentYou/?lang=zh&step=2)

[**从早上开始体验**](https://oklahomawhore.github.io/AgentYou/?lang=zh) · [**换一条证据，比较两种结局**](https://oklahomawhore.github.io/AgentYou/?lang=zh&step=7&branch=unknown)

网页使用虚构的个人记录和预设的模型回答，下载仓库后可直接打开 [docs/index.html](docs/index.html)。同一份数据也会送进 [Rust 测试](crates/yourself-server/src/replay_test.rs)，实际运行观察循环、写入 SQLite、生成草稿文件并检查对话投递。测试覆盖中英文和两种结局，无需模型密钥。

## 从个人上下文开始

**Apple 芯片 Mac** 可以从 [GitHub Releases](https://github.com/Oklahomawhore/AgentYou/releases) 下载命令行包，按照[双实例练习](docs/TRY.md)体验。预编译程序采用临时签名，未经过 Apple 公证。也可以用源码构建。

**从源码启动**需要在 macOS 或 Linux 上准备稳定版 Rust、Git 和本机编译工具。管理界面目前为简体中文。

```sh
git clone https://github.com/Oklahomawhore/AgentYou.git
cd AgentYou
cargo run --locked -p yourself-server -- --context examples/personal.md --data-dir .local/album
```

打开 [127.0.0.1:4317](http://127.0.0.1:4317)，进入「记忆」，在查找框输入「渡口」核对原文，或补充一条近况。查找在本机完成，无需模型密钥，也能找到最近 200 条之外的有效记忆。

- **换成自己的资料**。使用去掉敏感内容的 UTF-8 文本，支持单个 `.md` 或 `.txt` 文件，最大 2 MB。选择全新的数据目录。程序只读取一次，参考[家庭相册示例](examples/personal.md)。
- **保留已经积累的经历**。用 Ctrl+C 停止，下次执行 `cargo run --locked -p yourself-server -- --data-dir .local/album`。再次带上 `--context` 时，程序会拒绝覆盖已有目录。
- **在终端验证演示**。在仓库目录运行 `cargo test --locked -p yourself-server --lib replay_a_day -- --nocapture`。

## 从这一刻分出另一个实例

让原来的实例继续运行。在「记忆」里补一条近况，保存后另开一个终端。

```sh
cargo run --locked -p yourself-server -- --fork-from .local/album --data-dir .local/branch --port 4318
```

打开[第二份实例](http://127.0.0.1:4318)，刚才补的近况也在这里。现在给两份实例各加一条不同的线索，就能看到各自的记录开始分开。此后的修改、删除都只影响当前实例。重开分身时去掉 `--fork-from .local/album`。

快照带走当时有效的记忆、已完成的对话、当前方向和偏好。旧对话标注为「分身前」。新实例的工作空间为空，外部调用关闭，不继承模型密钥、渠道账号、待发消息或运行中的任务。对话和笔记本身可能包含敏感信息，请分别保管两份数据。[查看快照范围](docs/REACTIVE.md#forking-an-existing-instance)。

## 主动也是响应

我们把这个想法写成 **proactive = reactive**。用户发来的消息和当下出现的新情况，都会进入同一个判断过程。对话立即处理。后台定期看一眼是否有变化，自己的草稿和回复不会让它循环唤醒自己。

| 阶段 | 实际发生的事 |
| --- | --- |
| 观察 | Rust 比较 SQLite 中上次看到的内容，找出新变化，检索相关记忆、近期对话和工作结果。每轮模型能看到的材料有长度限制。 |
| 决定 | Jev 根据已有证据决定等待、私下起草、主动沟通、探索，或推进用户委托的工作。 |
| 行动 | 语言模型拟定具体目标并产出结果。Jev 再判断目标是否达成。私下草稿没有可执行工具，也不会进入消息发送队列。 |
| 修正 | 新反馈可以影响记忆、近期方向和行动偏好。你可以查阅版本、移除来源。这些变化保存在本机，模型参数没有重新训练。 |

[安静一天的测试](crates/yourself-server/src/tests.rs)模拟了已有持续关注、全天没有新证据的情况。1,440 次分钟检查中，早晨做了 1 次判断，另外 1,439 次在本地跳过，没有发送消息。真实使用中的资讯采集、对话、上下文整理和未完成的目标都可能产生额外调用。

## 连接真实模型

用 `--context` 新建的实例默认使用本地对话，关闭外部模型调用。需要自主判断时，进入「设置」。

1. 在「连接模型服务」选择 **TeamoRouter**，输入自己的 Key，分别设置对话模型与判定模型。默认是 `deepseek-flash` 和 `jev-1.14.0`。可用版本请核对 [Jev 接入说明](https://teamorouter.com/zh/docs/jev-api)。
2. 查看「工作边界」和「检查上下文变化」，确认愿意发送相关上下文后再开启外部模型调用并保存。可以先加一条个人近况，观察知微怎么处理。
3. 在「活动记录」查看目标、结果和模型调用。在「设置」查看最近几轮判断分别由哪些变化触发。

**隐私与费用**。本机数据目录可能包含密钥、个人资料、对话、模型调用记录和结果文件，请妥善保管。开启外部调用后，服务商可能收到相关片段，并按用量收费。后台工作也会消耗额度，默认没有每日调用上限。关闭联网搜索仍可能采集公开资讯，可以在设置中单独关闭后台循环。

OpenRouter 可用于聊天。自主判断依赖 TeamoRouter 的 Jev 接口。可选的浏览器搜索需要 Node.js 22+ 和 Chrome 或 Chromium。Read、Write、Bash 目前需要 macOS 提供的系统沙箱。飞书和微信均为可选连接。

## 参与改进

最有帮助的例子很简单。当时知道什么、后来什么变了、你希望知微做什么或避免做什么？欢迎[用虚构资料提交案例](https://github.com/Oklahomawhore/AgentYou/issues/new?template=context-case.md)或[运行开发检查](CONTRIBUTING.md)。请勿公开个人记录、真实聊天和密钥。

## 许可证

采用 [YourSelf 非商业免费与商业付费许可证 1.0](LICENSE)。源代码可查阅，符合条款的非商业使用免费。商业使用需另行取得书面付费授权。

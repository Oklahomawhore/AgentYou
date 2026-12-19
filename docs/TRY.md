# 知微 · 换书会改期了，小林知道吗？

[中文互动示例](https://oklahomawhore.github.io/AgentYou/?lang=zh) · [English](#english)

如果只想看看怎么用，打开互动示例，换一次出行方式，再试着改写和复制草稿。网页里的两种回答都事先写好了。它不会读取群聊或给别人发消息。

## 在 Mac 上运行

解压 `AgentYou-0.5.1-macos-arm64.zip` 到普通目录，例如「下载」。程序只支持 Apple 芯片，采用临时签名，未经过 Apple 公证。用 `shasum -a 256` 和发行页的 `SHA256SUMS.txt` 核对下载文件。如果系统阻止运行，请保留安全设置，按[源码说明](https://github.com/Oklahomawhore/AgentYou/blob/v0.5.1/README.zh-CN.md#上手试试)构建。

在终端进入解压后的目录，运行以下命令。

```sh
./agentyou --version
./agentyou --context examples/ride.txt --data-dir .local/plans
```

打开[本机对话页](http://127.0.0.1:4317)。示例文件里只有一句话。

> 下周六早上九点，小林来接我去社区换书会。

把下面的通知贴进输入框，点「记下近况」。

> 社区通知：下周六的换书会改到下周日下午两点，地点不变。

你没有给知微布置任务。**新实例默认关闭外部模型调用，只把这两句话记在本机。** 在「记忆」里可以查看或删除它们。

## 让知微自己判断一次

1. 先确认你愿意让模型服务商收到相关内容。后台调用可能产生费用，默认没有每日调用上限。请先用虚构资料。
2. 在「设置」里选择 TeamoRouter，填写自己的密钥，确认判定模型是 Jev，对话模型可用，主渠道为本地。允许外部调用并保存。确认「检查上下文变化」已开启。
3. 保持程序运行。知微默认每分钟检查一次变化。如果它担心小林会白跑，可能会在对话页写好给小林的消息。你可以点「复制草稿」，在自己的聊天软件里检查、修改并决定是否发送。它也可能选择不行动。
4. 事情办妥后，点「标为已处理」收起草稿。去「活动记录」可以恢复。复制和标记都不代表消息已发送。
5. 想知道刚才发生了什么，可以看「活动记录」中的目标和结果，以及「设置」里的最近几次判断。关闭外部调用就能停止新的模型请求。

按 Ctrl+C 停止程序。下次用 `./agentyou --data-dir .local/plans` 继续。数据目录可能包含密钥、原始记录和模型调用内容，请勿分享。

## English

[Try both plans in your browser](https://oklahomawhore.github.io/AgentYou/?lang=en). The answers on that page are scripted. The app itself uses Simplified Chinese.

1. Check the ZIP against the release’s SHA-256 digest. Extract it into a normal directory such as Downloads. The Apple Silicon executable has an ad hoc signature and no Apple notarization. If macOS blocks it, keep the protections in place and [build from source](https://github.com/Oklahomawhore/AgentYou/blob/v0.5.1/README.md#try-it).
2. Run the two terminal commands above. Open [the app](http://127.0.0.1:4317). The first quote is already saved. Lin offered a ride on Saturday. Paste the second quote, the notice moving the event to Sunday, and click **记下近况** (Save update). This only records the notes while external model calls are off.
3. For a live decision, [connect Jev and a chat model](https://github.com/Oklahomawhore/AgentYou/blob/v0.5.1/README.md#connect-live-models) in **设置** (Settings). Keep the local channel and leave the server running. External calls can send excerpts to the provider and incur charges. There is no default daily limit.
4. The app checks for changes once a minute by default. If it prepares an unsent draft, **复制草稿** copies the text. Review and send it yourself if useful. The model may also wait. Choose **标为已处理** (Handled) to put the draft away, or restore it from **活动记录** (Activity).
5. Press Ctrl+C to stop. Resume with `./agentyou --data-dir .local/plans`. Keep the data directory private.

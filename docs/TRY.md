# 从同一刻出发 · Fork from the same moment

这是 Apple 芯片 Mac 的命令行体验包。使用虚构资料即可比较两份独立实例。无需密钥。管理界面是简体中文。

将 `AgentYou-0.4.0-macos-arm64.zip` 解压到普通目录，例如「下载」。程序会拒绝从隐藏目录、符号链接和凭据目录导入示例。在终端进入解压后的目录。发行页的 `SHA256SUMS.txt` 提供校验值，可用 `shasum -a 256` 核对下载的 ZIP。程序采用临时签名，没有 Apple 开发者签名或公证。如果系统阻止运行，请保留安全设置，按[源码说明](https://github.com/Oklahomawhore/AgentYou/blob/v0.4.0/README.zh-CN.md)构建。

## 1 · 起点

```sh
./agentyou --version
./agentyou --context examples/personal.md --data-dir .local/album
```

打开[原实例](http://127.0.0.1:4317/#memories)，在「添加一条记忆」里写下「相册里有一张青石渡的旧船票」，点「保存到本机」。在下方查找「船票」确认保存成功。保持这个终端运行。

## 2 · 分开

另开一个终端，进入相同目录。

```sh
./agentyou --fork-from .local/album --data-dir .local/branch --port 4318
```

打开[分身](http://127.0.0.1:4318/#memories)，查找「船票」。它已经在这里。然后给两边各保存一条不同的近况。

| 原实例 · 4317 | 分身 · 4318 |
| --- | --- |
| 妈妈认出了青石渡的石阶。 | 妈妈说这不是青石渡，地名还得问舅舅。 |

两边分别查找「石阶」再查找「舅舅」。每边只能找到自己后来收到的那条。查找只读取本机记忆，两边后续的记录互不同步。

## 3 · 停止与重开

在两个终端分别用 Ctrl+C 停止。重开时各运行一条命令。

```sh
./agentyou --data-dir .local/album
./agentyou --data-dir .local/branch --port 4318
```

练习能验证存储和检索的独立性。要让分身自行选择下一步，需要另行配置 Jev 和语言模型。开启外部调用后，服务商可能收到相关内容并产生费用。两份数据保存在当前目录的 `.local` 下，修改和删除互相独立。请勿将包含数据的目录发给他人。

## English

The Apple Silicon Mac CLI has an ad hoc signature and no Developer ID signature or Apple notarization. Check the ZIP against the published SHA-256 digest. If macOS blocks the executable, leave the protections in place and use the [source build](https://github.com/Oklahomawhore/AgentYou/blob/v0.4.0/README.md#start-with-your-context).

1. Extract into a regular folder such as Downloads. The example import rejects hidden folders, symbolic links and credential paths. In Terminal, open the extracted folder and run the first two commands above. Visit [Memory on 4317](http://127.0.0.1:4317/#memories). Add “Found a ferry ticket” with **保存到本机**. Leave the server running.
2. Open another terminal in the same folder. Run the command with `--fork-from`. Search for “ticket” with **查找** on [4318](http://127.0.0.1:4318/#memories). Both instances have the ticket.
3. Save “Mum recognized the stairs” on 4317 and “Ask my uncle” on 4318. Search for “stairs” and “uncle” in each instance. Only the original finds “stairs”. Only the fork finds “uncle”.
4. Press Ctrl+C in both terminals to stop. Resume with the two commands in section 3, one per terminal. Data stays in separate directories under `.local`. Keep them private. Erasing a record on one side leaves the other copy intact.

This exercise checks real storage and retrieval without a model. The UI is in Simplified Chinese. Live decisions require Jev and a chat model. Enabling cloud calls can send selected text to the provider and incur charges.

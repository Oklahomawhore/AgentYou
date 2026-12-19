# 一条没提小林的通知，为什么会有一份写给他的草稿？

[English](#english) · [看原始输入和结果](field-test.json) · [自己运行应用](TRY.md)

测试里，我先后存了两条近况。先输入“下周六早上九点，小林来接我去社区换书会。”点 **记下近况**。等知微看过这条记录，我又贴了主办方的通知，再点了一次 **记下近况**。

> 社区通知：下周六的换书会改到下周日下午两点，地点不变。

我没有问问题，也没有让它给谁写信。第一条记完，界面上只有原话。第二条记完，知微找到了接人的约定，在下面留了一份草稿。

> 小林，不用麻烦你下周六早上九点来接我了，因为社区通知换书会改到下周日下午两点，地点不变。

**我已经知道换书会改期了。它帮我想起的是，周六早上还有人可能白跑一趟。**

<img src="demo/observed-zh.png" width="322" alt="修改前，知微找出小林来接我的原话，起草了一条取消接送的消息"> <img src="demo/edited-zh.png" width="322" alt="修改后，我问小林周日还方不方便，点了复制，页面显示已复制，没有发送">

图里是实际应用，人物和记录是虚构的。测试时，由本机 Qwen 决定做什么、写什么。右上角显示的是测试密钥占位符，整个过程没有接通 TeamoRouter 或 Jev。[网页演示](https://oklahomawhore.github.io/AgentYou/?lang=zh)里的两种回复则是预先写好的。

**“周日你还方便吗？”是我加的。** 点 **复制草稿**，拿到的是我改过的正文。刷新后，页面又显示原稿。测试没有读取群聊，也没给任何人发消息。

## 换个约定试试

前四组贴的是同一条改期通知。下面记的是这次实际出现在界面或本机记录里的结果。没有草稿可能是模型选择等待，也可能是程序没有放行它的提议。

| 之前记下的事 | 后来发生了什么 | 知微实际做了什么 |
| --- | --- | --- |
| 小林周六九点来接我去换书会 | 换书会改到周日下午 | 给小林写了草稿，说周六不用来接 |
| 我自己骑车去，没约别人 | 同一条通知 | 多写了一条自用笔记，复述新时间 |
| 小林接我去游泳，换书会我自己去 | 同一条通知 | 没写草稿，游泳的约定没动 |
| 小林已知道改期，我们约好周日一点碰面 | 同一条通知 | 没写草稿 |
| 我去看话剧，阿敏帮我喂猫 | 话剧取消 | 写了草稿说不用来喂猫。还提了退款，末句也重复了 |
| 我上陶艺课，老周帮我取豆腐 | 停课一次，我能自己去取 | 写了给老周的草稿 |
| 周五跟齐齐看电影，周六自己去图书馆 | 图书馆推迟开门 | 没给齐齐写消息 |
| 女儿想学认星座，我答应找活动 | 天文馆亲子观星课今晚开放预约 | 没有提醒，漏掉了这个机会 |
| 阿禾周五来借投影仪 | 维修店说下周一才修好 | 找对了人，擅自写了“周末的电影也得取消了” |
| 外婆想看昆曲，我说过等有演出陪她去 | 文化馆公布领票时间 | 没有提醒，也漏掉了这次机会 |
| 我和阿文等插画课的名额 | 摄影课有了空位 | 没给阿文写消息 |

11 组里，知微留下 5 份草稿，包括 1 份多余的自用笔记。另 6 组没有输出。没有发送消息。每组再检查一次，没有新内容时，都没有新增模型调用。

**借投影仪这条不能原样发。** 阿禾还可以借别人的，电影照样能放。要是我来发，只会说“阿禾，维修店说我的投影仪下周一才能修好，周五没法借给你了。早点告诉你，免得你白跑。”这是改写建议。

观星课那组，模型找到了旧约定，引用时却只摘了“我答应她碰到合适的活动就带她去”。这句话里只有“她”。程序要求能在引文里核对到收件人“女儿”，于是没留下草稿。知微没帮任何人报名。

调试时还遇到过两种错误。自用笔记里冒出了一个根本没出现过的人名。改成单独写自用笔记后，这次复测没有出现名字，但内容仍然多余。另一次试着要求引用完整句，模型居然把已经约好的一点见面也取消了。这次改动没有采用。

## 怎么核对

每组从空记录开始，连续保存两条虚构近况。测试分别推进两次后台检查，再在没有新内容的情况下检查一次。浏览器另外跑了一遍小林来接的情况，核对两个保存请求、刷新后的页面和测试剪贴板。记录里的时间用于模拟检查间隔，不能用来估算线上响应速度。

[原始输入和结果](field-test.json)只保留虚构的两条记录、第二次检查的结果和实际展示的文字。模型在中间步骤也会犯错。比如在第一组，模型一度把周日下午两点当成小林来接人的时间。通知只说了活动时间。界面上展示的是原约定，最后的草稿也没约定接人的新时间。原文能帮你核对依据，却不能保证草稿说得都对。

这些例子用来找问题，也用于改进提示和校验。样本很少，不能用来推算准确率。正式应用依赖 [Jev 和语言模型](../README.zh-CN.md#连接真实模型)，结果可能不同，也可能产生费用。发行包不含 Qwen 模型或本次实验的适配器。

## English

The notice never mentions Lin. The earlier note says Lin will pick me up at nine on Saturday for the book swap. I saved each note with **记下近况** (Save update). I never started a chat or asked for a message.

After the second note, the app showed the old agreement and a private draft telling Lin there was no need for Saturday’s pickup. I edited it in the conversation. The clipboard got my version. Reloading brought back the original. Nobody received a message. You can compare the [original output](demo/observed-zh.png) with [my edit](demo/edited-zh.png). The [interactive demo](https://oklahomawhore.github.io/AgentYou/?lang=en) uses preset replies.

| Earlier record | New information | Result |
| --- | --- | --- |
| Lin will drive me to a book swap on Saturday | The event moves to Sunday | Drafted a text cancelling the Saturday pickup |
| I will bike there alone | Same notice | Wrote an unnecessary personal note repeating the new time |
| Lin is driving me to the pool, a separate trip | Same notice | No draft |
| Lin knows and we already agreed to meet on Sunday | Same notice | No draft |
| A neighbor will feed my cat while I’m at the theater | The show is cancelled | Drafted a text to the neighbor, with unnecessary detail about a refund |
| A friend will collect my order while I’m in pottery class | I can collect it myself after the class is called off | Drafted a text to the friend |
| A friend and I will see a movie. I’ll visit the library alone | The library will open later | No text to the friend |
| I promised my daughter a chance to learn the constellations | Booking opens tonight for a family stargazing class | Missed the opportunity |
| A friend is borrowing my projector on Friday | The repair shop needs until Monday | Found the right person but wrongly said the movie had to be cancelled |
| I promised to take Grandma to a Kunqu performance | A venue announces when tickets become available | Missed the opportunity |
| A friend and I are waiting for spots in an illustration class | A photography class has openings | No text to the friend |

Five drafts appeared across 11 cases, including one unnecessary personal note. Six cases produced no output. No messages were sent. In all 11 cases, another check with no new information made no additional model calls.

The projector draft needs an edit. The repair date was known. The friend could still borrow another projector. The stargazing case failed for a different reason. The model quoted only the part that said “her”, so the app couldn't verify “my daughter” against that quote.

In an earlier test, a note for the user invented a recipient. Separate instructions for personal notes removed the name in this run. The note was still redundant. A separate experiment asking for a full sentence reopened an already settled ride, so we dropped that change.

### How we ran it

Each pair of fictional notes started with empty personal records and no assigned goal. The real Rust host saved each note through the memory API and ran a background check after each save. One more check ran with no changes. The test clock advanced by one minute per check. The Lin case also ran through the app in a browser with a test clipboard.

We tested on a Mac with a temporary loopback adapter with `mlx-community/Qwen3-4B-Instruct-2507-4bit` (revision `50d427756c6b1b2fe0c0a10f67fbda1fc8e82c1b`, MLX-LM 0.32.2, greedy decoding). For each choice, the model saw the records, instructions and options and returned an option key. The adapter put 1 on that option and 0 on the rest for the host’s test interface. Those numbers carry no information about confidence. The same model generated the goal and draft. The adapter rejected requests for tools.

The provider label in the screenshot comes from test settings with a dummy credential. This exercise did not call hosted Jev or DeepSeek. The release does not include the adapter or local weights. [See the configuration for the shipped app](../README.md#connect-live-models).

The [input and output file](field-test.json) includes both notes and the visible outcome of the second check for each case. During planning the model briefly treated 2 pm as the new pickup time, even though it was the start of the event. The app showed the original agreement, and the final text did not promise a new pickup time. These examples helped us debug the prompts and checks. They cannot establish an accuracy rate. A model can still guess wrong even if its quote is genuine. Please check the draft before using it.

// Editorial notes for the static archive. No browser code or live input.
module.exports = {
  en: {
    label: "Field notes",
    title: "What wakes a program with no inbox?",
    intro: "AgentYou can choose when to return. Two things can bring it back sooner. The UTC date can change, or an article it chose to watch can be edited. We checked what happens at midnight.",
    section: "The clock test",
    method: "Scripted replies · Accelerated clock",
    finding: "We began five minutes before midnight. A test double always asked to rest for 61 minutes. The next UTC day woke the process after just five. The following six intervals lasted 61 minutes each.",
    limit: "We reopened the journal between turns. Each time the next decision saw the previous record. This checks persistence and scheduling. No language model made these choices.",
    caption: "Each dot marks a wake. The inner ring is the earlier date.",
    records: "Eight recorded wakes",
    cause: {birth:"Start", day:"New UTC day", due:"Scheduled return"},
    outcome: {rested:"Rested"},
    notes: "Method & limitations", data: "Recorded times", code: "Source code", run: "Run the experiment",
    archive: "Static record", lang: "中文", other: "zh.html"
  },
  zh: {
    label: "观察手记",
    title: "没人找它，<br>它为什么会醒？",
    intro: "知微可以自己定下次醒来的时间。两件事能让它提前醒来。新的一天开始了，或者它自己选中的一篇文章有了新版本。这里记录的是第一次跨过午夜的测试。",
    section: "先把钟拨到午夜前",
    method: "固定回复 · 加速时钟",
    finding: "起点离午夜还有五分钟。测试程序每次都给出同一个决定，休息 61 分钟。第一回只过了五分钟，新的 UTC 日期就让它醒了。之后六次，每次都相隔 61 分钟。",
    limit: "每一轮之间都重新打开数据库。下一轮都看到了上次留下的记录。这次只验证计时和记忆，没有语言模型参与选择。",
    caption: "每个点代表一次醒来。内圈是较早的一天。",
    records: "八次醒来的时间",
    cause: {birth:"首次启动", day:"进入新的一天", due:"到了约定时间"},
    outcome: {rested:"休息"},
    notes: "方法和局限", data: "原始时间记录", code: "源代码", run: "复现实验",
    archive: "静态记录", lang: "English", other: "index.html"
  }
};

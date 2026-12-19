window.agentYouDay = {
  "steps": [
    {
      "time": "08:00",
      "kind": "seed",
      "changes": [
        "note"
      ],
      "action": "no_action",
      "drafts": 0,
      "en": {
        "event": "I’m making a family album. A photo says “July, at the ferry.” The year and place are missing.",
        "title": "A starting point",
        "why": "AgentYou starts with personal notes. Nobody has assigned a task. Jev sees the gap and waits for a clue."
      },
      "zh": {
        "event": "我在整理家庭相册。一张照片背面写着「七月，渡口」，没写年份和地点。",
        "title": "从一页个人记录开始",
        "why": "你没有布置任务。AgentYou 拿到你提供的近况，Jev 判断目前线索不够，先等一等。"
      }
    },
    {
      "time": "09:20",
      "kind": "note",
      "changes": [
        "note"
      ],
      "action": "draft",
      "drafts": 1,
      "en": {
        "event": "An old ticket marked “Qingshi Ferry” was tucked inside the album.",
        "title": "A lead for the caption",
        "why": "Jev chooses to work privately. The language model sets a goal of drafting a caption that keeps the uncertainty visible.",
        "goal": "Draft a caption separating the photo inscription from the ticket clue.",
        "message": "July, at the ferry. A ticket mentions Qingshi Ferry. Location and year unconfirmed."
      },
      "zh": {
        "event": "相册里夹着一张旧船票，票上印着「青石渡」。",
        "title": "有了线索，先写草稿",
        "why": "Jev 选择先私下整理。语言模型自己定下目标，给照片写一条说明，把已知事实和猜测分开。",
        "goal": "起草照片说明，区分背面原文和船票提供的线索。",
        "message": "七月，渡口。船票提到青石渡，照片地点和年份仍待核实。"
      }
    },
    {
      "time": "11:30",
      "kind": "work",
      "changes": [],
      "action": "idle",
      "drafts": 1,
      "en": {
        "event": "The new caption is in Activity. The album itself hasn’t changed.",
        "title": "No new input",
        "why": "Saving a draft does not count as new personal context. The local check skips both models."
      },
      "zh": {
        "event": "说明草稿已经出现在活动记录里，相册本身没有新变化。",
        "title": "草稿不会触发下一轮",
        "why": "草稿是分身自己的工作结果。系统在本地检查后发现没有新的个人上下文，这一次没有调用模型。"
      }
    },
    {
      "time": "14:05",
      "kind": "note",
      "changes": [
        "note"
      ],
      "action": "communicate",
      "drafts": 1,
      "en": {
        "event": "Mum is coming over tonight. She often remembers sounds better than names.",
        "title": "A chance to ask",
        "why": "The visit gives the old photo a new connection. Jev decides a short suggestion could help. AgentYou writes to you.",
        "goal": "Suggest a question about the ferry that leaves the place name open.",
        "message": "When you show Mum the photo, you could ask what she heard as she stepped off the boat."
      },
      "zh": {
        "event": "妈妈今晚过来。比起地名，她往往更容易想起当时的声音。",
        "title": "想到一个可以问的问题",
        "why": "今晚的见面让旧照片有了新线索。Jev 判断现在值得和你说一句，语言模型把建议写进对话。",
        "goal": "根据妈妈的回忆方式，为渡口照片拟一个不暗示地名的问题。",
        "message": "今晚给妈妈看照片时，可以问问她，那时刚下船，最先听见的是什么声音？"
      }
    },
    {
      "time": "14:06",
      "kind": "echo",
      "changes": [],
      "action": "idle",
      "drafts": 1,
      "en": {
        "event": "The suggestion is now part of the chat history.",
        "title": "One message is enough",
        "why": "Only your side of the conversation can trigger a new chat signal. The agent’s suggestion cannot make it send another one."
      },
      "zh": {
        "event": "刚才那条建议已经出现在聊天记录中。",
        "title": "说完，等你的新消息",
        "why": "对话中只有你发来的新内容才会触发下一轮。分身刚发出的建议不会导致它又说一遍。"
      }
    }
  ],
  "branches": {
    "known": [
      {
        "time": "18:30",
        "kind": "user",
        "changes": [
          "user"
        ],
        "action": "no_action",
        "drafts": 1,
        "en": {
          "event": "Mum recognized the stone steps. She says it’s Qingshi Ferry.",
          "title": "Mum remembers",
          "why": "Your reply adds a source for the place name. The conversation already covered it, so the agent skips a follow-up."
        },
        "zh": {
          "event": "妈妈认出了石阶，她说这就是青石渡。",
          "title": "家人提供了新证据",
          "why": "照片的地点有了妈妈的口述依据。刚才已经聊过这件事，分身决定不再追问。"
        }
      },
      {
        "time": "19:45",
        "kind": "note",
        "changes": [
          "note"
        ],
        "action": "draft",
        "drafts": 2,
        "en": {
          "event": "The album proof is here. The caption under the ferry photo is still blank.",
          "title": "Now the place has a source",
          "why": "AgentYou uses Mum’s account and leaves the year open. Change her answer to compare the two drafts.",
          "goal": "Revise the caption using the family account. Keep the year unknown.",
          "message": "July, Qingshi Ferry. Mum recognized the stone steps. Year unknown."
        },
        "zh": {
          "event": "相册的校样到了，渡口照片下方的说明还是空白。",
          "title": "地点有了出处",
          "why": "分身根据妈妈的原话修改说明，把年份继续留空。切换她的回答，可以对照另一份草稿。",
          "goal": "结合妈妈的口述修订相册说明，年份留空。",
          "message": "七月，青石渡。妈妈从照片中的石阶认出了这里。年份待考。"
        }
      }
    ],
    "unknown": [
      {
        "time": "18:30",
        "kind": "user",
        "changes": [
          "user"
        ],
        "action": "no_action",
        "drafts": 1,
        "en": {
          "event": "Mum says this wasn’t Qingshi Ferry. She can’t remember its name.",
          "title": "A correction matters",
          "why": "Your reply rules out the ticket as a way to identify the photo. AgentYou has no reason to ask again."
        },
        "zh": {
          "event": "妈妈说这不是青石渡。她一时想不起名字。",
          "title": "家人纠正了猜测",
          "why": "你的新消息排除了青石渡这个猜测。妈妈还想不起地名，分身决定暂时不再追问。"
        }
      },
      {
        "time": "19:45",
        "kind": "note",
        "changes": [
          "note"
        ],
        "action": "draft",
        "drafts": 2,
        "en": {
          "event": "The album proof is here. The caption under the ferry photo is still blank.",
          "title": "Leave the name open",
          "why": "The same proof arrives, but the new evidence rules out the place on the ticket. The second draft preserves the uncertainty.",
          "goal": "Remove the rejected place name from the caption and keep only the inscription.",
          "message": "July, at the ferry. Place and year unknown."
        },
        "zh": {
          "event": "相册的校样到了，渡口照片下方的说明还是空白。",
          "title": "把地名也留空",
          "why": "相同的校样，这次有了不同的上下文。妈妈已经排除了船票上的地名，分身只保留能核实的内容。",
          "goal": "撤下已被否定的地名，只保留照片背面的原文。",
          "message": "七月，渡口。地点和年份待考。"
        }
      }
    ]
  }
};

//! Replay the same data as the public page through the local test endpoints.
//! The replies are fixtures. The cursor, goal lifecycle, files and chat are real.
use super::*;

fn fixture(script: &str, prefix: &str) -> Value {
    let json = script
        .trim()
        .strip_prefix(prefix)
        .unwrap()
        .strip_suffix(';')
        .unwrap();
    serde_json::from_str(json).unwrap()
}

#[tokio::test]
async fn replay_changed_plans() {
    let plans = fixture(
        include_str!("../../../docs/demo/plans.js"),
        "window.agentYouPlans = ",
    );
    assert_eq!(
        plans["zh"]["ride"],
        include_str!("../../../examples/ride.txt").trim()
    );
    for lang in ["en", "zh"] {
        for situation in ["ride", "solo"] {
            replay_change(&plans[lang], situation).await;
        }
    }
}

// Local provider answers are fixed. Check which facts actually reach each model,
// what appears in the app and whether anything was delivered.
async fn replay_change(words: &Value, situation: &str) {
    let h = reactive_harness().await;
    let start = next_morning(&h);
    let plan = words[situation].as_str().unwrap();
    let update = words["update"].as_str().unwrap();
    let reason = words["reason"].as_str().unwrap();
    let body = words["draft"].as_str().unwrap();
    let should_draft = situation == "ride";
    println!("\n{plan}\n{update}");
    for (i, note) in [plan, update].into_iter().enumerate() {
        let (status, saved) = h
            .request(
                "POST",
                "/api/memories",
                json!({"content":note, "skip_classification":true}),
            )
            .await;
        assert_eq!(status, StatusCode::OK);
        assert!(saved["id"].is_string());
        assert!(h.fake.requests.lock().unwrap().is_empty());
        if i == 1 && should_draft {
            *h.fake.heartbeat_action.lock().unwrap() = "draft".into();
            *h.fake.scripted_goal.lock().unwrap() = Some((reason.into(), body.into()));
            *h.fake.draft_basis.lock().unwrap() = Some(json!({
                "quote": plan, "recipient": if plan.contains("Lin") { "Lin" } else { "小林" },
                "resolved": ""
            }));
        }
        crate::heartbeat::tick(&h.app, start + i as i64 * 60_000)
            .await
            .unwrap();
        if i == 0 {
            assert!(crate::execution::list(&h.app).unwrap().is_empty());
            h.fake.requests.lock().unwrap().clear();
        }
    }
    let requests = h.fake.requests.lock().unwrap().clone();
    let mode = requests
        .iter()
        .find(|r| r["questions"]["mode"].is_object())
        .unwrap();
    let context = &mode["state"]["context"];
    assert_eq!(context["current_event"]["new_notes"][0]["text"], update);
    assert!(context["focus_memories"].to_string().contains(plan));
    let calls: Vec<_> = requests
        .iter()
        .filter(|r| r["messages"].is_array())
        .collect();
    assert_eq!(calls.len(), if should_draft { 2 } else { 0 });
    for r in calls {
        let messages = r["messages"].to_string();
        assert!(messages.contains(plan) && messages.contains(update));
        assert!(!messages.contains("没有收件人"));
        assert!(r.get("tools").is_none());
    }
    crate::heartbeat::tick(&h.app, start + 120_000)
        .await
        .unwrap();
    assert_eq!(h.fake.requests.lock().unwrap().len(), requests.len());
    let (status, state) = h.request("GET", "/api/state", json!({})).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(state["messages"], json!([]));
    if !should_draft {
        assert_eq!(state["execution_goals"], json!([]));
        println!("No private draft or message.");
        h.close().await;
        return;
    }
    assert_eq!(state["execution_goals"].as_array().unwrap().len(), 1);
    let draft = &state["execution_goals"][0];
    assert_eq!(draft["mode"], "draft");
    assert_eq!(draft["autonomous"], true);
    assert_eq!(draft["status"], "done");
    let displayed = draft["objective"].as_str().unwrap();
    assert!(displayed.contains(plan));
    assert!(!displayed.contains(reason));
    assert_eq!(draft["output"], body);
    println!("Private draft · not sent\n{displayed}\n{body}");
    h.close().await;
}

#[tokio::test]
async fn replay_a_day() {
    let day = fixture(
        include_str!("../../../docs/demo/day.js"),
        "window.agentYouDay = ",
    );
    for lang in ["en", "zh"] {
        let endings = &day["branches"];
        assert_eq!(
            endings["known"][1][lang]["event"],
            endings["unknown"][1][lang]["event"]
        );
        for branch in ["known", "unknown"] {
            let h = reactive_harness().await;
            // Remove the harness's standing objective. No task has been assigned.
            h.app
                .db
                .lock()
                .execute("UPDATE agent_drive SET payload='{}'", [])
                .unwrap();
            h.app
                .router
                .settings
                .write()
                .unwrap()
                .teamorouter
                .decision_model = data::DEFAULT_JEV_MODEL.into();
            let start = next_morning(&h);
            let steps = day["steps"]
                .as_array()
                .unwrap()
                .iter()
                .chain(endings[branch].as_array().unwrap());
            println!("\nAgentYou · {lang} · {branch} · scripted model replies");
            let mut sent = Vec::new();
            let mut testimony = None;
            for step in steps {
                let words = &step[lang];
                let time = step["time"].as_str().unwrap();
                let (hour, minute) = time.split_once(':').unwrap();
                let now = start
                    + ((hour.parse::<i64>().unwrap() - 8) * 60 + minute.parse::<i64>().unwrap())
                        * 60_000;
                let text = words["event"].as_str().unwrap();
                match step["kind"].as_str().unwrap() {
                    "seed" | "note" => {
                        h.app.db.add_memory("user_note", text, &[]).unwrap();
                    }
                    "user" => {
                        let reply = h.app.db.begin_chat(&data::id(), text).unwrap().unwrap();
                        h.app.db.complete_chat(&reply, "OK", &[]).unwrap();
                        testimony = Some(text);
                    }
                    "work" | "echo" => {} // Already produced by the previous real tick.
                    other => panic!("Unknown event kind {other}"),
                }
                let action = step["action"].as_str().unwrap();
                *h.fake.heartbeat_action.lock().unwrap() = match action {
                    "communicate" => "message",
                    "draft" => "draft",
                    "no_action" | "idle" => "",
                    other => panic!("Unknown action {other}"),
                }
                .into();
                *h.fake.scripted_goal.lock().unwrap() = words["goal"].as_str().map(|goal| {
                    (
                        goal.to_owned(),
                        words["message"].as_str().unwrap().to_owned(),
                    )
                });
                h.fake.requests.lock().unwrap().clear();
                let before = crate::heartbeat::public(&h.app).unwrap();
                crate::heartbeat::tick(&h.app, now).await.unwrap();
                let after = crate::heartbeat::public(&h.app).unwrap();
                let requests = std::mem::take(&mut *h.fake.requests.lock().unwrap());
                if action == "idle" {
                    assert!(requests.is_empty());
                    assert_eq!(after["runs"], before["runs"]);
                    assert_eq!(
                        after["observations"]["idle_checks"].as_u64().unwrap(),
                        before["observations"]["idle_checks"].as_u64().unwrap() + 1
                    );
                } else {
                    let run = &after["runs"][0];
                    assert_eq!(run["changes"], step["changes"], "{time}");
                    assert_eq!(run["action"], action, "{time}");
                    let mode = requests
                        .iter()
                        .find(|r| r["questions"]["mode"].is_object())
                        .unwrap();
                    let context = mode["state"]["context"].to_string();
                    assert!(context.contains(text), "missing observation at {time}");
                    if let Some(fact) = testimony {
                        assert!(context.contains(fact), "missing family account at {time}");
                    }
                }
                let goals = crate::execution::list(&h.app).unwrap();
                if action == "communicate" {
                    sent.push(words["message"].as_str().unwrap().to_owned());
                }
                println!("{time}  {action:11}  {text}");
                if let Some(goal) = words["goal"].as_str() {
                    let stored = goals.iter().find(|g| g["objective"] == goal).unwrap();
                    assert_eq!(stored["status"], "done");
                    assert_eq!(stored["mode"], action);
                    assert_eq!(stored["output"], words["message"]);
                    let file =
                        std::fs::read_to_string(stored["result_path"].as_str().unwrap()).unwrap();
                    assert!(file.contains(words["message"].as_str().unwrap()));
                    println!(
                        "                     → {goal}\n                       {}",
                        stored["output"].as_str().unwrap()
                    );
                }
                let drafts = step["drafts"].as_u64().unwrap() as usize;
                assert_eq!(
                    goals.iter().filter(|g| g["mode"] == "draft").count(),
                    drafts
                );
                assert_eq!(goals.len(), drafts + sent.len());
                let delivered: Vec<_> = h
                    .app
                    .db
                    .messages(50)
                    .unwrap()
                    .iter()
                    .filter(|m| m["mode"] == "proactive" && m["status"] == "done")
                    .map(|m| m["content"].as_str().unwrap().to_owned())
                    .collect();
                assert_eq!(sent, delivered);
            }
            assert_eq!(sent.len(), 1);
            assert_eq!(
                crate::heartbeat::public(&h.app).unwrap()["observations"]["idle_checks"],
                2
            );
            println!("2 private drafts · 1 proactive message · 2 local skips");
            h.close().await;
        }
    }
}

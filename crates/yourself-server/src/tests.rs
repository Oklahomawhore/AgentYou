use super::*;
use axum::body::Body;
use http_body_util::BodyExt;
use std::sync::{atomic::AtomicUsize, Mutex as StdMutex};
use tempfile::TempDir;
use tower::ServiceExt;

const TEST_KEY: &str = "sk-test-local-fixture-only";
#[path = "replay_test.rs"]
mod replay;

#[derive(Default)]
struct Fake {
    requests: StdMutex<Vec<Value>>,
    calls: AtomicUsize,
    jev_next: StdMutex<String>,
    heartbeat_action: StdMutex<String>,
    tree_intention: StdMutex<String>,
    tree_signal: StdMutex<String>,
    scripted_goal: StdMutex<Option<(String, String)>>,
    draft_basis: StdMutex<Option<Value>>,
    jev_transient: AtomicUsize,
    slow_background: std::sync::atomic::AtomicBool,
    entered: tokio::sync::Notify,
    release: tokio::sync::Notify,
}
async fn fake_completion(
    State(fake): State<Arc<Fake>>,
    headers: axum::http::HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    assert_eq!(
        headers.get("authorization").unwrap(),
        format!("Bearer {TEST_KEY}").as_str()
    );
    fake.calls.fetch_add(1, Ordering::SeqCst);
    fake.requests.lock().unwrap().push(body.clone());
    if body["model"] == "sse-fixture" {
        assert_eq!(body["stream"], true);
        let (mut writer, reader) = tokio::io::duplex(4096);
        tokio::spawn(async move {
            use tokio::io::AsyncWriteExt;
            writer
                .write_all(b"data: {\"choices\":[{\"delta\":{\"content\":\"first\"}}]}\n\n")
                .await
                .unwrap();
            fake.entered.notify_one();
            fake.release.notified().await;
            writer.write_all(b"data: {\"choices\":[{\"delta\":{\"content\":\" second\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n").await.unwrap();
        });
        // Stream without an extra dependency using an asynchronous HTTP body channel.
        struct ReaderBody(tokio::io::DuplexStream);
        impl axum::body::HttpBody for ReaderBody {
            type Data = axum::body::Bytes;
            type Error = std::io::Error;
            fn poll_frame(
                mut self: std::pin::Pin<&mut Self>,
                cx: &mut std::task::Context<'_>,
            ) -> std::task::Poll<Option<Result<http_body::Frame<Self::Data>, Self::Error>>>
            {
                use tokio::io::AsyncRead;
                let mut bytes = [0u8; 4096];
                let mut buf = tokio::io::ReadBuf::new(&mut bytes);
                match std::pin::Pin::new(&mut self.0).poll_read(cx, &mut buf) {
                    std::task::Poll::Ready(Ok(())) if buf.filled().is_empty() => {
                        std::task::Poll::Ready(None)
                    }
                    std::task::Poll::Ready(Ok(())) => std::task::Poll::Ready(Some(Ok(
                        http_body::Frame::data(axum::body::Bytes::copy_from_slice(buf.filled())),
                    ))),
                    std::task::Poll::Ready(Err(e)) => std::task::Poll::Ready(Some(Err(e))),
                    std::task::Poll::Pending => std::task::Poll::Pending,
                }
            }
        }
        return Response::builder()
            .header("content-type", "text/event-stream")
            .body(Body::new(ReaderBody(reader)))
            .unwrap();
    }
    if body["model"] == "bad-key" {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":{"message":format!("Invalid {TEST_KEY}")}})),
        )
            .into_response();
    }
    if body["model"] == "no-money" {
        return (
            StatusCode::PAYMENT_REQUIRED,
            Json(json!({"error":{"message":"insufficient credits"}})),
        )
            .into_response();
    }
    if body["model"] == "slow" {
        fake.entered.notify_one();
        fake.release.notified().await;
    }
    if body["max_tokens"].as_u64().unwrap_or(0) < 128 {
        return Json(json!({"choices":[{"message":{"role":"assistant","content":""},"finish_reason":"length"}],"usage":{"total_tokens":32}})).into_response();
    }
    if body["messages"][0]["content"]
        .as_str()
        .is_some_and(|s| s.contains("你在主循环中整理自己的长期"))
    {
        return Json(json!({"choices":[{"message":{"content":json!({"long_term":"I care about being reliable.","medium_term":"I want to finish a useful fixture; I have not verified it yet.","short_term":"I want to understand what the user needs before acting."}).to_string()},"finish_reason":"stop"}],"usage":{"total_tokens":100}})).into_response();
    }
    let schema = body
        .pointer("/response_format/json_schema/name")
        .and_then(Value::as_str);
    let messages = body["messages"].as_array().unwrap();
    let goal_definition = messages.iter().any(|m| {
        m["content"]
            .as_str()
            .is_some_and(|s| s.contains("为已选定任务类型拟定一个具体目标"))
    });
    if fake.slow_background.load(Ordering::SeqCst) && goal_definition {
        fake.entered.notify_one();
        fake.release.notified().await;
    }
    let tool_reply = messages.iter().any(|m| m["role"] == "tool");
    let remember = messages.iter().any(|m| {
        m["content"]
            .as_str()
            .is_some_and(|s| s.contains("remember-fixture"))
    });
    let workspace_fixture = messages.iter().any(|m| {
        m["content"]
            .as_str()
            .is_some_and(|s| s.contains("workspace-tool-fixture"))
    });
    let skill_fixture = messages.iter().any(|m| {
        m["content"]
            .as_str()
            .is_some_and(|s| s.contains("learn-skill-fixture"))
    });
    let loop_fixture = messages.iter().any(|m| {
        m["content"]
            .as_str()
            .is_some_and(|s| s.contains("code-loop-fixture"))
    });
    let tool_count = messages.iter().filter(|m| m["role"] == "tool").count();
    let scripted_goal = fake.scripted_goal.lock().unwrap().clone();
    let message = if goal_definition {
        let objective = match &scripted_goal {
            Some((goal, _)) => goal.as_str(),
            None if *fake.heartbeat_action.lock().unwrap() == "organize" => {
                "读取工作空间现状并整理摘要"
            }
            None => "主动向用户分享一个简短、有依据的观察",
        };
        let mut proposal = fake
            .draft_basis
            .lock()
            .unwrap()
            .clone()
            .unwrap_or(json!({"recipient":null}));
        proposal["objective"] = json!(objective);
        json!({"role":"assistant","content":proposal.to_string()})
    } else if loop_fixture && body["tools"].is_array() && tool_count < 3 {
        let (name, args) = match tool_count {
            0 => ("Write", json!({"path":"loop.txt","content":"before\n"})),
            1 => (
                "Bash",
                json!({"command":"sed -i '' 's/before/after/' loop.txt"}),
            ),
            _ => ("Read", json!({"path":"loop.txt"})),
        };
        json!({"role":"assistant","reasoning_content":format!("reasoning-preserve-{tool_count}"),"content":null,"tool_calls":[{"id":format!("loop-{tool_count}"),"type":"function","function":{"name":name,"arguments":args.to_string()}}]})
    } else if loop_fixture && tool_count >= 3 {
        json!({"role":"assistant","content":"loop.txt 已修改并读取验证为 after。"})
    } else if !loop_fixture
        && body["tools"].as_array().is_some_and(|ts| {
            ts.iter()
                .any(|t| t["function"]["name"] == "Browser" || t["function"]["name"] == "Read")
        })
        && *fake.heartbeat_action.lock().unwrap() == "organize"
        && !tool_reply
    {
        json!({"role":"assistant","tool_calls":[{"id":"inspect","type":"function","function":{"name":"Read","arguments":"{\"path\":\"fixture.txt\"}"}}]})
    } else if skill_fixture && body["tools"].is_array() {
        json!({"role":"assistant","tool_calls":[{"id":"skill_fixture","type":"function","function":{"name":"SkillSave","arguments":json!({"name":"verified-output","description":"Validate actual outputs","instructions":"Read output, compare to expectations, report mismatches and stop on errors.","source_ids":["skill-guidance"]}).to_string()}}]})
    } else if (workspace_fixture && body["tools"].is_array() && !tool_reply)
        || body["model"] == "unexpected-tool-fixture"
    {
        json!({"role":"assistant","content":null,"tool_calls":[{"id":"tool_fixture","type":"function","function":{"name":"Write","arguments":"{\"path\":\"fixture.txt\",\"content\":\"tool pipeline works\"}"}}]})
    } else if remember && body.get("tools").is_some() && !tool_reply {
        json!({"role":"assistant","content":null,"tool_calls":[{"id":"call_fixture_1","type":"function","function":{"name":"remember","arguments":"{\"content\":\"用户喜欢简洁的回答。\"}"}}]})
    } else if schema == Some("appraisal") {
        json!({"role":"assistant","content":json!({"benefit":0.96,"novelty":0.95,"interruption":0.02,"interest":0.9,"goal_congruence":0.85,"surprise":0.5,"evidence_sufficient":0.96}).to_string()})
    } else if body["model"] == "empty" {
        json!({"role":"assistant","content":""})
    } else if let Some((_, result)) = scripted_goal {
        json!({"role":"assistant","content":result})
    } else {
        json!({"role":"assistant","content":"这是本地契约测试生成的结果。"})
    };
    Json(json!({"id":"fixture","model":"fixture-model","choices":[{"message":message,"finish_reason":"stop"}],"usage":{"total_tokens":42,"cost":0.00001}})).into_response()
}
async fn fake_jev(
    State(fake): State<Arc<Fake>>,
    headers: axum::http::HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    assert_eq!(headers["authorization"], format!("Bearer {TEST_KEY}"));
    assert!(data::is_jev_model(body["model"].as_str().unwrap()));
    for field in ["messages", "stream", "temperature", "max_tokens"] {
        assert!(body.get(field).is_none());
    }
    fake.requests.lock().unwrap().push(body.clone());
    if body["state"]["transport_fixture"] == true
        && fake.jev_transient.fetch_add(1, Ordering::SeqCst) == 0
    {
        fake.entered.notify_one();
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({"error":"temporary fixture"})),
        )
            .into_response();
    }
    if body["state"]["disabled_fixture"] == true {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({"error":{"message":"System One endpoint is disabled"}})),
        )
            .into_response();
    }
    let override_next = fake.jev_next.lock().unwrap().clone();
    if override_next == "malformed" {
        return Json(json!({"answers":{"next":{"type":"choice","choice":"launch_shell"}}}))
            .into_response();
    }
    let mut answers = serde_json::Map::new();
    for (name, q) in body["questions"].as_object().unwrap() {
        let a = if q["type"] == "noul" {
            json!({"type":"noul","noul":if name=="interruption"{0.02}else{0.96}})
        } else {
            let criteria = q["criteria"].as_object().unwrap();
            let heartbeat_action = fake.heartbeat_action.lock().unwrap().clone();
            let selected = if name.starts_with("context_") {
                if name == "context_2"
                    && body["state"].to_string().contains("context-select-fixture")
                {
                    "omit"
                } else {
                    "include"
                }
            } else if name.starts_with("attention_") {
                "hold"
            } else if ["long_term", "medium_term", "short_term"].contains(&name.as_str()) {
                if body["state"]["existing_prose"][name]
                    .as_str()
                    .unwrap_or("")
                    .contains("preserve-fixture")
                {
                    "keep"
                } else {
                    "revise"
                }
            } else if name == "goal" {
                "adopt"
            } else if criteria.contains_key("increase") && criteria.contains_key("decrease") {
                if *fake.tree_signal.lock().unwrap() == "increase" {
                    "increase"
                } else {
                    "keep"
                }
            } else if criteria.contains_key("intent_0") {
                if *fake.tree_intention.lock().unwrap() == "no_action" {
                    "no_action"
                } else {
                    "intent_0"
                }
            } else if name == "mode" && criteria.contains_key("communicate") {
                if body["state"].to_string().contains("code-loop-fixture")
                    || body["state"]["context"]["latest_user_request"]
                        .as_str()
                        .is_some_and(|s| s.contains("workspace-tool-fixture"))
                {
                    "code"
                } else if criteria.contains_key("no_action") {
                    if *fake.tree_intention.lock().unwrap() == "no_action" {
                        "no_action"
                    } else {
                        match heartbeat_action.as_str() {
                            "message" => "communicate",
                            "draft" => "draft",
                            "organize" | "explore" => "explore",
                            _ => "no_action",
                        }
                    }
                } else {
                    "communicate"
                }
            } else if name == "progress" && criteria.contains_key("complete") {
                if body["state"]["candidate_result"] == "unsupported-text-fixture" {
                    "blocked"
                } else {
                    "complete"
                }
            } else if criteria.contains_key("explore") {
                match heartbeat_action.as_str() {
                    "message" => "message",
                    "organize" => "continue_interest",
                    "explore" => "explore",
                    _ => "no_action",
                }
            } else if criteria.contains_key("organize") {
                if heartbeat_action.is_empty() {
                    "wait"
                } else {
                    heartbeat_action.as_str()
                }
            } else if criteria.contains_key("review_memory") {
                "review_memory"
            } else if criteria.contains_key("supersede") {
                if body["state"].to_string().contains("correction-fixture") {
                    "supersede"
                } else {
                    "keep"
                }
            } else if criteria.contains_key("adopt_concise") {
                if body["state"]["latest_user_message"]
                    .as_str()
                    .unwrap_or("")
                    .contains("adaptive-concise")
                {
                    "adopt_concise"
                } else if body["state"]["latest_user_message"]
                    .as_str()
                    .unwrap_or("")
                    .contains("adaptive-observe")
                {
                    "observe_detailed"
                } else {
                    "keep"
                }
            } else if criteria.contains_key("execute") {
                if body["state"].to_string().contains("reject-tool-fixture") {
                    "skip"
                } else {
                    "execute"
                }
            } else if criteria.contains_key("keep") {
                "keep"
            } else if name.starts_with('m') && criteria.contains_key("discard") {
                if body["state"].to_string().contains("discard-fixture") {
                    "discard"
                } else {
                    "user_note"
                }
            } else if criteria.contains_key("curiosity_question") {
                "curiosity_question"
            } else if criteria.contains_key("speak") {
                "speak"
            } else if criteria.contains_key("reminder") {
                "task"
            } else if criteria.contains_key("unclear") {
                "0"
            } else if override_next == "search_memory"
                && body["state"]["executed_steps"]
                    .to_string()
                    .contains("search_memory")
            {
                "reply"
            } else if !override_next.is_empty() {
                override_next.as_str()
            } else if criteria.contains_key("notify") {
                "notify"
            } else {
                "reply"
            };
            let probabilities: serde_json::Map<String, Value> = criteria
                .keys()
                .map(|key| (key.clone(), json!(if key == selected { 1.0 } else { 0.0 })))
                .collect();
            json!({"type":"choice","choice":selected,"probabilities":probabilities,"confidence":1.0})
        };
        answers.insert(name.clone(), a);
    }
    Json(json!({"model":body["model"],"answers":answers,"usage":{"total_tokens":24}}))
        .into_response()
}
struct Harness {
    dir: TempDir,
    app: Arc<App>,
    fake: Arc<Fake>,
    server: tokio::task::JoinHandle<()>,
}
impl Harness {
    async fn new() -> Self {
        let fake = Arc::new(Fake::default());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let routes = Router::new()
            .route("/chat/completions", post(fake_completion))
            .route("/systemone", post(fake_jev))
            .route(
                "/models",
                get(|headers: axum::http::HeaderMap| async move {
                    assert_eq!(
                        headers.get("authorization").unwrap(),
                        format!("Bearer {TEST_KEY}").as_str()
                    );
                    Json(json!({"data":[{"id":"gpt-5.4-mini","object":"model"}]}))
                }),
            )
            .with_state(fake.clone());
        let server = tokio::spawn(async move {
            axum::serve(listener, routes).await.unwrap();
        });
        let dir = tempfile::tempdir().unwrap();
        let db = Arc::new(Database::open(&dir.path().join("app.sqlite")).unwrap());
        db.lock().execute("UPDATE agent_drive SET payload=? WHERE id=1",[json!({"status":"active","objective":"fixture useful progress","success_criteria":"fixture delivered","next_step":"share fixture result"}).to_string()]).unwrap();
        let config = Settings {
            api_key: TEST_KEY.into(),
            ..Settings::default()
        };
        db.save_settings(&config).unwrap();
        let provider = Arc::new(
            OpenRouter::with_endpoint(
                Arc::new(RwLock::new(config.clone())),
                db.clone(),
                format!("http://{addr}"),
            )
            .unwrap(),
        );
        let mind = Runtime::spawn_with_timeout(
            Store::open(
                dir.path().join("mind.sqlite"),
                Persona::default(),
                data::now(),
            )
            .unwrap(),
            provider.clone(),
            Arc::new(SystemClock),
            Duration::from_secs(10),
        )
        .unwrap();
        mind.set_guards(config.guards).await.unwrap();
        db.lock().execute_batch("CREATE TABLE IF NOT EXISTS workspace_events(id TEXT PRIMARY KEY,created_at INTEGER NOT NULL,payload TEXT NOT NULL)").unwrap();
        let app = Arc::new(App {
            workspace: Arc::new(
                crate::workspace::Workspace::new(&dir.path().join("workspace")).unwrap(),
            ),
            db,
            router: provider,
            mind,
            token: "test-session-token".into(),
            port: 4317,
            epoch: AtomicU64::new(0),
            dialogue_epoch: AtomicU64::new(0),
            control: Mutex::new(()),
            dialogue: Arc::new(Semaphore::new(1)),
            cancel_signal: tokio::sync::watch::channel(0).0,
        });
        crate::bootstrap::init(&app).unwrap();
        crate::heartbeat::init(&app).unwrap();
        crate::feishu::init(&app).unwrap();
        Self {
            dir,
            app,
            fake,
            server,
        }
    }
    async fn request(&self, method: &str, path: &str, body: Value) -> (StatusCode, Value) {
        let request = axum::http::Request::builder()
            .method(method)
            .uri(path)
            .header("host", "127.0.0.1:4317")
            .header("x-yourself-token", &self.app.token)
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let response = app_router(self.app.clone()).oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(json!(String::from_utf8_lossy(&bytes))),
        )
    }
    async fn wait_chat(&self) {
        tokio::time::timeout(Duration::from_secs(4), async {
            while self.app.dialogue.available_permits() == 0 {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .unwrap();
    }
    async fn close(self) {
        self.app.mind.shutdown().await.unwrap();
        self.server.abort();
    }
}
#[tokio::test]
async fn settings_redact_key_and_preserve_blank_updates() {
    let h = Harness::new().await;
    let (status, value) = h.request("GET", "/api/state", json!({})).await;
    assert_eq!(status, StatusCode::OK);
    assert!(!value.to_string().contains(TEST_KEY));
    assert_eq!(value["settings"]["has_key"], true);
    let mut update = h.app.router.config().public();
    update.as_object_mut().unwrap().remove("has_key");
    update.as_object_mut().unwrap().remove("profiles");
    update["api_key"] = json!("");
    assert_eq!(
        h.request("POST", "/api/settings", update).await.0,
        StatusCode::OK
    );
    assert_eq!(h.app.router.config().api_key, TEST_KEY);
    assert_eq!(h.app.db.settings().unwrap().api_key, TEST_KEY);
    h.close().await;
}
#[tokio::test]
async fn cross_origin_host_and_missing_session_are_rejected() {
    let h = Harness::new().await;
    for (host, origin, token, expected) in [
        (
            "evil.test:4317",
            None,
            Some("test-session-token"),
            StatusCode::FORBIDDEN,
        ),
        (
            "127.0.0.1:4317",
            Some("https://evil.test"),
            Some("test-session-token"),
            StatusCode::FORBIDDEN,
        ),
        ("127.0.0.1:4317", None, None, StatusCode::UNAUTHORIZED),
    ] {
        let mut request = axum::http::Request::builder()
            .uri("/api/state")
            .header("host", host);
        if let Some(o) = origin {
            request = request.header("origin", o);
        }
        if let Some(t) = token {
            request = request.header("x-yourself-token", t);
        }
        let response = app_router(h.app.clone())
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), expected);
    }
    h.close().await;
}
#[tokio::test]
async fn real_http_contract_chat_tools_and_idempotency() {
    let h = Harness::new().await;
    let request_id = data::id();
    let input = json!({"text":"请记住 remember-fixture","request_id":request_id});
    assert_eq!(
        h.request("POST", "/api/chat", input.clone()).await.0,
        StatusCode::OK
    );
    h.wait_chat().await;
    let messages = h.app.db.messages(20).unwrap();
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[1]["status"], "done");
    assert_eq!(h.app.db.memories().unwrap().len(), 1);
    assert_eq!(h.fake.calls.load(Ordering::SeqCst), 2);
    let duplicate = h.request("POST", "/api/chat", input).await.1;
    assert_eq!(duplicate["duplicate"], true);
    assert_eq!(h.fake.calls.load(Ordering::SeqCst), 2);
    assert_eq!(h.app.db.usage().unwrap()["tokens"], 84);
    h.close().await;
}
#[tokio::test]
async fn openrouter_dialogue_uses_local_search_without_provider_web_plugin() {
    let h = Harness::new().await;
    let mut config = h.app.router.config();
    config.web_search = true;
    *h.app.router.settings.write().unwrap() = config;
    assert_eq!(
        h.request(
            "POST",
            "/api/chat",
            json!({"text":"查找资料","request_id":data::id()})
        )
        .await
        .0,
        StatusCode::OK
    );
    h.wait_chat().await;
    {
        let requests = h.fake.requests.lock().unwrap();
        let dialogue = requests
            .iter()
            .find(|body| body["model"] == "openai/gpt-4.1-mini")
            .unwrap();
        assert!(dialogue.get("plugins").is_none());
        let tools = dialogue["tools"].as_array().unwrap();
        assert!(tools
            .iter()
            .any(|tool| tool["function"]["name"] == "Browser"));
        assert!(tools
            .iter()
            .any(|tool| tool["function"]["name"] == "WebSearch"));
    }
    h.close().await;
}

#[tokio::test]
async fn no_key_pause_and_budget_block_before_network() {
    let h = Harness::new().await;
    let mut config = h.app.router.config();
    config.api_key.clear();
    *h.app.router.settings.write().unwrap() = config.clone();
    assert_eq!(
        h.request(
            "POST",
            "/api/chat",
            json!({"text":"hi","request_id":data::id()})
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    config.api_key = TEST_KEY.into();
    config.guards.paused = true;
    *h.app.router.settings.write().unwrap() = config.clone();
    assert!(h
        .app
        .router
        .complete(&config.model, vec![], "test", None, None, false)
        .await
        .is_err());
    assert_eq!(h.fake.calls.load(Ordering::SeqCst), 0);
    config.guards.paused = false;
    config.daily_call_limit = 1;
    *h.app.router.settings.write().unwrap() = config.clone();
    assert!(h
        .app
        .router
        .complete(
            &config.model,
            vec![json!({"role":"user","content":"hi"})],
            "test",
            None,
            None,
            false
        )
        .await
        .is_ok());
    assert!(h
        .app
        .router
        .complete(&config.model, vec![], "test", None, None, false)
        .await
        .unwrap_err()
        .contains("上限"));
    assert_eq!(h.fake.calls.load(Ordering::SeqCst), 1);
    h.close().await;
}
#[tokio::test]
async fn error_key_redacted_credit_error_and_empty_response_are_actionable() {
    let h = Harness::new().await;
    for (model, expected) in [
        ("bad-key", "API Key"),
        ("no-money", "余额不足"),
        ("empty", "空内容"),
    ] {
        let error = h
            .app
            .router
            .complete(
                model,
                vec![json!({"role":"user","content":"hi"})],
                "test",
                None,
                None,
                false,
            )
            .await
            .unwrap_err();
        assert!(error.contains(expected));
        assert!(!error.contains(TEST_KEY));
    }
    assert!(!h
        .app
        .db
        .calls()
        .unwrap()
        .iter()
        .any(|c| c.to_string().contains(TEST_KEY)));
    h.close().await;
}
#[tokio::test]
async fn pause_during_generation_discards_result() {
    let h = Harness::new().await;
    h.app.router.settings.write().unwrap().model = "slow".into();
    h.request(
        "POST",
        "/api/chat",
        json!({"text":"慢一点","request_id":data::id()}),
    )
    .await;
    h.fake.entered.notified().await;
    assert_eq!(
        h.request("POST", "/api/pause", json!({"paused":true}))
            .await
            .0,
        StatusCode::OK
    );
    h.fake.release.notify_one();
    h.wait_chat().await;
    let messages = h.app.db.messages(10).unwrap();
    assert_eq!(messages[1]["status"], "failed");
    assert_eq!(messages[1]["content"], "");
    h.close().await;
}
#[tokio::test]
async fn work_reflection_and_local_outbox_complete_end_to_end() {
    let h = Harness::new().await;
    let mut config = h.app.router.config();
    config.guards.kinds[0].consent = true;
    config.guards.kinds[0].cooldown_ms = 0;
    *h.app.router.settings.write().unwrap() = config.clone();
    h.app.mind.set_guards(config.guards).await.unwrap();
    h.app
        .db
        .add_memory("user_note", "用户喜欢直接的交流。", &[])
        .unwrap();
    let key = h
        .app
        .db
        .create_job("reflection", "整理交流偏好", data::now())
        .unwrap();
    let job = h.app.db.claim_job().unwrap().unwrap();
    run_job(&h.app, &job).await.unwrap();
    assert_eq!(h.app.db.jobs().unwrap()[0]["status"], "done");
    assert_eq!(h.app.db.memories().unwrap().len(), 2);
    let messages = h.app.db.messages(10).unwrap();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0]["mode"], "proactive");
    h.app
        .db
        .deliver(&format!("job-{key}"), "duplicate", &key)
        .unwrap();
    assert_eq!(h.app.db.messages(10).unwrap().len(), 1);
    assert!(h
        .fake
        .requests
        .lock()
        .unwrap()
        .iter()
        .any(|r| r.pointer("/response_format/json_schema/name") == Some(&json!("appraisal"))));
    h.close().await;
}
#[tokio::test]
async fn deleting_memory_cascades_derived_outputs_and_runtime_evidence() {
    let h = Harness::new().await;
    let memory = h
        .app
        .db
        .add_memory("user_note", "请删除的秘密", &[])
        .unwrap();
    let job_id = h.app.db.create_job("task", "整理", data::now()).unwrap();
    let job = h.app.db.claim_job().unwrap().unwrap();
    run_job(&h.app, &job).await.unwrap();
    assert_eq!(h.app.mind.decisions().await.unwrap().len(), 1);
    let reflection = h
        .app
        .db
        .add_memory("reflection", "派生摘要", std::slice::from_ref(&memory))
        .unwrap();
    let reply = h.app.db.begin_chat(&data::id(), "hi").unwrap().unwrap();
    h.app
        .db
        .complete_chat(&reply, "派生回答", &[reflection])
        .unwrap();
    let response = h
        .request("DELETE", &format!("/api/memories/{memory}"), json!({}))
        .await;
    assert_eq!(response.0, StatusCode::OK, "{}", response.1);
    assert!(h.app.db.memories().unwrap().is_empty());
    assert!(!h
        .app
        .db
        .messages(10)
        .unwrap()
        .iter()
        .any(|m| m["id"] == reply));
    assert_eq!(
        h.app
            .db
            .jobs()
            .unwrap()
            .iter()
            .find(|j| j["id"] == job_id)
            .unwrap()["status"],
        "cancelled"
    );
    assert!(h.app.mind.decisions().await.unwrap().is_empty());
    h.close().await;
}
#[tokio::test]
async fn scheduled_jobs_and_recurring_goal_survive_restart_without_busy_loop() {
    let h = Harness::new().await;
    let mut config = h.app.router.config();
    config.exploration_goal = "研究叙事方法".into();
    config.exploration_interval_minutes = 30;
    h.app.db.schedule_exploration(&config).unwrap();
    h.app.db.schedule_exploration(&config).unwrap();
    assert_eq!(h.app.db.jobs().unwrap().len(), 1);
    let job = h.app.db.claim_job().unwrap().unwrap();
    h.app
        .db
        .finish_job(job["id"].as_str().unwrap(), "done", &[])
        .unwrap();
    h.app.db.schedule_exploration(&config).unwrap();
    assert_eq!(h.app.db.jobs().unwrap().len(), 1);
    h.app
        .db
        .create_job("reminder", "稍后", data::now() + 60_000)
        .unwrap();
    assert!(h.app.db.claim_job().unwrap().is_none());
    let path = h.dir.path().join("app.sqlite");
    h.app.mind.shutdown().await.unwrap();
    h.server.abort();
    drop(h.app);
    let reopened = Database::open(&path).unwrap();
    assert_eq!(reopened.jobs().unwrap().len(), 2);
}
#[test]
fn restart_marks_ambiguous_calls_and_interrupted_work_without_retry() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("app.sqlite");
    let db = Database::open(&path).unwrap();
    db.begin_chat(&data::id(), "user request").unwrap();
    db.create_job("task", "work", data::now()).unwrap();
    db.claim_job().unwrap();
    db.reserve_call("work", "fixture", 10).unwrap();
    drop(db);
    let db = Database::open(&path).unwrap();
    assert_eq!(db.messages(10).unwrap()[1]["status"], "failed");
    assert_eq!(db.jobs().unwrap()[0]["status"], "failed");
    assert_eq!(db.calls().unwrap()[0]["status"], "unknown");
    assert!(db.claim_job().unwrap().is_none());
}

#[tokio::test]
async fn cancellation_releases_turn_and_marks_unreceipted_call_unknown() {
    let h = Harness::new().await;
    h.app.router.settings.write().unwrap().model = "slow".into();
    h.request(
        "POST",
        "/api/chat",
        json!({"text":"cancel fixture","request_id":data::id()}),
    )
    .await;
    h.fake.entered.notified().await;
    assert_eq!(
        h.request("POST", "/api/chat/cancel", json!({})).await.0,
        StatusCode::OK
    );
    h.wait_chat().await;
    assert_eq!(h.app.db.calls().unwrap()[0]["status"], "unknown");
    assert_eq!(h.app.db.messages(10).unwrap()[1]["status"], "failed");
    h.fake.release.notify_one();
    h.app.router.settings.write().unwrap().model = "fixture".into();
    assert_eq!(
        h.request(
            "POST",
            "/api/chat",
            json!({"text":"next turn","request_id":data::id()})
        )
        .await
        .0,
        StatusCode::OK
    );
    h.wait_chat().await;
    assert_eq!(h.app.db.messages(10).unwrap()[3]["status"], "done");
    h.close().await;
}

#[tokio::test]
async fn unfinished_erasure_is_recovered_before_runtime_start() {
    let h = Harness::new().await;
    let memory = h
        .app
        .db
        .add_memory("user_note", "private fixture", &[])
        .unwrap();
    h.app
        .db
        .create_job("task", "summarize", data::now())
        .unwrap();
    run_job(&h.app, &h.app.db.claim_job().unwrap().unwrap())
        .await
        .unwrap();
    h.app
        .db
        .forget_memory(&memory, &h.app.workspace.root)
        .unwrap();
    assert!(!h.app.db.pending_erasure().unwrap().is_empty());
    let path = h.dir.path().to_path_buf();
    h.app.mind.shutdown().await.unwrap();
    h.server.abort();
    drop(h.app);
    let restarted = App::open(&path, 4317).await.unwrap();
    assert!(restarted.db.pending_erasure().unwrap().is_empty());
    assert!(restarted.mind.decisions().await.unwrap().is_empty());
    restarted.mind.shutdown().await.unwrap();
}

#[test]
fn web_citations_preserve_sources_and_reject_unsafe_url_schemes() {
    let output = json!({"choices":[{"message":{"content":"研究结论。","annotations":[
        {"type":"url_citation","url_citation":{"title":"官方来源","url":"https://example.com/research"}},
        {"type":"url_citation","url_citation":{"title":"invalid","url":"javascript:alert(1)"}}
    ]}}]});
    let text = openrouter::content(&output).unwrap();
    assert!(text.contains("https://example.com/research"));
    assert!(!text.contains("javascript:"));
}

#[tokio::test]
async fn teamorouter_credentials_are_isolated_and_persisted() {
    let h = Harness::new().await;
    let mut update = h.app.router.config().public();
    update.as_object_mut().unwrap().remove("has_key");
    update.as_object_mut().unwrap().remove("profiles");
    update["provider"] = json!("teamorouter");
    update["model"] = json!("gpt-5.4-mini");
    update["decision_model"] = json!("gpt-5.4-mini");
    update["api_key"] = json!("");
    assert_eq!(
        h.request("POST", "/api/settings", update.clone()).await.0,
        StatusCode::OK
    );
    assert!(h.app.router.config().active_key().is_empty());
    assert!(h
        .app
        .router
        .complete("gpt-5.4-mini", vec![], "test", None, None, false)
        .await
        .is_err());
    assert_eq!(h.fake.calls.load(Ordering::SeqCst), 0);
    update["api_key"] = json!(TEST_KEY);
    assert_eq!(
        h.request("POST", "/api/settings", update.clone()).await.0,
        StatusCode::OK
    );
    let result = h
        .app
        .router
        .complete(
            "gpt-5.4-mini",
            vec![],
            "test",
            Some(openrouter::json_format("appraisal", json!({}))),
            Some(json!([])),
            true,
        )
        .await;
    assert!(result.is_ok());
    let body = h.fake.requests.lock().unwrap()[0].clone();
    assert!(body.get("provider").is_none());
    assert!(body.get("plugins").is_none());
    assert!(body.get("response_format").is_some());
    assert!(body.get("tools").is_some());
    assert_eq!(
        h.app.router.models().await.unwrap()["models"][0]["id"],
        "gpt-5.4-mini"
    );
    assert_eq!(h.app.db.settings().unwrap().teamorouter.api_key, TEST_KEY);
    assert!(!h
        .app
        .router
        .config()
        .public()
        .to_string()
        .contains(TEST_KEY));
    update["clear_key"] = json!(true);
    assert_eq!(
        h.request("POST", "/api/settings", update).await.0,
        StatusCode::OK
    );
    assert!(h.app.router.config().teamorouter.api_key.is_empty());
    assert_eq!(h.app.router.config().api_key, TEST_KEY);
    h.close().await;
}

#[test]
fn legacy_settings_keep_openrouter_and_provider_endpoints_are_fixed() {
    let s: Settings = serde_json::from_value(
        json!({"api_key":TEST_KEY,"model":"original","decision_model":"judge"}),
    )
    .unwrap();
    assert!(s.provider == data::Provider::Openrouter);
    assert_eq!(s.active_model(), "original");
    assert_eq!(s.active_key(), TEST_KEY);
    assert!(s.teamorouter.api_key.is_empty());
    assert_eq!(
        data::Provider::Teamorouter.endpoint(),
        "https://api.teamorouter.com/v1"
    );
}

#[tokio::test]
async fn versioned_jev_round_trips_through_settings_batches_and_receipts() {
    let h = Harness::new().await;
    let mut update = h.app.router.config().public();
    update.as_object_mut().unwrap().remove("has_key");
    update.as_object_mut().unwrap().remove("profiles");
    update["provider"] = json!("teamorouter");
    update["model"] = json!("deepseek-flash");
    update["api_key"] = json!(TEST_KEY);
    let mut questions = json!({});
    for i in 0..5 {
        questions[format!("question_{i}")] =
            crate::jev::choice("Reply now?", json!({"reply":"yes","wait":"no"}));
    }
    for model in [data::DEFAULT_JEV_MODEL, "jev-1.13.0", "jev"] {
        update["decision_model"] = json!(model);
        assert_eq!(
            h.request("POST", "/api/settings", update.clone()).await.0,
            StatusCode::OK
        );
        let saved = h.app.db.settings().unwrap();
        assert!(saved.uses_jev());
        assert_eq!(saved.active_decision_model(), model);
        let result = h
            .app
            .router
            .system_one(
                json!("A synthetic observation."),
                questions.clone(),
                "test_version",
            )
            .await
            .unwrap();
        assert_eq!(result["answers"].as_object().unwrap().len(), 5);
        assert_eq!(result["model"], model);
        let requests = std::mem::take(&mut *h.fake.requests.lock().unwrap());
        assert_eq!(requests.len(), 2);
        assert!(requests
            .iter()
            .all(|r| r["model"] == model && r["questions"].is_object()));
        let calls = h.app.db.calls().unwrap();
        assert!(calls[..2].iter().all(|c| c["model"] == model
            && c["purpose"] == "test_version"
            && c["status"] == "done"));
    }
    assert_eq!(h.fake.calls.load(Ordering::SeqCst), 0);
    h.close().await;
}

#[test]
fn versioned_jev_only_works_as_a_teamorouter_decision_model() {
    let mut config = Settings::default();
    assert_eq!(config.teamorouter.decision_model, "jev-1.14.0");
    config.decision_model = data::DEFAULT_JEV_MODEL.to_owned();
    assert!(config.validate().is_err());
    config.provider = data::Provider::Teamorouter;
    assert!(config.validate().is_ok());
    for malformed in [
        "jev-",
        "jev-1",
        "jev-1..0",
        "jev-1.14.0.0",
        "jev-1.14.x",
        "JEV-1.14.0",
    ] {
        config.teamorouter.decision_model = malformed.into();
        assert!(!config.uses_jev());
        assert!(config.validate().is_err(), "{malformed}");
    }
    config.teamorouter.decision_model = "deepseek-flash".into();
    assert!(!config.uses_jev());
    assert!(config.validate().is_ok());
    config.teamorouter.model = data::DEFAULT_JEV_MODEL.into();
    assert!(config.validate().is_err());
}

async fn use_jev(h: &Harness) {
    let mut config = h.app.router.config();
    config.provider = data::Provider::Teamorouter;
    config.teamorouter.api_key = TEST_KEY.into();
    config.teamorouter.model = "deepseek-flash".into();
    config.teamorouter.decision_model = "jev".into();
    for k in &mut config.guards.kinds {
        k.consent = true;
    }
    h.app.db.save_settings(&config).unwrap();
    *h.app.router.settings.write().unwrap() = config.clone();
    h.app.mind.set_guards(config.guards).await.unwrap();
}
#[tokio::test]
async fn jev_native_routes_reply_to_deepseek_and_wait_is_silent() {
    let h = Harness::new().await;
    use_jev(&h).await;
    assert_eq!(
        h.request(
            "POST",
            "/api/chat",
            json!({"request_id":data::id(),"text":"你好"})
        )
        .await
        .0,
        StatusCode::OK
    );
    h.wait_chat().await;
    let requests = h.fake.requests.lock().unwrap().clone();
    assert_eq!(requests[0]["model"], "jev");
    assert_eq!(requests[1]["model"], "jev");
    assert_eq!(requests[2]["model"], "jev");
    let reply = requests
        .iter()
        .find(|r| r["model"] == "deepseek-flash")
        .unwrap();
    assert!(reply.get("tools").is_none());
    *h.fake.jev_next.lock().unwrap() = "wait".into();
    let before = h.fake.calls.load(Ordering::SeqCst);
    h.request(
        "POST",
        "/api/chat",
        json!({"request_id":data::id(),"text":"先不用回复"}),
    )
    .await;
    h.wait_chat().await;
    assert_eq!(h.fake.calls.load(Ordering::SeqCst), before);
    assert_eq!(
        h.app.db.messages(20).unwrap().last().unwrap()["status"],
        "skipped"
    );
    *h.fake.jev_next.lock().unwrap() = "malformed".into();
    h.request(
        "POST",
        "/api/chat",
        json!({"request_id":data::id(),"text":"坏判定"}),
    )
    .await;
    h.wait_chat().await;
    assert_eq!(h.fake.calls.load(Ordering::SeqCst), before);
    assert_eq!(
        h.app.db.messages(20).unwrap().last().unwrap()["status"],
        "failed"
    );
    h.close().await;
}
#[tokio::test]
async fn jev_selects_message_kind_and_appraises_via_native_api() {
    let h = Harness::new().await;
    use_jev(&h).await;
    h.app
        .db
        .create_job("research", "分析一个实际问题", data::now())
        .unwrap();
    let job = h.app.db.claim_job().unwrap().unwrap();
    run_job(&h.app, &job).await.unwrap();
    assert_eq!(
        h.app.db.plans().unwrap()[0]["plan"]["kind"],
        "curiosity_question"
    );
    assert_eq!(
        h.app
            .db
            .lock()
            .query_row("SELECT kind FROM notification_kinds", [], |r| r
                .get::<_, String>(0))
            .unwrap(),
        "curiosity_question"
    );
    assert!(h
        .fake
        .requests
        .lock()
        .unwrap()
        .iter()
        .any(|r| r["questions"]["benefit"]["type"] == "noul"));
    h.close().await;
}

#[tokio::test]
async fn jev_replans_after_tool_result_and_selected_kind_needs_consent() {
    let h = Harness::new().await;
    use_jev(&h).await;
    *h.fake.jev_next.lock().unwrap() = "search_memory".into();
    h.request(
        "POST",
        "/api/chat",
        json!({"request_id":data::id(),"text":"我平时喜欢简短回答 remember-fixture"}),
    )
    .await;
    h.wait_chat().await;
    assert_eq!(h.app.db.memories().unwrap().len(), 1);
    assert_eq!(
        h.app.db.messages(20).unwrap().last().unwrap()["status"],
        "done"
    );
    assert_eq!(h.app.db.plans().unwrap().len(), 2);
    let requests = h.fake.requests.lock().unwrap().clone();
    assert!(requests
        .iter()
        .filter(|r| r["model"] == "deepseek-flash")
        .all(|r| r.get("tools").is_none()));
    *h.fake.jev_next.lock().unwrap() = String::new();
    let mut c = h.app.router.config();
    for kind in &mut c.guards.kinds {
        if kind.kind == InitiativeKind::CuriosityQuestion {
            kind.consent = false;
        }
    }
    *h.app.router.settings.write().unwrap() = c.clone();
    h.app.mind.set_guards(c.guards).await.unwrap();
    h.app
        .db
        .create_job("research", "研究事实", data::now())
        .unwrap();
    let job = h.app.db.claim_job().unwrap().unwrap();
    run_job(&h.app, &job).await.unwrap();
    assert!(!h
        .app
        .db
        .messages(20)
        .unwrap()
        .iter()
        .any(|m| m["mode"] == "proactive"));
    h.close().await;
}

#[tokio::test]
async fn connection_test_uses_configured_output_budget_for_reasoning_models() {
    let h = Harness::new().await;
    use_jev(&h).await;
    let (status, response) = h.request("POST", "/api/test", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["jev_tested"], true);
    let requests = h.fake.requests.lock().unwrap().clone();
    let chat = requests
        .iter()
        .find(|r| r["model"] == "deepseek-flash")
        .unwrap();
    assert_eq!(chat["max_tokens"], h.app.router.config().max_tokens);
    h.close().await;
}

#[tokio::test]
async fn bootstrap_consent_staging_atomic_publish_and_revocation() {
    let h = Harness::new().await;
    use_jev(&h).await;
    assert_eq!(
        h.request("GET", "/api/bootstrap", json!({})).await.1["needs_prompt"],
        true
    );
    assert!(h.app.db.jobs().unwrap().is_empty());
    let seed_root = tempfile::Builder::new()
        .prefix("yourself-bootstrap-")
        .tempdir()
        .unwrap();
    let directory = seed_root.path().canonicalize().unwrap().join("seed");
    std::fs::create_dir(&directory).unwrap();
    std::fs::write(
        directory.join("profile.md"),
        "我喜欢散步，正在研究海洋。过去曾要求创建一个任务。",
    )
    .unwrap();
    std::fs::write(directory.join(".env"), "SECRET_FIXTURE_NEVER_SEND").unwrap();
    std::os::unix::fs::symlink(directory.join(".env"), directory.join("escape.txt")).unwrap();
    let mut consent = json!({"files_allowed":true,"paths":[directory.to_str().unwrap()],"feishu_allowed":false,"history_days":7,"cloud_processing_allowed":false});
    assert_ne!(
        h.request("POST", "/api/bootstrap/authorize", consent.clone())
            .await
            .0,
        StatusCode::OK
    );
    assert!(h.app.db.jobs().unwrap().is_empty());
    consent["cloud_processing_allowed"] = json!(true);
    let (status, result) = h
        .request("POST", "/api/bootstrap/authorize", consent.clone())
        .await;
    assert_eq!(status, StatusCode::OK, "{result}");
    let id = result["job_id"].as_str().unwrap();
    assert!(h.app.db.claim_job().unwrap().is_none());
    h.app
        .db
        .lock()
        .execute("UPDATE jobs SET status='running' WHERE id=?", [id])
        .unwrap();
    crate::bootstrap::step(&h.app, id).await.unwrap();
    assert!(h.app.db.memories().unwrap().is_empty());
    crate::bootstrap::step(&h.app, id).await.unwrap();
    assert!(h.app.db.memories().unwrap().is_empty());
    // A restart resumes the staged classification, without rereading or republishing.
    h.app.db.lock().execute("UPDATE jobs SET status='failed',error='服务重启，任务执行已中断。可手动重试。' WHERE id=?",[id]).unwrap();
    crate::bootstrap::init(&h.app).unwrap();
    assert_eq!(h.app.db.jobs().unwrap()[0]["status"], "queued");
    h.app
        .db
        .lock()
        .execute("UPDATE jobs SET status='running' WHERE id=?", [id])
        .unwrap();
    crate::bootstrap::step(&h.app, id).await.unwrap();
    assert_eq!(h.app.db.memories().unwrap().len(), 1);
    assert_eq!(h.app.db.jobs().unwrap().len(), 1); // Historical requests never become jobs.
    assert_eq!(h.app.db.jobs().unwrap()[0]["status"], "done");
    let public = crate::bootstrap::public(&h.app).unwrap();
    assert_eq!(public["runs"][0]["processed"], 1);
    assert!(!h
        .fake
        .requests
        .lock()
        .unwrap()
        .iter()
        .any(|r| r.to_string().contains("SECRET_FIXTURE_NEVER_SEND")));
    assert!(crate::bootstrap::step(&h.app, id).await.is_err());
    assert_eq!(h.app.db.memories().unwrap().len(), 1);
    let (_, second) = h.request("POST", "/api/bootstrap/authorize", consent).await;
    let second = second["job_id"].as_str().unwrap();
    h.app
        .db
        .lock()
        .execute("UPDATE jobs SET status='running' WHERE id=?", [second])
        .unwrap();
    crate::bootstrap::step(&h.app, second).await.unwrap();
    assert_eq!(
        h.request("POST", "/api/bootstrap/revoke", json!({"job_id":second}))
            .await
            .0,
        StatusCode::OK
    );
    assert!(crate::bootstrap::step(&h.app, second).await.is_err());
    assert_ne!(
        h.request("POST", &format!("/api/jobs/{second}/retry"), json!({}))
            .await
            .0,
        StatusCode::OK
    );
    let bytes: i64 = h
        .app
        .db
        .lock()
        .query_row(
            "SELECT COALESCE(SUM(length(body)),0) FROM bootstrap_chunks",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(bytes, 0);
    h.close().await;
}

#[tokio::test]
async fn jev_retention_discard_and_source_dedup_and_retrieval() {
    let h = Harness::new().await;
    use_jev(&h).await;
    let discarded = h
        .app
        .router
        .classify_memory("discard-fixture 临时闲聊", "live_user_message", json!([]))
        .await
        .unwrap();
    assert_eq!(
        h.app
            .db
            .store_classified("one", "测试来源", &discarded, &[])
            .unwrap(),
        0
    );
    let items = h
        .app
        .router
        .classify_memory("海洋保护是我长期研究的方向", "live_user_message", json!([]))
        .await
        .unwrap();
    assert_eq!(
        h.app
            .db
            .store_classified("two", "测试来源", &items, &[])
            .unwrap(),
        1
    );
    assert_eq!(
        h.app
            .db
            .store_classified("two", "测试来源", &items, &[])
            .unwrap(),
        0
    );
    for i in 0..30 {
        h.app
            .db
            .add_memory("user_note", &format!("无关内容 {i}"), &[])
            .unwrap();
    }
    let found = h.app.db.relevant_memories("海洋保护", 1).unwrap();
    assert_eq!(found[0]["content"], "海洋保护是我长期研究的方向");
    assert_eq!(found[0]["source"], "测试来源");
    h.close().await;
}

#[tokio::test]
async fn adaptive_profiles_observe_adopt_context_versions_and_restore() {
    let h = Harness::new().await;
    use_jev(&h).await;
    let updates = h
        .app
        .router
        .adapt_profiles("adaptive-observe", json!([]))
        .await
        .unwrap();
    h.app
        .db
        .commit_adaptation("observation-one", &updates)
        .unwrap();
    let p = h.app.db.adaptive_profiles().unwrap();
    assert_eq!(p["self"]["preferences"]["expression"], "balanced");
    assert_eq!(p["self"]["observations"]["expression"]["count"], 1);
    let original = p["self"]["version"].as_str().unwrap().to_owned();
    h.request(
        "POST",
        "/api/chat",
        json!({"request_id":data::id(),"text":"adaptive-concise 我希望我们以后都简洁直接地交流。"}),
    )
    .await;
    h.wait_chat().await;
    let p = h.app.db.adaptive_profiles().unwrap();
    assert_eq!(p["self"]["preferences"]["expression"], "concise");
    assert_eq!(p["user"]["preferences"]["expression"], "concise");
    assert!(p["self"]["observations"].get("expression").is_none());
    let (context, _) = h.app.dialogue_context().unwrap();
    assert!(context
        .iter()
        .any(|m| m["content"].as_str().unwrap_or("").contains("concise")));
    let requests = h.fake.requests.lock().unwrap().clone();
    assert!(requests
        .iter()
        .any(
            |r| r["state"]["adaptive_profiles"]["self"]["preferences"]["expression"] == "concise"
        ));
    let profiles = h
        .app
        .db
        .memories()
        .unwrap()
        .into_iter()
        .filter(|m| m["kind"] == "profile_self")
        .count();
    assert_eq!(profiles, 2);
    assert_eq!(
        h.request(
            "POST",
            &format!("/api/profiles/{original}/restore"),
            json!({})
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        h.app.db.adaptive_profiles().unwrap()["self"]["preferences"]["expression"],
        "balanced"
    );
    h.app
        .db
        .forget_memory(&original, &h.app.workspace.root)
        .unwrap();
    assert_eq!(
        h.app.db.adaptive_profiles().unwrap()["self"]["version"],
        Value::Null
    );
    h.close().await;
}

#[tokio::test]
async fn corrected_knowledge_preserves_history_but_excludes_stale_context() {
    let h = Harness::new().await;
    use_jev(&h).await;
    let old = h
        .app
        .db
        .add_memory("user_note", "我喜欢详细的回答", &[])
        .unwrap();
    let existing = h.app.db.relevant_memories("回答", 20).unwrap();
    let items = h
        .app
        .router
        .classify_memory(
            "correction-fixture 我现在更喜欢简短回答",
            "live_user_message",
            json!(existing),
        )
        .await
        .unwrap();
    assert_eq!(items[0].replaces, vec![old.clone()]);
    h.app
        .db
        .store_classified("new-correction", "实时对话", &items, &[])
        .unwrap();
    let current = h.app.db.relevant_memories("回答", 20).unwrap();
    assert!(!current.iter().any(|m| m["id"] == old));
    assert!(h
        .app
        .db
        .memories()
        .unwrap()
        .iter()
        .any(|m| m["id"] == old && m["superseded"] == true));
    h.close().await;
}

#[tokio::test]
async fn jev_does_not_retry_a_request_on_a_new_profile() {
    let h = Harness::new().await;
    use_jev(&h).await;
    let decide = h.app.router.system_one(
        json!({"transport_fixture":true}),
        json!({"next":crate::jev::choice("Test",json!({"reply":"Reply","wait":"Wait"}))}),
        "jev_plan",
    );
    let change = async {
        tokio::time::timeout(std::time::Duration::from_secs(5), h.fake.entered.notified())
            .await
            .unwrap();
        h.app
            .router
            .settings
            .write()
            .unwrap()
            .teamorouter
            .decision_model = data::DEFAULT_JEV_MODEL.into();
    };
    let (result, ()) = tokio::join!(decide, change);
    assert!(result.unwrap_err().contains("配置已变化"));
    assert_eq!(h.fake.jev_transient.load(Ordering::SeqCst), 1);
    assert_eq!(h.app.db.usage().unwrap()["calls"], 1);
    h.close().await;
}

#[tokio::test]
async fn jev_retries_temporary_failure_once_with_separate_receipts() {
    let h = Harness::new().await;
    use_jev(&h).await;
    let result = h
        .app
        .router
        .system_one(
            json!({"transport_fixture":true}),
            json!({"next":crate::jev::choice("Test",json!({"reply":"Reply","wait":"Wait"}))}),
            "jev_plan",
        )
        .await
        .unwrap();
    assert_eq!(result["answers"]["next"]["choice"], "reply");
    assert_eq!(h.fake.jev_transient.load(Ordering::SeqCst), 2);
    assert_eq!(h.app.db.usage().unwrap()["calls"], 2);
    let calls = h.app.db.calls().unwrap();
    assert!(calls.iter().any(|c| c["status"] == "failed"));
    assert!(calls.iter().any(|c| c["status"] == "done"));
    h.close().await;
}

#[tokio::test]
async fn heartbeat_due_wait_organization_and_disable_are_durable() {
    let h = Harness::new().await;
    use_jev(&h).await;
    let due = crate::heartbeat::public(&h.app).unwrap()["next_at"]
        .as_i64()
        .unwrap();
    crate::heartbeat::tick(&h.app, due - 1).await.unwrap();
    assert!(h.fake.requests.lock().unwrap().is_empty());
    crate::heartbeat::tick(&h.app, due).await.unwrap();
    assert_eq!(
        crate::heartbeat::public(&h.app).unwrap()["runs"][0]["action"],
        "no_action"
    );
    let before = h.fake.requests.lock().unwrap().len();
    crate::heartbeat::init(&h.app).unwrap();
    crate::heartbeat::tick(&h.app, due + 1).await.unwrap();
    assert_eq!(h.fake.requests.lock().unwrap().len(), before);
    *h.fake.heartbeat_action.lock().unwrap() = "organize".into();
    crate::heartbeat::tick(&h.app, due + 30 * 60000)
        .await
        .unwrap();
    let job = h.app.db.claim_job().unwrap().unwrap();
    assert_eq!(job["kind"], "self_review");
    run_job(&h.app, &job).await.unwrap();
    assert!(!h
        .app
        .db
        .messages(20)
        .unwrap()
        .iter()
        .any(|m| m["mode"] == "proactive"));
    let next = crate::heartbeat::public(&h.app).unwrap()["next_at"]
        .as_i64()
        .unwrap();
    crate::heartbeat::tick(&h.app, next).await.unwrap();
    let (status, _) = h
        .request(
            "POST",
            "/api/heartbeat",
            json!({"enabled":false,"interval_minutes":30,"public_topics":[]}),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert!(h.app.db.claim_job().unwrap().is_none());
    let before = h.fake.requests.lock().unwrap().len();
    crate::heartbeat::tick(&h.app, next + 99999999)
        .await
        .unwrap();
    assert_eq!(h.fake.requests.lock().unwrap().len(), before);
    h.close().await;
}
#[tokio::test]
async fn heartbeat_message_respects_contact_consent() {
    let h = Harness::new().await;
    use_jev(&h).await;
    *h.fake.heartbeat_action.lock().unwrap() = "message".into();
    let mut s = h.app.router.config();
    for k in &mut s.guards.kinds {
        k.consent = false;
    }
    *h.app.router.settings.write().unwrap() = s.clone();
    h.app.mind.set_guards(s.guards).await.unwrap();
    let due = crate::heartbeat::public(&h.app).unwrap()["next_at"]
        .as_i64()
        .unwrap();
    crate::heartbeat::tick(&h.app, due).await.unwrap();
    let job = h.app.db.claim_job().unwrap().unwrap();
    assert_eq!(job["kind"], "autonomous_message");
    run_job(&h.app, &job).await.unwrap();
    assert!(!h
        .app
        .db
        .messages(20)
        .unwrap()
        .iter()
        .any(|m| m["mode"] == "proactive"));
    h.close().await;
}
#[test]
fn encyclopedia_tool_keeps_sources_and_does_not_invent_results() {
    let value = json!({"query":{"pages":[{"pageid":123,"title":"知识","extract":"公开资料"}]}});
    let text = crate::heartbeat::parse_encyclopedia(&value).unwrap();
    assert!(text.contains("https://zh.wikipedia.org/?curid=123"));
    assert!(crate::heartbeat::parse_encyclopedia(&json!({})).is_err());
    assert!(crate::heartbeat::parse_encyclopedia(&json!({"error":{}})).is_err());
}

#[tokio::test]
async fn unlimited_contact_settings_preserve_key_and_no_cooldown() {
    let h = Harness::new().await;
    use_jev(&h).await;
    let mut update = h.app.router.config().public();
    update.as_object_mut().unwrap().remove("has_key");
    update.as_object_mut().unwrap().remove("profiles");
    update["api_key"] = Value::Null;
    for k in update["guards"]["kinds"].as_array_mut().unwrap() {
        k["consent"] = json!(true);
        k["daily_limit"] = json!(u32::MAX);
        k["cooldown_ms"] = json!(0);
    }
    assert_eq!(
        h.request("POST", "/api/settings", update).await.0,
        StatusCode::OK
    );
    assert!(h
        .app
        .db
        .settings()
        .unwrap()
        .guards
        .kinds
        .iter()
        .all(|p| p.consent && p.daily_limit == u32::MAX && p.cooldown_ms == 0));
    assert_eq!(h.app.router.config().active_key(), TEST_KEY);
    let due = crate::heartbeat::public(&h.app).unwrap()["next_at"]
        .as_i64()
        .unwrap();
    h.app
        .db
        .create_job("reminder", "未来提醒", due + 86400000)
        .unwrap();
    crate::heartbeat::tick(&h.app, due).await.unwrap();
    assert_eq!(
        crate::heartbeat::public(&h.app).unwrap()["runs"][0]["action"],
        "no_action"
    );
    h.close().await;
}

#[tokio::test]
async fn ai_cadence_clears_legacy_limits_and_settings_cannot_reintroduce_them() {
    let h = Harness::new().await;
    use_jev(&h).await;
    let mut s = h.app.router.config();
    s.enable_ai_cadence();
    *h.app.router.settings.write().unwrap() = s.clone();
    h.app.db.save_settings(&s).unwrap();
    let mut update = s.public();
    update.as_object_mut().unwrap().remove("has_key");
    update.as_object_mut().unwrap().remove("profiles");
    update["api_key"] = Value::Null;
    update["daily_call_limit"] = json!(1);
    update["guards"]["paused"] = json!(true);
    update["guards"]["quiet"] = json!(true);
    update["guards"]["ai_driven"] = json!(false);
    assert_eq!(
        h.request("POST", "/api/settings", update).await.0,
        StatusCode::OK
    );
    let s = h.app.router.config();
    assert!(s.guards.ai_driven);
    assert!(!s.guards.paused);
    assert!(!s.guards.quiet);
    assert_eq!(s.daily_call_limit, 0);
    for _ in 0..3 {
        h.app.db.reserve_call("fixture", "jev", 0).unwrap();
    }
    assert_eq!(h.app.db.usage().unwrap()["calls"], 3);
    assert_ne!(
        h.request("POST", "/api/pause", json!({"paused":true}))
            .await
            .0,
        StatusCode::OK
    );
    assert!(!h.app.router.config().guards.paused);
    h.close().await;
}

#[tokio::test]
async fn model_traces_capture_requests_failures_and_actual_jev_selection() {
    let h = Harness::new().await;
    let result = h
        .app
        .router
        .complete(
            "bad-key",
            vec![json!({"role":"user","content":TEST_KEY})],
            "connection_test",
            None,
            None,
            false,
        )
        .await;
    assert!(result.is_err());
    let calls = h.app.db.calls().unwrap();
    let id = calls[0]["id"].as_str().unwrap();
    let (status, trace) = h
        .request("GET", &format!("/api/calls/{id}"), json!({}))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(trace["http_status"], 401);
    assert!(trace["finished_at"].as_i64().is_some());
    assert!(!trace.to_string().contains(TEST_KEY));
    assert!(trace["request"]["messages"][0]["content"]
        .as_str()
        .unwrap()
        .ends_with("[已隐藏]"));
    assert!(trace["response"]["error"]["message"]
        .as_str()
        .unwrap()
        .contains("[已隐藏]"));
    use_jev(&h).await;
    let mut response = h
        .app
        .router
        .system_one(
            json!({"example":"context"}),
            json!({"next":crate::jev::choice("Test",json!({"reply":"Reply","wait":"Wait"}))}),
            "jev_plan",
        )
        .await
        .unwrap();
    // Execution logging must use caller order for ties, not map order or provider choice.
    response["answers"]["next"]["choice"] = json!("reply");
    response["answers"]["next"]["probabilities"] = json!({"reply":0.5,"wait":0.5});
    assert_eq!(
        crate::jev::selected_logged(&h.app.db, &response["answers"]["next"], &["wait", "reply"])
            .unwrap(),
        "wait"
    );
    let id = h.app.db.calls().unwrap()[0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let trace = h.app.db.call_trace(&id).unwrap();
    assert_eq!(trace["selections"]["next"]["selected"], "wait");
    assert_eq!(trace["request"]["state"]["example"], "context");
    assert!(trace["response"]["answers"]["next"].get("_trace").is_none());
    h.close().await;
}

#[test]
fn recent_hundred_traces_preserve_accounting_and_erase_context() {
    let dir = tempfile::tempdir().unwrap();
    let db = Database::open(&dir.path().join("traces.sqlite")).unwrap();
    let mut ids = vec![];
    for i in 0..105 {
        let id = db.reserve_call("test", "jev", 0).unwrap();
        db.trace_request(&id, "/systemone", &json!({"context":i}))
            .unwrap();
        db.finish_call(&id, None, None);
        ids.push(id);
    }
    let calls = db.calls().unwrap();
    assert_eq!(calls.len(), 100);
    assert_eq!(calls[0]["id"], ids[104]);
    assert_eq!(calls[99]["id"], ids[5]);
    assert_eq!(db.usage().unwrap()["calls"], 105);
    assert_eq!(db.call_trace(&ids[0]).unwrap()["available"], false);
    assert_eq!(db.call_trace(&ids[104]).unwrap()["available"], true);
    let memory = db.add_memory("user_note", "private", &[]).unwrap();
    db.forget_memory(&memory, dir.path()).unwrap();
    assert_eq!(db.call_trace(&ids[104]).unwrap()["available"], false);
    assert_eq!(db.calls().unwrap().len(), 100);
}

#[test]
fn usage_supports_native_jev_and_chat_and_backfills_saved_receipts() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("usage.sqlite");
    let db = Database::open(&path).unwrap();
    for (usage, expected) in [
        (json!({"input_tokens":5515,"output_tokens":40}), json!(5555)),
        (json!({"prompt_tokens":30,"completion_tokens":8}), json!(38)),
        (
            json!({"total_tokens":7,"input_tokens":4,"output_tokens":2}),
            json!(7),
        ),
        (json!({"input_tokens":20}), Value::Null),
        (json!({"input_tokens":0,"output_tokens":0}), json!(0)),
    ] {
        let id = db.reserve_call("test", "jev", 0).unwrap();
        db.finish_call(&id, Some(&usage), None);
        assert_eq!(db.calls().unwrap()[0]["tokens"], expected);
    }
    let id = db.reserve_call("legacy", "jev", 0).unwrap();
    db.trace_request(&id, "/systemone", &json!({})).unwrap();
    db.trace_response(
        &id,
        200,
        &json!({"usage":{"input_tokens":40,"output_tokens":2}}),
    );
    db.finish_call(&id, None, None);
    drop(db);
    let db = Database::open(&path).unwrap();
    assert_eq!(db.calls().unwrap()[0]["tokens"], 42);
}

#[tokio::test]
async fn jev_retries_connection_closed_before_response_and_records_cause() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let h = Harness::new().await;
    use_jev(&h).await;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        for attempt in 0..2 {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut bytes = vec![];
            loop {
                let mut buffer = [0; 4096];
                let n = stream.read(&mut buffer).await.unwrap();
                assert!(n > 0);
                bytes.extend_from_slice(&buffer[..n]);
                if let Some(end) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
                    let headers = String::from_utf8_lossy(&bytes[..end]);
                    let size = headers
                        .lines()
                        .find_map(|line| {
                            line.to_lowercase()
                                .strip_prefix("content-length:")
                                .and_then(|s| s.trim().parse::<usize>().ok())
                        })
                        .unwrap();
                    if bytes.len() >= end + 4 + size {
                        break;
                    }
                }
            }
            if attempt == 1 {
                let body=json!({"answers":{"next":{"probabilities":{"wait":1}}},"usage":{"input_tokens":10,"output_tokens":3}}).to_string();
                let response=format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",body.len(),body);
                stream.write_all(response.as_bytes()).await.unwrap();
            }
            stream.shutdown().await.unwrap();
        }
    });
    let router = OpenRouter::with_endpoint(
        h.app.router.settings.clone(),
        h.app.db.clone(),
        format!("http://{address}"),
    )
    .unwrap();
    let result = tokio::time::timeout(
        Duration::from_secs(10),
        router.system_one(
            json!({}),
            json!({"next":crate::jev::choice("Test",json!({"wait":"Wait"}))}),
            "transport_test",
        ),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(result["answers"]["next"]["probabilities"]["wait"], 1);
    let calls = h.app.db.calls().unwrap();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0]["status"], "done");
    assert_eq!(calls[0]["tokens"], 13);
    assert_eq!(calls[1]["status"], "failed");
    assert!(
        calls[1]["error"]
            .as_str()
            .unwrap()
            .starts_with("Jev 网络传输失败："),
        "{}",
        calls[1]["error"]
    );
    assert!(!calls[1]["error"].as_str().unwrap().contains(TEST_KEY));
    server.await.unwrap();
    h.close().await;
}

#[tokio::test]
async fn directory_bootstrap_exceeds_old_file_and_batch_limits_and_resumes() {
    let h = Harness::new().await;
    use_jev(&h).await;
    let root = tempfile::Builder::new()
        .prefix("yourself-large-import-")
        .tempdir()
        .unwrap();
    let directory = root.path().canonicalize().unwrap().join("seed");
    std::fs::create_dir(&directory).unwrap();
    for i in 0..145 {
        std::fs::write(
            directory.join(format!("{i}.txt")),
            format!("User preference evidence {i}"),
        )
        .unwrap();
    }
    let nested = directory.join("a/b/c/d/e/f/g/h");
    std::fs::create_dir_all(&nested).unwrap();
    std::fs::write(nested.join("deep.txt"), "deep context").unwrap();
    let (_,result)=h.request("POST","/api/bootstrap/authorize",json!({"files_allowed":true,"paths":[directory.to_str().unwrap(),directory.join("0.txt").to_str().unwrap()],"feishu_allowed":false,"history_days":7,"cloud_processing_allowed":true})).await;
    let id = result["job_id"].as_str().unwrap();
    h.app
        .db
        .lock()
        .execute("UPDATE jobs SET status='running' WHERE id=?", [id])
        .unwrap();
    crate::bootstrap::step(&h.app, id).await.unwrap();
    let first: i64 = h
        .app
        .db
        .lock()
        .query_row(
            "SELECT COUNT(*) FROM bootstrap_chunks WHERE job_id=?",
            [id],
            |r| r.get(0),
        )
        .unwrap();
    assert!(first > 0 && first < 146);
    h.app.db.lock().execute("UPDATE jobs SET status='failed',error='服务重启，任务执行已中断。可手动重试。' WHERE id=?",[id]).unwrap();
    crate::bootstrap::init(&h.app).unwrap();
    h.app
        .db
        .lock()
        .execute("UPDATE jobs SET status='running' WHERE id=?", [id])
        .unwrap();
    for _ in 0..20 {
        let loaded: bool = h
            .app
            .db
            .lock()
            .query_row(
                "SELECT loaded FROM bootstrap_runs WHERE job_id=?",
                [id],
                |r| r.get(0),
            )
            .unwrap();
        if loaded {
            break;
        }
        crate::bootstrap::step(&h.app, id).await.unwrap();
    }
    let total: i64 = h
        .app
        .db
        .lock()
        .query_row(
            "SELECT COUNT(*) FROM bootstrap_chunks WHERE job_id=?",
            [id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(total, 146); // overlap is deduplicated, deep directory is included.
    assert!(h.fake.requests.lock().unwrap().is_empty());
    crate::bootstrap::step(&h.app, id).await.unwrap();
    assert_eq!(
        crate::bootstrap::public(&h.app).unwrap()["runs"][0]["processed"],
        1
    );
    h.close().await;
}

#[tokio::test]
async fn hierarchical_context_keeps_persona_memory_and_chronology_distinct() {
    let h = Harness::new().await;
    let created = h.app.db.identity().unwrap()["created_at"].clone();
    h.app
        .db
        .add_memory("user_note", "remembered preference", &[])
        .unwrap();
    let (layers, refs) = h.app.loop_state().unwrap();
    assert_eq!(layers["persona"]["identity"]["created_at"], created);
    let identity = &layers["persona"]["identity"];
    assert_eq!(identity["kind"], "personal_agent");
    assert!(identity["record_time"]["created"].is_string());
    assert!(identity.get("human_age_years").is_none());
    assert_eq!(
        layers["long_term_memory"]["retrieved_memories"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert!(!refs.is_empty());
    assert!(layers["recent_interactions"].is_array());
    let (messages, _) = h.app.dialogue_context().unwrap();
    assert!(!messages[0]["content"]
        .as_str()
        .unwrap()
        .contains("不自行创建任务或循环"));
    assert_eq!(h.app.db.identity().unwrap()["created_at"], created);
    h.close().await;
}

#[tokio::test]
async fn autonomous_message_commits_chat_once_without_second_send_decision() {
    let h = Harness::new().await;
    use_jev(&h).await;
    let mut config = h.app.router.config();
    config.enable_ai_cadence();
    *h.app.router.settings.write().unwrap() = config;
    let id = h
        .app
        .db
        .create_job("autonomous_message", "主动问候", data::now())
        .unwrap();
    let job = h.app.db.claim_job().unwrap().unwrap();
    run_job(&h.app, &job).await.unwrap();
    let calls = h.app.db.calls().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0]["purpose"], "work");
    let messages = h.app.db.messages(20).unwrap();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0]["mode"], "proactive");
    assert_eq!(
        messages[0]["content"],
        h.app.db.jobs().unwrap()[0]["output"]
    );
    h.app
        .db
        .finish_autonomous_message(&id, "duplicate", &[])
        .unwrap();
    assert_eq!(h.app.db.messages(20).unwrap().len(), 1);
    let cancelled = h
        .app
        .db
        .create_job("autonomous_message", "取消的消息", data::now())
        .unwrap();
    h.app.db.cancel_job(&cancelled).unwrap();
    assert!(h
        .app
        .db
        .finish_autonomous_message(&cancelled, "must not send", &[])
        .is_err());
    assert_eq!(h.app.db.messages(20).unwrap().len(), 1);
    h.close().await;
}

#[tokio::test]
async fn ai_loop_sends_directly_without_creating_a_task_or_exposing_unsent_drafts() {
    let h = Harness::new().await;
    use_jev(&h).await;
    let mut config = h.app.router.config();
    config.enable_ai_cadence();
    *h.app.router.settings.write().unwrap() = config;
    let old = h
        .app
        .db
        .create_job("autonomous_message", "legacy draft", data::now())
        .unwrap();
    h.app.db.claim_job().unwrap().unwrap();
    h.app
        .db
        .finish_job(&old, "UNSENT_DRAFT_MUST_NOT_BECOME_CONVERSATION", &[])
        .unwrap();
    *h.fake.heartbeat_action.lock().unwrap() = "message".into();
    let due = crate::heartbeat::public(&h.app).unwrap()["next_at"]
        .as_i64()
        .unwrap();
    crate::heartbeat::tick(&h.app, due).await.unwrap();
    assert_eq!(h.app.db.jobs().unwrap().len(), 1); // Only the legacy fixture remains.
    assert_eq!(h.app.db.messages(10).unwrap()[0]["mode"], "proactive");
    let calls = h.app.db.calls().unwrap();
    assert_eq!(calls.len(), 4);
    assert!(calls.iter().any(|c| c["purpose"] == "jev_task_mode"));
    assert!(calls.iter().any(|c| c["purpose"] == "goal_execution"));
    assert!(!h.fake.requests.lock().unwrap().iter().any(|r| r
        .to_string()
        .contains("UNSENT_DRAFT_MUST_NOT_BECOME_CONVERSATION")));
    assert!(crate::heartbeat::public(&h.app).unwrap()["runs"][0]["job_id"].is_string());
    let goals = crate::execution::list(&h.app).unwrap();
    assert_eq!(goals[0]["status"], "done");
    assert!(std::path::Path::new(goals[0]["result_path"].as_str().unwrap()).is_file());
    assert_eq!(h.app.router.config().public()["primary_channel"], "feishu");
    h.close().await;
}

#[tokio::test]
async fn main_loop_organization_is_a_phase_not_a_separate_job() {
    let h = Harness::new().await;
    use_jev(&h).await;
    let mut c = h.app.router.config();
    c.enable_ai_cadence();
    *h.app.router.settings.write().unwrap() = c;
    *h.fake.heartbeat_action.lock().unwrap() = "organize".into();
    std::fs::write(h.app.workspace.root.join("fixture.txt"), "真实工作空间观察").unwrap();
    let due = crate::heartbeat::public(&h.app).unwrap()["next_at"]
        .as_i64()
        .unwrap();
    crate::heartbeat::tick(&h.app, due).await.unwrap();
    assert!(h.app.db.jobs().unwrap().is_empty());
    assert!(h.app.db.messages(10).unwrap().is_empty());
    assert_eq!(
        crate::heartbeat::public(&h.app).unwrap()["runs"][0]["action"],
        "explore"
    );
    assert!(h
        .app
        .db
        .calls()
        .unwrap()
        .iter()
        .any(|c| c["purpose"] == "goal_execution"));
    // Linux CI has no workspace OS sandbox, so Read fails closed and the goal blocks.
    let expected = if cfg!(target_os = "macos") {
        "done"
    } else {
        "blocked"
    };
    assert_eq!(
        crate::execution::list(&h.app).unwrap()[0]["status"],
        expected
    );
    h.close().await;
}

#[tokio::test]
async fn user_dialogue_completes_while_background_generation_is_waiting() {
    let h = Harness::new().await;
    use_jev(&h).await;
    let mut c = h.app.router.config();
    c.enable_ai_cadence();
    *h.app.router.settings.write().unwrap() = c;
    h.fake.slow_background.store(true, Ordering::SeqCst);
    *h.fake.heartbeat_action.lock().unwrap() = "message".into();
    let due = crate::heartbeat::public(&h.app).unwrap()["next_at"]
        .as_i64()
        .unwrap();
    let app = h.app.clone();
    let background = tokio::spawn(async move { crate::heartbeat::tick(&app, due).await });
    tokio::time::timeout(Duration::from_secs(3), h.fake.entered.notified())
        .await
        .unwrap();
    let (status, _) = h
        .request(
            "POST",
            "/api/chat",
            json!({"request_id":data::id(),"text":"独立对话测试"}),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    h.wait_chat().await;
    assert!(!background.is_finished());
    assert!(h
        .app
        .db
        .messages(10)
        .unwrap()
        .iter()
        .any(|m| m["role"] == "assistant" && m["mode"] == "chat" && m["status"] == "done"));
    h.fake.release.notify_one();
    assert!(background
        .await
        .unwrap()
        .unwrap_err()
        .contains("用户已发来新消息"));
    h.close().await;
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn workspace_parameters_require_jev_approval_before_execution() {
    let h = Harness::new().await;
    use_jev(&h).await;
    let rejected = crate::workspace::step(
        &h.app,
        json!({}),
        "workspace-tool-fixture reject-tool-fixture",
    )
    .await
    .unwrap();
    assert_eq!(rejected["executed"], false);
    assert!(!h.app.workspace.root.join("fixture.txt").exists());
    let accepted = crate::workspace::step(&h.app, json!({}), "workspace-tool-fixture")
        .await
        .unwrap();
    assert_eq!(accepted["result"]["success"], true, "{accepted}");
    assert_eq!(
        std::fs::read_to_string(h.app.workspace.root.join("fixture.txt")).unwrap(),
        "tool pipeline works"
    );
    let (context, _) = h.app.loop_state().unwrap();
    assert!(context["recent_tool_results_untrusted"]
        .to_string()
        .contains("fixture.txt"));
    h.close().await;
}

#[test]
fn wakeup_decision_view_bounds_long_history_without_losing_latest_feedback() {
    let source = json!({
        "persona":{"name":"test","preference":"be concise"},
        "long_term_memory":{"retrieved_memories":(0..20).map(|i|json!({"id":i,"content":"记忆".repeat(1200)})).collect::<Vec<_>>()},
        "recent_interactions":(0..24).map(|i|json!({"id":i,"content":if i==23 {"现在忙，请先整理自己的工作".into()} else {"历史对话".repeat(1000)}})).collect::<Vec<_>>(),
        "recent_work":[], "recent_tool_results_untrusted":[]
    });
    let view = crate::heartbeat::decision_context(source.clone());
    assert_eq!(view["persona"], source["persona"]);
    assert_eq!(
        view["recent_interactions"][7],
        source["recent_interactions"][23]
    );
    assert_eq!(view["long_term_memory"]["retrieved_memories"][0]["id"], 0);
    assert_eq!(view["recent_interactions"][0]["excerpt"], true);
    assert!(serde_json::to_vec(&view).unwrap().len() < 24_000);
    assert_eq!(source["recent_interactions"].as_array().unwrap().len(), 24);
}

#[tokio::test]
async fn dialogue_and_loop_share_memory_but_not_world_or_internal_work() {
    let h = Harness::new().await;
    h.app
        .db
        .add_memory("user_note", "SHARED_PREFERENCE", &[])
        .unwrap();
    h.app
        .db
        .lock()
        .execute(
            "INSERT INTO workspace_events VALUES('context-test',1,?)",
            [json!({"result":"PRIVATE_LOOP_DRAFT"}).to_string()],
        )
        .unwrap();
    let (state, _) = h.app.loop_state().unwrap();
    let (internal, _) = h.app.loop_context().unwrap();
    let (dialogue, refs) = h.app.dialogue_context().unwrap();
    let chat = serde_json::to_string(&dialogue).unwrap();
    assert!(chat.contains("SHARED_PREFERENCE"));
    assert!(state.to_string().contains("SHARED_PREFERENCE"));
    assert!(!refs.is_empty());
    assert!(state["world_context"].is_object());
    assert!(state["world_context"].get("role_setting").is_none());
    assert!(state.get("loop_opening").is_none());
    assert!(serde_json::to_string(&internal)
        .unwrap()
        .contains("SHARED_PREFERENCE"));
    assert!(state.to_string().contains("PRIVATE_LOOP_DRAFT"));
    for excluded in [
        "world_context",
        "daily_news",
        "hourly_hot_topics",
        "github_weekly",
        "PRIVATE_LOOP_DRAFT",
        "ongoing_goal",
        "recent_work",
    ] {
        assert!(!chat.contains(excluded), "dialogue leaked {excluded}");
    }
    h.close().await;
}

#[tokio::test]
async fn contact_history_does_not_limit_delivery() {
    let h = Harness::new().await;
    for i in 0..3 {
        h.app
            .db
            .deliver(&format!("energy-{i}"), "hello", "fixture")
            .unwrap();
    }
    assert_eq!(
        crate::drive::energy(&h.app.db).unwrap()["unanswered_proactive"],
        3
    );
    assert!(h
        .app
        .db
        .deliver("energy-four", "still allowed", "fixture")
        .is_ok());
    assert_eq!(
        h.app
            .db
            .messages(100)
            .unwrap()
            .iter()
            .filter(|m| m["mode"] == "proactive")
            .count(),
        4
    );
    // An actual incoming user message is the recovery event, including equal timestamps.
    h.app
        .db
        .lock()
        .execute(
            "INSERT INTO messages VALUES('energy-user','user','hello','done','chat',?,NULL,NULL)",
            [data::now()],
        )
        .unwrap();
    assert_eq!(
        crate::drive::energy(&h.app.db).unwrap()["unanswered_proactive"],
        0
    );
    h.app
        .db
        .deliver("energy-new", "next step", "fixture")
        .unwrap();
    assert_eq!(
        crate::drive::energy(&h.app.db).unwrap()["unanswered_proactive"],
        1
    );
    h.close().await;
}

#[tokio::test]
async fn main_loop_goal_is_jev_adopted_persistent_and_shared_with_dialogue() {
    let h = Harness::new().await;
    use_jev(&h).await;
    crate::drive::refresh(&h.app).await.unwrap();
    let goal = crate::drive::goal(&h.app.db).unwrap();
    assert_eq!(goal["long_term"], "I care about being reliable.");
    assert!(goal["medium_term"]
        .as_str()
        .unwrap()
        .contains("finish a useful fixture"));
    assert!(goal.get("status").is_none());
    let before = h.fake.requests.lock().unwrap().len();
    crate::drive::refresh(&h.app).await.unwrap();
    assert_eq!(h.fake.requests.lock().unwrap().len(), before);
    assert!(serde_json::to_string(&h.app.dialogue_context().unwrap().0)
        .unwrap()
        .contains("finish a useful fixture"));
    assert_eq!(
        h.app
            .db
            .lock()
            .query_row("SELECT COUNT(*) FROM goal_history", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        1
    );
    h.close().await;
}

#[tokio::test]
async fn disabled_jev_endpoint_reports_cause_without_immediate_retry() {
    let h = Harness::new().await;
    use_jev(&h).await;
    let before = h.fake.requests.lock().unwrap().len();
    let error = h
        .app
        .router
        .system_one(
            json!({"disabled_fixture":true}),
            json!({"action":crate::jev::choice("choose",json!({"yes":"yes","no":"no"}))}),
            "disabled_test",
        )
        .await
        .unwrap_err();
    assert!(error.contains("当前 TeamoRouter 路由"));
    assert_eq!(h.fake.requests.lock().unwrap().len(), before + 1);
    h.close().await;
}

#[tokio::test]
async fn attention_never_expires_prose_or_leaks_parameters_into_dialogue() {
    let h = Harness::new().await;
    use_jev(&h).await;
    crate::drive::refresh(&h.app).await.unwrap();
    let before = crate::drive::goal(&h.app.db).unwrap();
    let mut parameters = crate::attention::view(&h.app.db).unwrap();
    parameters["updated_at"] = json!(data::now() - 100_000 * 3_600_000_i64);
    h.app
        .db
        .lock()
        .execute(
            "UPDATE attention SET payload=? WHERE id=1",
            [parameters.to_string()],
        )
        .unwrap();
    crate::attention::advance(&h.app.db, data::now()).unwrap();
    assert_eq!(crate::drive::goal(&h.app.db).unwrap(), before);
    assert_eq!(
        crate::attention::view(&h.app.db).unwrap()["short_term"]["strength"],
        0.0
    );
    h.app
        .db
        .lock()
        .execute(
            "UPDATE agent_drive SET attempted_at=0,reviewed_event='' WHERE id=1",
            [],
        )
        .unwrap();
    crate::drive::refresh(&h.app).await.unwrap();
    assert_eq!(
        crate::attention::view(&h.app.db).unwrap()["short_term"]["strength"],
        0.0,
        "rewriting prose must not reset strength"
    );
    assert!(h.app.loop_state().unwrap().0["attention"].is_object());
    assert!(!serde_json::to_string(&h.app.dialogue_context().unwrap())
        .unwrap()
        .contains("decay_per_hour"));
    h.close().await;
}

#[tokio::test]
async fn learned_skills_require_real_sources_version_and_durable_records() {
    let h = Harness::new().await;
    let mut args = json!({"name":"validate-output","description":"Check an output before delivery","instructions":"## When\nAfter writing.\n## Steps\nRead output.\n## Verify\nCompare expected content; stop on mismatch.","source_ids":["missing"]});
    assert!(crate::skills::save(&h.app.db, &args).is_err());
    h.app
        .db
        .lock()
        .execute(
            "INSERT INTO workspace_events VALUES('failed-source',?,?)",
            rusqlite::params![
                data::now(),
                json!({"tool":"Bash","result":{"success":false}}).to_string()
            ],
        )
        .unwrap();
    args["source_ids"] = json!(["failed-source"]);
    assert!(crate::skills::save(&h.app.db, &args).is_err());
    h.app.db.lock().execute("INSERT INTO messages VALUES('guidance','user','Always read the output and compare it to expected content','done','chat',?,NULL,NULL)",[data::now()]).unwrap();
    args["source_ids"] = json!(["guidance"]);
    assert_eq!(crate::skills::save(&h.app.db, &args).unwrap()["version"], 1);
    assert_eq!(
        crate::skills::save(&h.app.db, &args).unwrap()["unchanged"],
        true
    );
    assert_eq!(
        crate::skills::sources(&h.app.db).unwrap()[0]["id"],
        "guidance"
    );
    args["instructions"]=json!("Read and compare output; stop and report actual mismatches. Never claim success without checking.");
    assert_eq!(crate::skills::save(&h.app.db, &args).unwrap()["version"], 2);
    assert_eq!(
        crate::skills::catalog(&h.app.db)
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        crate::skills::read(&h.app.db, "validate-output").unwrap()["version"],
        2
    );
    let path = h.dir.path().join("app.sqlite");
    // A separate read-only connection observes the committed durable version.
    let conn =
        rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap();
    assert_eq!(
        conn.query_row("SELECT MAX(version) FROM learned_skills", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        2
    );
    assert!(crate::workspace::definitions()
        .to_string()
        .contains("SkillSave"));
    h.close().await;
}

#[tokio::test]
async fn skill_learning_uses_exact_jev_approval_before_persistence() {
    let h = Harness::new().await;
    use_jev(&h).await;
    h.app.db.lock().execute("INSERT INTO messages VALUES('skill-guidance','user','Read and verify output before claiming success','done','chat',?,NULL,NULL)",[data::now()]).unwrap();
    let denied =
        crate::workspace::step(&h.app, json!({}), "learn-skill-fixture reject-tool-fixture")
            .await
            .unwrap();
    assert_eq!(denied["executed"], false);
    assert!(crate::skills::catalog(&h.app.db)
        .unwrap()
        .as_array()
        .unwrap()
        .is_empty());
    let accepted = crate::workspace::step(&h.app, json!({}), "learn-skill-fixture")
        .await
        .unwrap();
    assert_eq!(accepted["result"]["success"], true);
    assert_eq!(
        crate::skills::read(&h.app.db, "verified-output").unwrap()["version"],
        1
    );
    let requests = h.fake.requests.lock().unwrap().clone();
    let decision = requests
        .iter()
        .rev()
        .find(|r| r["state"]["proposed_tool"] == "SkillSave")
        .unwrap();
    assert_eq!(
        decision["state"]["skill_evidence"][0]["id"],
        "skill-guidance"
    );
    assert!(decision["state"]["exact_arguments"]["instructions"].is_string());
    h.close().await;
}

#[tokio::test]
async fn attention_world_evidence_changes_only_with_content() {
    let h = Harness::new().await;
    let (status, _) = h
        .request("POST", "/api/heartbeat", json!({"feeds":["news"]}))
        .await;
    assert_eq!(status, StatusCode::OK);
    crate::news::init(&h.app).unwrap();
    h.app
        .db
        .lock()
        .execute(
            "UPDATE daily_world SET payload=? WHERE id=1",
            [json!({"fetched_at":1,"headlines":["same title"]}).to_string()],
        )
        .unwrap();
    let first = crate::attention::world_revision(&h.app.db);
    h.app
        .db
        .lock()
        .execute(
            "UPDATE daily_world SET payload=? WHERE id=1",
            [json!({"fetched_at":2,"headlines":["same title"]}).to_string()],
        )
        .unwrap();
    assert_eq!(first, crate::attention::world_revision(&h.app.db));
    h.app
        .db
        .lock()
        .execute(
            "UPDATE daily_world SET payload=? WHERE id=1",
            [json!({"fetched_at":2,"headlines":["new title"]}).to_string()],
        )
        .unwrap();
    assert_ne!(first, crate::attention::world_revision(&h.app.db));
    h.close().await;
}

#[tokio::test]
async fn horizons_are_independently_reviewed_and_legacy_intentions_survive() {
    let h = Harness::new().await;
    let legacy = crate::drive::goal(&h.app.db).unwrap();
    assert!(legacy["medium_term"]
        .as_str()
        .unwrap()
        .contains("fixture useful progress"));
    assert!(legacy.get("objective").is_none());
    let prose = json!({"long_term":"preserve-fixture: I care about keeping promises.","medium_term":"preserve-fixture: I am learning patiently.","short_term":"I was thinking about yesterday."});
    h.app
        .db
        .lock()
        .execute(
            "UPDATE agent_drive SET payload=? WHERE id=1",
            [prose.to_string()],
        )
        .unwrap();
    use_jev(&h).await;
    crate::drive::refresh(&h.app).await.unwrap();
    let after = crate::drive::goal(&h.app.db).unwrap();
    assert_eq!(after["long_term"], prose["long_term"]);
    assert_eq!(after["medium_term"], prose["medium_term"]);
    assert_ne!(after["short_term"], prose["short_term"]);
    assert_eq!(after.as_object().unwrap().len(), 3);
    let parameters = crate::attention::view(&h.app.db).unwrap();
    assert!(
        parameters["long_term"]["stickiness"].as_f64().unwrap()
            > parameters["medium_term"]["stickiness"].as_f64().unwrap()
    );
    let requests = h.fake.requests.lock().unwrap().clone();
    let call = requests
        .iter()
        .find(|r| r["questions"]["long_term"].is_object())
        .unwrap();
    assert!(call["questions"]["long_term"]["instructions"]
        .as_str()
        .unwrap()
        .contains("major life events"));
    assert!(call["questions"].get("goal").is_none());
    h.close().await;
}

#[tokio::test]
async fn oversized_context_is_bounded_and_jev_selects_original_dialogue_material() {
    let h = Harness::new().await;
    use_jev(&h).await;
    let huge = "原始资料".repeat(9000);
    let state = json!({"conversation":[{"role":"system","content":huge},{"role":"user","content":"hello"}],"profiles":{"notes":huge}});
    let mut questions = json!({});
    for i in 0..21 {
        questions[format!("context_{i}")] =
            crate::jev::choice("Include?", json!({"include":"include","omit":"omit"}));
    }
    let result = h
        .app
        .router
        .system_one(state, questions, "oversized_fixture")
        .await
        .unwrap();
    assert_eq!(result["answers"].as_object().unwrap().len(), 21);
    let messages = vec![
        json!({"role":"system","content":"host policy"}),
        json!({"role":"system","content":huge}),
        json!({"role":"assistant","content":"irrelevant old topic"}),
        json!({"role":"user","content":"context-select-fixture"}),
    ];
    let selected = h
        .app
        .router
        .select_dialogue_context(messages.clone())
        .await
        .unwrap();
    assert_eq!(
        selected,
        vec![
            messages[0].clone(),
            messages[1].clone(),
            messages[3].clone()
        ]
    );
    for request in h
        .fake
        .requests
        .lock()
        .unwrap()
        .iter()
        .filter(|r| r["model"] == "jev")
    {
        assert!(request.to_string().len() <= crate::jev_window::MAX_BYTES);
        assert!(request["questions"].as_object().unwrap().len() <= 4);
    }
    h.close().await;
}

#[tokio::test]
async fn dialogue_timestamps_survive_selection_and_model_transport() {
    let h = Harness::new().await;
    use_jev(&h).await;
    let now = data::now();
    let yesterday = now - 86_400_000;
    h.app.db.lock().execute("INSERT INTO messages VALUES('time-old','assistant','Yesterday fixture','done','chat',?,NULL,NULL)",[yesterday]).unwrap();
    h.app.db.lock().execute("INSERT INTO messages VALUES('time-new','user','What happened since then?','done','chat',?,NULL,NULL)",[now]).unwrap();
    let (messages, _) = h.app.dialogue_context().unwrap();
    let old = messages
        .iter()
        .find(|m| {
            m["content"]
                .as_str()
                .unwrap_or("")
                .contains("Yesterday fixture")
        })
        .unwrap();
    assert!(old["content"].as_str().unwrap().contains("消息发送时间"));
    let expected =
        crate::context_time::label(&h.app.db, Some(yesterday), now, "消息发送时间").unwrap();
    assert!(expected.contains("86400 秒"));
    let dated_prefix = expected.split("；").next().unwrap();
    assert!(old["content"].as_str().unwrap().starts_with(dated_prefix));
    assert!(old["content"].as_str().unwrap().contains("+08:00"));
    let selected = h
        .app
        .router
        .select_dialogue_context(messages)
        .await
        .unwrap();
    h.app
        .router
        .complete("deepseek-flash", selected, "dialogue", None, None, false)
        .await
        .unwrap();
    let requests = h.fake.requests.lock().unwrap().clone();
    let call = requests
        .iter()
        .rev()
        .find(|r| r["model"] == "deepseek-flash")
        .unwrap();
    let system = call["messages"][0]["content"].as_str().unwrap();
    assert!(system.contains("当前请求时间"));
    assert!(system.contains("没有新记录不证明"));
    assert!(call["messages"]
        .as_array()
        .unwrap()
        .iter()
        .any(|m| m["content"]
            .as_str()
            .unwrap_or("")
            .starts_with(dated_prefix)));
    let unknown = crate::context_time::label(&h.app.db, None, now, "资料时间").unwrap();
    assert!(unknown.contains("资料时间未知"));
    h.close().await;
}

#[tokio::test]
async fn streamed_dialogue_is_visible_before_completion() {
    let h = Harness::new().await;
    let request = uuid::Uuid::new_v4().to_string();
    let reply = h.app.db.begin_chat(&request, "hello").unwrap().unwrap();
    let app = h.app.clone();
    let target = reply.clone();
    let task = tokio::spawn(async move {
        app.router
            .complete_stream(
                "sse-fixture",
                vec![json!({"role":"user","content":"hello"})],
                "stream test",
                &target,
            )
            .await
    });
    h.fake.entered.notified().await;
    tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            let text: String = h
                .app
                .db
                .lock()
                .query_row("SELECT content FROM messages WHERE id=?", [&reply], |r| {
                    r.get(0)
                })
                .unwrap();
            if text == "first" {
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    assert!(!task.is_finished());
    h.fake.release.notify_one();
    let v = task.await.unwrap().unwrap();
    assert_eq!(v["choices"][0]["message"]["content"], "first second");
    crate::weixin::init(&h.app).unwrap();
    let public = crate::weixin::public(&h.app).unwrap();
    assert_eq!(public["enabled"], false);
    assert!(public.get("token").is_none());
}

#[tokio::test]
async fn tree_feedback_changes_once_and_own_message_does_not_reinforce() {
    let h = Harness::new().await;
    use_jev(&h).await;
    *h.fake.tree_signal.lock().unwrap() = "increase".into();
    let request = data::id();
    let reply = h
        .app
        .db
        .begin_chat(
            &request,
            "I appreciated the concrete result; please continue that work.",
        )
        .unwrap()
        .unwrap();
    h.app.db.complete_chat(&reply, "Acknowledged", &[]).unwrap();
    let due = crate::heartbeat::public(&h.app).unwrap()["next_at"]
        .as_i64()
        .unwrap();
    crate::heartbeat::tick(&h.app, due).await.unwrap();
    let weights = crate::decision_tree::public(&h.app).unwrap();
    assert_eq!(weights["continue_interest"], 58.0);
    h.app
        .db
        .deliver("own-followup", "A completed fixture result", "fixture")
        .unwrap();
    crate::heartbeat::tick(&h.app, due + 60_000).await.unwrap();
    assert_eq!(crate::decision_tree::public(&h.app).unwrap(), weights);
    assert_eq!(
        h.app
            .db
            .calls()
            .unwrap()
            .iter()
            .filter(|c| c["purpose"] == "jev_tree_feedback")
            .count(),
        1
    );
    crate::decision_tree::init(&h.app).unwrap();
    assert_eq!(crate::decision_tree::public(&h.app).unwrap(), weights);
    for r in h
        .fake
        .requests
        .lock()
        .unwrap()
        .iter()
        .filter(|r| r["model"] == "jev")
    {
        assert!(r["state"].is_string());
        assert!(!r["state"].to_string().contains("context_window"));
        assert!(!r["state"].to_string().contains("cooldown_ms"));
    }
    h.close().await;
}
#[tokio::test]
async fn tree_intention_can_decline_and_explore_is_a_loop_phase() {
    let h = Harness::new().await;
    use_jev(&h).await;
    let mut cfg = h.app.router.config();
    cfg.enable_ai_cadence();
    *h.app.router.settings.write().unwrap() = cfg;
    *h.fake.heartbeat_action.lock().unwrap() = "message".into();
    *h.fake.tree_intention.lock().unwrap() = "no_action".into();
    let due = crate::heartbeat::public(&h.app).unwrap()["next_at"]
        .as_i64()
        .unwrap();
    crate::heartbeat::tick(&h.app, due).await.unwrap();
    assert!(h.app.db.messages(10).unwrap().is_empty());
    assert_eq!(
        crate::heartbeat::public(&h.app).unwrap()["runs"][0]["action"],
        "no_action"
    );
    *h.fake.heartbeat_action.lock().unwrap() = "explore".into();
    *h.fake.tree_intention.lock().unwrap() = "".into();
    // A different model answer cannot wake the agent without a change.
    h.app
        .db
        .add_memory("user_note", "A new direction to explore", &[])
        .unwrap();
    crate::heartbeat::tick(&h.app, due + 60_000).await.unwrap();
    assert!(h.app.db.jobs().unwrap().is_empty());
    assert!(h.app.db.messages(10).unwrap().is_empty());
    let public = crate::heartbeat::public(&h.app).unwrap();
    assert_eq!(public["runs"][0]["action"], "explore");
    assert!(public["runs"][0]["job_id"].is_string());
    assert_eq!(
        crate::execution::list(&h.app).unwrap()[0]["mode"],
        "explore"
    );
    h.close().await;
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn durable_code_goal_returns_each_result_preserves_reasoning_and_verifies_sed() {
    let h = Harness::new().await;
    use_jev(&h).await;
    let (status,_)=h.request("POST","/api/chat",json!({"request_id":data::id(),"text":"code-loop-fixture 创建 loop.txt，再用 sed 修改并读取验证"})).await;
    assert_eq!(status, StatusCode::OK);
    h.wait_chat().await;
    let goals = crate::execution::list(&h.app).unwrap();
    assert_eq!(goals[0]["status"], "done", "{goals:?}");
    assert_eq!(goals[0]["steps"], 3);
    assert_eq!(
        std::fs::read_to_string(h.app.workspace.root.join("loop.txt")).unwrap(),
        "after\n"
    );
    assert!(
        std::fs::read_to_string(goals[0]["result_path"].as_str().unwrap())
            .unwrap()
            .contains("after")
    );
    let requests = h.fake.requests.lock().unwrap().clone();
    let final_request = requests
        .iter()
        .find(|r| {
            r["messages"]
                .as_array()
                .is_some_and(|m| m.iter().filter(|x| x["role"] == "tool").count() == 3)
        })
        .unwrap();
    let messages = final_request["messages"].as_array().unwrap();
    for i in 0..3 {
        let assistant = messages
            .iter()
            .find(|m| m["tool_calls"][0]["id"] == format!("loop-{i}"))
            .unwrap();
        assert_eq!(
            assistant["reasoning_content"],
            format!("reasoning-preserve-{i}")
        );
        let tool = messages
            .iter()
            .find(|m| m["role"] == "tool" && m["tool_call_id"] == format!("loop-{i}"))
            .unwrap();
        let result: Value = serde_json::from_str(tool["content"].as_str().unwrap()).unwrap();
        assert_eq!(result["result"]["success"], true);
    }
    let last = messages.iter().rev().find(|m| m["role"] == "tool").unwrap();
    assert!(last["content"].as_str().unwrap().contains("after"));
    drop(requests);
    h.close().await;
}
#[cfg(target_os = "macos")]
#[tokio::test]
async fn goal_yields_and_resumes_without_repeating_effects() {
    let h = Harness::new().await;
    let guard = crate::execution::RunContext::capture(&h.app, false);
    let id = crate::execution::create(
        &h.app,
        crate::execution::TaskMode::Code,
        "code-loop-fixture",
        vec![],
        &[],
        None,
        &guard,
    )
    .unwrap();
    assert!(crate::execution::run(&h.app, &id, &guard, 1)
        .await
        .unwrap()
        .is_none());
    assert_eq!(
        crate::execution::list(&h.app).unwrap()[0]["status"],
        "queued"
    );
    crate::execution::init(&h.app).unwrap();
    crate::execution::run(&h.app, &id, &guard, 5).await.unwrap();
    assert_eq!(crate::execution::list(&h.app).unwrap()[0]["steps"], 3);
    assert_eq!(
        std::fs::read_to_string(h.app.workspace.root.join("loop.txt")).unwrap(),
        "after\n"
    );
    h.close().await;
}
#[tokio::test]
async fn worker_polls_idle_queue_and_resumes_user_goals_with_heartbeat_disabled() {
    let h = Harness::new().await;
    crate::execution::advance(&h.app).await.unwrap();
    assert!(h.app.db.calls().unwrap().is_empty());
    let (status, _) = h
        .request("POST", "/api/heartbeat", json!({"enabled":false}))
        .await;
    assert_eq!(status, StatusCode::OK);
    let guard = crate::execution::RunContext::capture(&h.app, false);
    let id = crate::execution::create(
        &h.app,
        crate::execution::TaskMode::Communicate,
        "finish the user's turn",
        vec![],
        &[],
        None,
        &guard,
    )
    .unwrap();
    crate::execution::advance(&h.app).await.unwrap();
    let goals = crate::execution::list(&h.app).unwrap();
    assert_eq!(goals[0]["id"], id);
    assert_eq!(goals[0]["status"], "done");
    crate::execution::advance(&h.app).await.unwrap();
    assert_eq!(h.app.db.calls().unwrap().len(), 1);
    h.close().await;
}

#[tokio::test]
async fn task_modes_filter_tools_and_stale_guard_blocks_execution() {
    let h = Harness::new().await;
    let code = crate::execution::tools(&h.app, crate::execution::TaskMode::Code);
    assert!(code.to_string().contains("Bash"));
    assert!(!code.to_string().contains("WebSearch"));
    assert_eq!(
        crate::execution::tools(&h.app, crate::execution::TaskMode::Communicate),
        json!([])
    );
    let explore = crate::execution::tools(&h.app, crate::execution::TaskMode::Explore);
    assert!(!explore.to_string().contains("Bash"));
    assert!(!explore.to_string().contains("WebSearch"));
    let guard = crate::execution::RunContext::capture(&h.app, false);
    h.app.dialogue_epoch.fetch_add(1, Ordering::SeqCst);
    let call = json!({"id":"stale","function":{"name":"Write","arguments":"{\"path\":\"stale.txt\",\"content\":\"bad\"}"}});
    assert!(crate::workspace::execute_call(
        &h.app,
        &json!({}),
        "stale operation",
        &call,
        &code,
        &guard
    )
    .await
    .is_err());
    assert!(!h.app.workspace.root.join("stale.txt").exists());
    h.close().await;
}
#[test]
fn jev_invalid_probabilities_cannot_authorize_execution() {
    for probabilities in [json!({"execute":0,"skip":0}), json!({"execute":-1})] {
        assert!(crate::jev::selected(
            &json!({"probabilities":probabilities}),
            &["execute", "skip"]
        )
        .is_err());
    }
}

#[tokio::test]
async fn restart_blocks_uncertain_tool_effects_and_cancellation_is_durable() {
    let h = Harness::new().await;
    let guard = crate::execution::RunContext::capture(&h.app, false);
    let id = crate::execution::create(
        &h.app,
        crate::execution::TaskMode::Code,
        "inspect interrupted work",
        vec![],
        &[],
        None,
        &guard,
    )
    .unwrap();
    h.app
        .db
        .lock()
        .execute(
            "UPDATE execution_goals SET status='running' WHERE id=?",
            [&id],
        )
        .unwrap();
    h.app
        .db
        .lock()
        .execute(
            "INSERT INTO execution_steps VALUES('uncertain',?,'call','running','{}')",
            [&id],
        )
        .unwrap();
    crate::execution::init(&h.app).unwrap();
    assert_eq!(
        crate::execution::list(&h.app).unwrap()[0]["status"],
        "blocked"
    );
    assert!(crate::execution::run(&h.app, &id, &guard, 2)
        .await
        .unwrap()
        .is_none());
    assert!(h.fake.requests.lock().unwrap().is_empty());
    let (status, _) = h
        .request("POST", &format!("/api/goals/{id}/retry"), json!({}))
        .await;
    assert_eq!(status, StatusCode::OK);
    let raw: String = h
        .app
        .db
        .lock()
        .query_row(
            "SELECT transcript FROM execution_goals WHERE id=?",
            [&id],
            |r| r.get(0),
        )
        .unwrap();
    assert!(raw.contains("先读取实际工作空间"));
    assert!(!raw.contains("tool_calls"));
    let (status, _) = h
        .request("POST", &format!("/api/goals/{id}/cancel"), json!({}))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        crate::execution::list(&h.app).unwrap()[0]["status"],
        "cancelled"
    );
    h.close().await;
}

#[tokio::test]
async fn goal_dependencies_are_erased_with_source_memory() {
    let h = Harness::new().await;
    let source = h
        .app
        .db
        .add_memory("user_note", "goal source", &[])
        .unwrap();
    let guard = crate::execution::RunContext::capture(&h.app, false);
    let id = crate::execution::create(
        &h.app,
        crate::execution::TaskMode::Code,
        "private goal source",
        vec![],
        std::slice::from_ref(&source),
        None,
        &guard,
    )
    .unwrap();
    let result_dir = h.app.workspace.root.join(".results");
    std::fs::create_dir(&result_dir).unwrap();
    let result_path = result_dir.join(format!("{id}.md"));
    std::fs::write(&result_path, "private goal source and output").unwrap();
    h.app.db.lock().execute(
        "UPDATE execution_goals SET status='done',result_path=?,output='private result' WHERE id=?",
        rusqlite::params![result_path.to_string_lossy(), id],
    ).unwrap();
    h.app
        .db
        .forget_memory(&source, &h.app.workspace.root)
        .unwrap();
    assert!(!result_path.exists());
    let goals = crate::execution::list(&h.app).unwrap();
    assert_eq!(goals[0]["status"], "cancelled");
    assert_eq!(goals[0]["objective"], "来源已删除");
    assert!(goals[0]["result_path"].is_null());
    assert_eq!(goals[0]["output"], "");
    let raw: String = h
        .app
        .db
        .lock()
        .query_row(
            "SELECT transcript FROM execution_goals WHERE id=?",
            [&id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(raw, "[]");
    h.close().await;
}

async fn reactive_harness() -> Harness {
    let h = Harness::new().await;
    use_jev(&h).await;
    let mut settings = h.app.router.config();
    settings.enable_ai_cadence();
    *h.app.router.settings.write().unwrap() = settings;
    crate::news::init(&h.app).unwrap();
    crate::hot_topics::init(&h.app).unwrap();
    crate::github_weekly::init(&h.app).unwrap();
    h
}

fn next_morning(h: &Harness) -> i64 {
    const DAY: i64 = 86_400_000;
    let next = crate::heartbeat::public(&h.app).unwrap()["next_at"]
        .as_i64()
        .unwrap();
    (next.div_euclid(DAY) + 1) * DAY
}

#[tokio::test]
async fn recall_a_conversation_preserves_the_matching_passage_in_both_contexts() {
    let h = reactive_harness().await;
    let original = format!("{}Ferry ticket in the blue box.", "Old notes. ".repeat(90));
    let db = &h.app.db;
    db.add_memory("user_note", &original, &[]).unwrap();
    db.add_memory("user_note", "A ferris wheel", &[]).unwrap();
    let reply = db
        .begin_chat(&data::id(), "Where was the FERRY ticket?")
        .unwrap()
        .unwrap();
    db.complete_chat(&reply, "Let me check.", &[]).unwrap();
    let decision = crate::heartbeat::decision_context(h.app.loop_state().unwrap().0);
    let chat = h.app.dialogue_context().unwrap().0;
    assert!(
        decision["long_term_memory"]["retrieved_memories"][0]["content"]
            .as_str()
            .unwrap()
            .contains("blue box")
    );
    assert!(chat
        .iter()
        .any(|m| m["content"].as_str().unwrap().contains("blue box")));
    assert!(db.relevant_memories("ferry", 0).unwrap().is_empty());
    assert_eq!(
        db.relevant_memories("", 1).unwrap()[0]["content"],
        "A ferris wheel"
    );
    h.close().await;
}

#[tokio::test]
async fn recall_a_new_note_brings_a_distant_detail_to_both_models() {
    let h = reactive_harness().await;
    let start = next_morning(&h);
    let db = &h.app.db;
    let detail = "青石渡那张照片背面写着外婆的名字";
    let original = format!("{}{}", "另一页相册。".repeat(135), detail);
    let old = db.add_memory("user_note", &original, &[]).unwrap();
    db.lock()
        .execute(
            "WITH RECURSIVE n(i) AS (VALUES(1) UNION ALL SELECT i+1 FROM n WHERE i<4050)
         INSERT INTO memories SELECT 'filler-'||i, 'user_note','读书记录 '||i, ?+i FROM n",
            [data::now()],
        )
        .unwrap();
    crate::stimulus::observe(&db.lock(), start - 60_000, "prior", &[], "").unwrap();
    let cue = "今天找到一张青石渡的旧船票";
    let current = db.add_memory("user_note", cue, &[]).unwrap();
    *h.fake.heartbeat_action.lock().unwrap() = "draft".into();
    *h.fake.scripted_goal.lock().unwrap() = Some(("整理线索".into(), "日期待确认".into()));
    crate::heartbeat::tick(&h.app, start).await.unwrap();
    let requests = std::mem::take(&mut *h.fake.requests.lock().unwrap());
    let mode = requests
        .iter()
        .find(|r| r["questions"]["mode"].is_object())
        .unwrap();
    let goal = requests
        .iter()
        .find(|r| {
            r["messages"][0]["content"]
                .as_str()
                .is_some_and(|s| s.contains("为已选定任务类型"))
        })
        .unwrap();
    for (name, request) in [("Jev", mode), ("goal", goal)] {
        let data = request.to_string();
        assert!(data.contains(cue), "{name} missed current note");
        assert!(data.contains(detail), "{name} missed historical evidence");
    }
    let writer = requests
        .iter()
        .find(|r| {
            r["messages"][0]["content"]
                .as_str()
                .is_some_and(|s| s.contains("没有收件人"))
        })
        .unwrap();
    assert_eq!(writer["messages"][0]["role"], "system");
    assert!(!writer["messages"][0]["content"]
        .as_str()
        .unwrap()
        .contains("直接叫对方"));
    assert!(writer["messages"][1]["content"]
        .as_str()
        .unwrap()
        .contains(detail));
    let focus = &mode["state"]["context"]["focus_memories"];
    assert_eq!(focus[0]["id"], old);
    assert_ne!(focus[0]["id"], current);
    assert_eq!(focus[0]["excerpt"], true);
    assert_eq!(
        db.relevant_memories("照片背面", 1).unwrap()[0]["content"],
        original
    );
    db.forget_memory(&old, &h.app.workspace.root).unwrap();
    assert!(!db
        .relevant_memories("青石渡", 8)
        .unwrap()
        .iter()
        .any(|item| item["id"] == old));
    assert!(crate::execution::list(&h.app)
        .unwrap()
        .iter()
        .all(|g| g["output"] != "日期待确认"));
    h.close().await;
}

#[tokio::test]
async fn reactive_quiet_day_checks_each_minute_without_calling_models_each_minute() {
    let h = reactive_harness().await;
    let start = next_morning(&h);
    for minute in 0..1440 {
        crate::heartbeat::tick(&h.app, start + minute * 60_000)
            .await
            .unwrap();
    }
    let status = crate::heartbeat::public(&h.app).unwrap();
    assert_eq!(status["observations"]["idle_checks"], 1439);
    assert_eq!(status["runs"].as_array().unwrap().len(), 1);
    assert_eq!(status["runs"][0]["changes"], json!(["day"]));
    assert_eq!(status["runs"][0]["action"], "no_action");
    assert_eq!(h.app.db.calls().unwrap().len(), 1);
    assert!(h.app.db.messages(1).unwrap().is_empty());
    crate::heartbeat::tick(&h.app, start + 86_400_000 * 4)
        .await
        .unwrap();
    assert_eq!(
        h.app.db.calls().unwrap().len(),
        2,
        "catch up only once after downtime"
    );
    h.close().await;
}

#[tokio::test]
async fn reactive_user_feedback_reaches_both_models_once_and_does_not_echo() {
    let h = reactive_harness().await;
    let start = next_morning(&h);
    let reply = h
        .app
        .db
        .begin_chat(&data::id(), "A short summary helped.")
        .unwrap()
        .unwrap();
    h.app.db.complete_chat(&reply, "Thanks", &[]).unwrap();
    *h.fake.tree_signal.lock().unwrap() = "increase".into();
    *h.fake.heartbeat_action.lock().unwrap() = "message".into();
    crate::heartbeat::tick(&h.app, start).await.unwrap();
    {
        let requests = h.fake.requests.lock().unwrap();
        let mode = requests
            .iter()
            .find(|r| r["questions"]["mode"].is_object())
            .unwrap();
        assert_eq!(
            mode["state"]["context"]["current_event"]["changes"],
            json!(["user", "day"])
        );
        assert_eq!(
            mode["state"]["context"]["branch_tendencies"]["message"],
            58.0
        );
        let definition = requests
            .iter()
            .find(|r| {
                r["messages"][0]["content"]
                    .as_str()
                    .is_some_and(|s| s.contains("为已选定任务类型"))
            })
            .unwrap();
        let payload: Value = serde_json::from_str(
            definition["messages"][1]["content"]
                .as_str()
                .unwrap()
                .lines()
                .last()
                .unwrap(),
        )
        .unwrap();
        assert!(payload["context"]
            .as_str()
            .unwrap()
            .contains("current_event"));
        assert!(payload["context"]
            .as_str()
            .unwrap()
            .contains("branch_tendencies"));
    }
    assert_eq!(
        h.app.db.messages(10).unwrap().last().unwrap()["mode"],
        "proactive"
    );
    let count = h.app.db.calls().unwrap().len();
    h.app
        .db
        .lock()
        .execute(
            "INSERT INTO workspace_events VALUES(?,?,?)",
            rusqlite::params![
                data::id(),
                start,
                json!({"executed":true,"autonomous":true,"tool":"Read","result":{"success":true}})
                    .to_string()
            ],
        )
        .unwrap();
    crate::heartbeat::init(&h.app).unwrap();
    crate::heartbeat::tick(&h.app, start + 60_000)
        .await
        .unwrap();
    assert_eq!(h.app.db.calls().unwrap().len(), count);
    assert_eq!(
        h.app
            .db
            .calls()
            .unwrap()
            .iter()
            .filter(|c| c["purpose"] == "jev_tree_feedback")
            .count(),
        1
    );
    assert_eq!(
        crate::decision_tree::public(&h.app).unwrap()["message"],
        58.0
    );
    assert_eq!(crate::execution::list(&h.app).unwrap().len(), 1);
    h.close().await;
}

#[tokio::test]
async fn public_sources_need_individual_opt_in_even_with_cached_headlines() {
    use crate::heartbeat::{can_observe, Feed};
    let h = reactive_harness().await;
    for (table, key, title) in [
        ("daily_world", "headlines", "NEWS_FIXTURE"),
        ("hourly_world", "topics", "TOPIC_FIXTURE"),
        ("github_world", "projects", "PROJECT_FIXTURE"),
    ] {
        h.app
            .db
            .lock()
            .execute(
                &format!("UPDATE {table} SET payload=? WHERE id=1"),
                [json!({(key):[title]}).to_string()],
            )
            .unwrap();
    }
    // A pre-upgrade config contains no feed selection.
    h.app
        .db
        .lock()
        .execute(
            "UPDATE heartbeat_config SET payload=?",
            [json!({"enabled":true}).to_string()],
        )
        .unwrap();
    let sources = [
        (Feed::News, "news", "NEWS_FIXTURE"),
        (Feed::HotTopics, "hot_topics", "TOPIC_FIXTURE"),
        (Feed::GithubWeekly, "github_weekly", "PROJECT_FIXTURE"),
    ];
    for (index, choice) in [
        None,
        Some("news"),
        Some("hot_topics"),
        Some("github_weekly"),
        None,
    ]
    .into_iter()
    .enumerate()
    {
        if index > 0 {
            let feeds: Vec<_> = choice.into_iter().collect();
            let (status, _) = h
                .request("POST", "/api/heartbeat", json!({"feeds":feeds}))
                .await;
            assert_eq!(status, StatusCode::OK);
        }
        let context = h.app.loop_state().unwrap().0["world_context"].to_string();
        let titles = crate::attention::headlines(&h.app.db.lock());
        for (feed, key, title) in sources {
            let enabled = choice == Some(key);
            assert_eq!(can_observe(&h.app, feed), enabled);
            assert_eq!(context.contains(title), enabled);
            assert_eq!(titles.values().any(|t| t == title), enabled);
        }
    }
    h.app
        .db
        .add_memory("user_note", "换书会改期了。", &[])
        .unwrap();
    crate::heartbeat::tick(&h.app, next_morning(&h))
        .await
        .unwrap();
    let requests = h.fake.requests.lock().unwrap().clone();
    let selected = requests
        .iter()
        .find(|r| r["questions"]["mode"].is_object())
        .unwrap();
    let context = &selected["state"]["context"];
    assert!(context.get("environment").is_none());
    assert!(context.to_string().contains("换书会"));
    assert!(!context.to_string().contains("_FIXTURE"));
    assert_eq!(context["current_event"]["changes"], json!(["note", "day"]));
    h.close().await;
}

#[tokio::test]
async fn reactive_public_feeds_ignore_reordering_fetch_metadata_and_own_drafts() {
    let h = reactive_harness().await;
    let (status, _) = h
        .request("POST", "/api/heartbeat", json!({"feeds":["news"]}))
        .await;
    assert_eq!(status, StatusCode::OK);
    let start = next_morning(&h);
    let update = |time: i64, titles: Vec<&str>| {
        let snapshot = json!({"fetched_at":time,"sources":[{"error":time}],"headlines":titles});
        h.app
            .db
            .lock()
            .execute(
                "UPDATE daily_world SET payload=? WHERE id=1",
                [snapshot.to_string()],
            )
            .unwrap();
    };
    update(1, vec!["Beta", "Alpha"]);
    crate::heartbeat::tick(&h.app, start).await.unwrap();
    let first = h.app.db.calls().unwrap().len();
    assert_eq!(first, 1, "a headline alone is not personal feedback");
    update(2, vec!["Alpha", "Beta", "Beta"]);
    h.app
        .db
        .lock()
        .execute(
            "INSERT INTO workspace_events VALUES(?,?,?)",
            rusqlite::params![
                data::id(),
                start,
                json!({"source":"internal_loop_not_user_dialogue","result":"draft"}).to_string()
            ],
        )
        .unwrap();
    crate::heartbeat::tick(&h.app, start + 60_000)
        .await
        .unwrap();
    assert_eq!(h.app.db.calls().unwrap().len(), first);
    update(3, vec!["Alpha", "Release"]);
    crate::heartbeat::tick(&h.app, start + 120_000)
        .await
        .unwrap();
    assert_eq!(
        crate::heartbeat::public(&h.app).unwrap()["runs"][0]["changes"],
        json!(["world"])
    );
    let last = h.fake.requests.lock().unwrap().last().unwrap().clone();
    assert_eq!(
        last["state"]["context"]["current_event"]["new_headlines_untrusted"],
        json!(["Release"])
    );
    h.close().await;
}

#[tokio::test]
async fn reactive_manual_check_is_consumed_once_only_after_guard_and_idle_checks() {
    let h = reactive_harness().await;
    let start = next_morning(&h);
    h.app
        .db
        .lock()
        .execute("UPDATE agent_drive SET payload='{}'", [])
        .unwrap();
    crate::heartbeat::tick(&h.app, start).await.unwrap();
    assert!(
        h.app.db.calls().unwrap().is_empty(),
        "no empty morning prompt"
    );
    for _ in 0..2 {
        assert_eq!(
            h.request("POST", "/api/heartbeat/wake", json!({})).await.0,
            StatusCode::OK
        );
    }
    let permit = h.app.dialogue.acquire().await.unwrap();
    crate::heartbeat::tick(&h.app, start).await.unwrap();
    drop(permit);
    h.app.router.settings.write().unwrap().guards.cloud_allowed = false;
    crate::heartbeat::tick(&h.app, start).await.unwrap();
    assert!(h.app.db.calls().unwrap().is_empty());
    assert_eq!(
        crate::heartbeat::public(&h.app).unwrap()["observations"]["manual_pending"],
        true
    );
    h.app.router.settings.write().unwrap().guards.cloud_allowed = true;
    crate::heartbeat::tick(&h.app, start).await.unwrap();
    crate::heartbeat::tick(&h.app, start + 60_000)
        .await
        .unwrap();
    assert_eq!(h.app.db.calls().unwrap().len(), 1);
    let status = crate::heartbeat::public(&h.app).unwrap();
    assert_eq!(status["observations"]["manual_pending"], false);
    assert_eq!(status["runs"][0]["changes"], json!(["manual"]));
    h.close().await;
}

#[tokio::test]
async fn reactive_notes_inform_a_decision_without_rewriting_the_person() {
    let h = reactive_harness().await;
    let start = next_morning(&h);
    let before = crate::drive::goal(&h.app.db).unwrap();
    let weights = crate::decision_tree::public(&h.app).unwrap();
    *h.fake.tree_signal.lock().unwrap() = "increase".into();
    h.app
        .db
        .add_memory("user_note", "周末去参观展览。", &[])
        .unwrap();
    crate::heartbeat::tick(&h.app, start).await.unwrap();
    let requests = h.fake.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 1);
    assert!(requests[0]["questions"]["mode"].is_object());
    assert_eq!(
        requests[0]["state"]["context"]["current_event"]["new_notes"][0]["text"],
        "周末去参观展览。"
    );
    assert_eq!(crate::drive::goal(&h.app.db).unwrap(), before);
    assert_eq!(crate::decision_tree::public(&h.app).unwrap(), weights);
    h.close().await;
}

#[tokio::test]
async fn reactive_planner_can_drop_an_unnecessary_draft_before_writing() {
    let h = reactive_harness().await;
    *h.fake.heartbeat_action.lock().unwrap() = "draft".into();
    *h.fake.scripted_goal.lock().unwrap() = Some((String::new(), "unused".into()));
    h.app
        .db
        .add_memory("user_note", "已经和大家说好新时间了。", &[])
        .unwrap();
    let start = next_morning(&h);
    crate::heartbeat::tick(&h.app, start).await.unwrap();
    let status = crate::heartbeat::public(&h.app).unwrap();
    assert_eq!(status["runs"][0]["action"], "no_action");
    assert_eq!(status["runs"][0]["status"], "done");
    assert!(crate::execution::list(&h.app).unwrap().is_empty());
    assert!(h.app.db.messages(1).unwrap().is_empty());
    crate::heartbeat::tick(&h.app, start + 60_000)
        .await
        .unwrap();
    assert_eq!(h.fake.requests.lock().unwrap().len(), 2);
    h.close().await;
}

#[tokio::test]
async fn recall_draft_keeps_recent_notes_even_when_the_wording_changed() {
    let h = reactive_harness().await;
    let start = next_morning(&h);
    let plan = "女儿想学认星座。";
    let update = "天文馆的亲子观测课开始预约。";
    h.app.db.add_memory("user_note", plan, &[]).unwrap();
    crate::heartbeat::tick(&h.app, start).await.unwrap();
    h.fake.requests.lock().unwrap().clear();
    *h.fake.heartbeat_action.lock().unwrap() = "draft".into();
    *h.fake.draft_basis.lock().unwrap() =
        Some(json!({"recipient":"女儿","quote":plan,"resolved":""}));
    h.app.db.add_memory("user_note", update, &[]).unwrap();
    crate::heartbeat::tick(&h.app, start + 60_000)
        .await
        .unwrap();
    let requests = h.fake.requests.lock().unwrap().clone();
    assert_eq!(requests[0]["state"]["context"]["focus_memories"], json!([]));
    for request in requests.iter().filter(|r| r["messages"].is_array()) {
        let messages = &request["messages"];
        let records = messages[1]["content"].as_str().unwrap();
        assert!(records.contains(plan));
        assert_eq!(records.matches(update).count(), 1);
        assert!(!messages[0]["content"].as_str().unwrap().contains(plan));
    }
    assert!(crate::execution::list(&h.app).unwrap()[0]["objective"]
        .as_str()
        .unwrap()
        .contains(plan));
    h.close().await;
}

#[tokio::test]
async fn reactive_recipient_needs_an_original_quote_not_a_generated_connection() {
    let plan = "宋老师周二带队去郊游。我周三自己去植物园。I will go alone.";
    for proposal in [
        json!({"recipient":"宋老师","quote":"宋老师带队去植物园。"}),
        json!({"recipient":"宋老师","quote":"我周三自己去植物园。"}),
        json!({"recipient":"宋老师","quote":"宋老师周二带队去郊游。我周三自己去植物园。"}),
        json!({"recipient":"我","quote":"我周三自己去植物园。"}),
        json!({"recipient":" I ","quote":"I will go alone."}),
        json!({"recipient":"宋老师","quote":"宋老师周二带队去郊游。","resolved":"已说好周五再去"}),
        json!({"recipient":"","quote":"自己去植物园"}),
        json!({}),
    ] {
        let h = reactive_harness().await;
        let start = next_morning(&h);
        h.app.db.add_memory("user_note", plan, &[]).unwrap();
        h.app
            .db
            .add_memory("user_note", "郊游已说好周五再去。", &[])
            .unwrap();
        crate::heartbeat::tick(&h.app, start).await.unwrap();
        h.fake.requests.lock().unwrap().clear();
        *h.fake.draft_basis.lock().unwrap() = Some(proposal);
        *h.fake.heartbeat_action.lock().unwrap() = "draft".into();
        h.app
            .db
            .add_memory("user_note", "郊游和植物园的开放日都改了。", &[])
            .unwrap();
        crate::heartbeat::tick(&h.app, start + 60_000)
            .await
            .unwrap();
        assert_eq!(h.fake.requests.lock().unwrap().len(), 2);
        assert_eq!(
            crate::heartbeat::public(&h.app).unwrap()["runs"][0]["action"],
            "no_action"
        );
        assert!(crate::execution::list(&h.app).unwrap().is_empty());
        h.close().await;
    }
}

#[tokio::test]
async fn reactive_unverified_text_is_never_published_or_requeued() {
    for action in ["draft", "message"] {
        let h = reactive_harness().await;
        let note = "The gallery closed early today.";
        h.app.db.add_memory("user_note", note, &[]).unwrap();
        *h.fake.heartbeat_action.lock().unwrap() = action.into();
        *h.fake.scripted_goal.lock().unwrap() =
            Some(("Update the plan".into(), "unsupported-text-fixture".into()));
        let start = next_morning(&h);
        assert!(crate::heartbeat::tick(&h.app, start)
            .await
            .unwrap_err()
            .contains("没通过核对"));
        let goal = &crate::execution::list(&h.app).unwrap()[0];
        assert_eq!(goal["status"], "blocked");
        assert!(goal["result_path"].is_null());
        assert!(h.app.db.messages(1).unwrap().is_empty());
        let requests = h.fake.requests.lock().unwrap().clone();
        let check = requests.last().unwrap();
        assert!(check["state"]["observations"]
            .as_str()
            .unwrap()
            .contains(note));
        assert!(check["questions"]["progress"]["criteria"]
            .get("continue")
            .is_none());
        crate::execution::advance(&h.app).await.unwrap();
        assert_eq!(requests.len(), h.fake.requests.lock().unwrap().len());
        h.close().await;
    }
}

#[tokio::test]
async fn reactive_notes_and_user_tools_survive_erasure_and_rowid_reuse() {
    let h = reactive_harness().await;
    let start = next_morning(&h);
    let note = h
        .app
        .db
        .add_memory("user_note", "The album is in the attic", &[])
        .unwrap();
    crate::heartbeat::tick(&h.app, start).await.unwrap();
    let status = crate::heartbeat::public(&h.app).unwrap();
    assert!(!status.to_string().contains("in the attic"));
    h.app
        .db
        .forget_memory(&note, &h.app.workspace.root)
        .unwrap();
    h.app
        .db
        .add_memory("user_note", "The album is at my aunt's house", &[])
        .unwrap();
    h.app
        .db
        .lock()
        .execute(
            "INSERT INTO workspace_events VALUES(?,?,?)",
            rusqlite::params![
                data::id(),
                start,
                json!({"executed":true,"autonomous":false,"tool":"Read","result":{"success":true}})
                    .to_string()
            ],
        )
        .unwrap();
    crate::heartbeat::tick(&h.app, start + 60_000)
        .await
        .unwrap();
    let status = crate::heartbeat::public(&h.app).unwrap();
    assert_eq!(status["runs"][0]["changes"], json!(["tool", "note"]));
    let last = h.fake.requests.lock().unwrap().last().unwrap().clone();
    assert_eq!(
        last["state"]["context"]["current_event"]["new_notes"][0]["text"],
        "The album is at my aunt's house"
    );
    assert!(!last.to_string().contains("in the attic"));
    h.close().await;
}

#[tokio::test]
async fn reactive_new_direction_is_a_signal_but_unconfigured_wake_is_not_queued() {
    let h = Harness::new().await;
    let blocked = crate::heartbeat::public(&h.app).unwrap();
    assert!(blocked["unavailable"]
        .as_str()
        .unwrap()
        .contains("TeamoRouter"));
    assert_eq!(
        h.request("POST", "/api/heartbeat/wake", json!({})).await.0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        crate::heartbeat::public(&h.app).unwrap()["observations"]["manual_pending"],
        false
    );
    use_jev(&h).await;
    h.app.router.settings.write().unwrap().enable_ai_cadence();
    let start = next_morning(&h);
    crate::heartbeat::tick(&h.app, start).await.unwrap();
    h.app.router.settings.write().unwrap().exploration_goal = "Trace the family album".into();
    crate::heartbeat::tick(&h.app, start + 60_000)
        .await
        .unwrap();
    crate::heartbeat::tick(&h.app, start + 120_000)
        .await
        .unwrap();
    assert_eq!(h.app.db.calls().unwrap().len(), 2);
    let status = crate::heartbeat::public(&h.app).unwrap();
    assert_eq!(status["runs"][0]["changes"], json!(["direction"]));
    let last = h.fake.requests.lock().unwrap().last().unwrap().clone();
    assert_eq!(
        last["state"]["context"]["ongoing_goal"],
        "Trace the family album"
    );
    h.close().await;
}

#[test]
fn reactive_cursor_survives_real_database_reopen_and_rolled_back_claims() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("react.sqlite");
    let now = 86_400_000;
    {
        let db = Database::open(&path).unwrap();
        db.add_memory("user_note", "private fixture", &[]).unwrap();
        let mut conn = db.lock();
        let tx = conn.transaction().unwrap();
        assert!(crate::stimulus::observe(&tx, now, "first", &[], "")
            .unwrap()
            .is_some());
        tx.rollback().unwrap();
        let tx = conn.transaction().unwrap();
        assert!(crate::stimulus::observe(&tx, now, "second", &[], "")
            .unwrap()
            .is_some());
        tx.commit().unwrap();
    }
    let db = Database::open(&path).unwrap();
    let mut conn = db.lock();
    let tx = conn.transaction().unwrap();
    assert_eq!(
        crate::stimulus::observe(&tx, now + 60_000, "third", &[], "").unwrap(),
        None
    );
    let record: String = tx
        .query_row(
            "SELECT revision||reasons FROM stimulus_cursor,stimulus_runs",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(!record.contains("private fixture"));
    assert!(record.contains("note"));
    tx.commit().unwrap();
}

#[tokio::test]
async fn new_note_during_generation_supersedes_unpublished_text() {
    for mode in ["draft", "message"] {
        let h = reactive_harness().await;
        let start = next_morning(&h);
        h.app
            .db
            .add_memory("user_note", "小林来接我去换书会，但活动改期了。", &[])
            .unwrap();
        h.fake.slow_background.store(true, Ordering::SeqCst);
        *h.fake.heartbeat_action.lock().unwrap() = mode.into();
        *h.fake.scripted_goal.lock().unwrap() =
            Some(("跟小林确认改期".into(), "记得告诉小林改期了。".into()));
        let app = h.app.clone();
        let task = tokio::spawn(async move { crate::heartbeat::tick(&app, start).await });
        tokio::time::timeout(Duration::from_secs(3), h.fake.entered.notified())
            .await
            .unwrap();

        let correction = "小林已经知道了，我们约好了周日一起去。";
        let (status, _) = h
            .request(
                "POST",
                "/api/memories",
                json!({"content":correction, "skip_classification":true}),
            )
            .await;
        assert_eq!(status, StatusCode::OK);
        h.fake.release.notify_one();
        task.await.unwrap().unwrap();

        let old = &crate::execution::list(&h.app).unwrap()[0];
        assert_eq!(old["status"], "cancelled", "{mode}");
        assert_eq!(old["retryable"], false);
        assert!(old["result_path"].is_null());
        assert!(old["output"].as_str().unwrap_or("").is_empty());
        assert!(h.app.db.messages(1).unwrap().is_empty());
        assert_eq!(
            h.app
                .db
                .lock()
                .query_row("SELECT COUNT(*) FROM outbox", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            0
        );

        // Reading the cursor at publication must not consume the correction.
        h.fake.requests.lock().unwrap().clear();
        *h.fake.heartbeat_action.lock().unwrap() = "no_action".into();
        crate::heartbeat::tick(&h.app, start + 60_000)
            .await
            .unwrap();
        let calls = h.fake.requests.lock().unwrap().clone();
        let check = calls
            .iter()
            .find(|r| r["questions"]["mode"].is_object())
            .unwrap();
        assert_eq!(
            check["state"]["context"]["current_event"]["new_notes"][0]["text"],
            correction
        );
        crate::heartbeat::tick(&h.app, start + 120_000)
            .await
            .unwrap();
        assert_eq!(h.fake.requests.lock().unwrap().len(), calls.len());
        h.close().await;
    }
}

#[tokio::test]
async fn closing_a_draft_is_feedback_not_a_send_or_a_new_task() {
    let h = reactive_harness().await;
    let start = next_morning(&h);
    let note = h
        .app
        .db
        .add_memory("user_note", "周六的换书会改期了。", &[])
        .unwrap();
    *h.fake.heartbeat_action.lock().unwrap() = "draft".into();
    *h.fake.scripted_goal.lock().unwrap() =
        Some(("确认时间".into(), "小林，周日还方便吗？".into()));
    crate::heartbeat::tick(&h.app, start).await.unwrap();
    let draft = &crate::execution::list(&h.app).unwrap()[0];
    let url = format!("/api/goals/{}/handled", draft["id"].as_str().unwrap());
    h.fake.requests.lock().unwrap().clear();
    for handled in [true, true, false, true] {
        let (code, result) = h.request("POST", &url, json!({"handled":handled})).await;
        assert_eq!(code, StatusCode::OK);
        assert_eq!(result["status"], if handled { "handled" } else { "done" });
        let saved = &crate::execution::list(&h.app).unwrap()[0];
        assert_eq!(saved["status"], result["status"]);
        assert_eq!(saved["output"], draft["output"]);
        assert_eq!(saved["retryable"], false);
    }
    crate::heartbeat::tick(&h.app, start + 60_000)
        .await
        .unwrap();
    assert!(h.fake.requests.lock().unwrap().is_empty());
    assert!(h.app.db.messages(1).unwrap().is_empty());
    assert_eq!(
        h.app
            .db
            .lock()
            .query_row("SELECT COUNT(*) FROM outbox", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        0
    );

    // The next independent observation can see the user's decision.
    *h.fake.heartbeat_action.lock().unwrap() = "no_action".into();
    h.app
        .db
        .add_memory("user_note", "下周的换书会地点也改了。", &[])
        .unwrap();
    crate::heartbeat::tick(&h.app, start + 120_000)
        .await
        .unwrap();
    let calls = h.fake.requests.lock().unwrap().clone();
    let decision = calls
        .iter()
        .find(|r| r["questions"]["mode"].is_object())
        .unwrap();
    assert_eq!(
        decision["state"]["context"]["execution_goals"][0]["status"],
        "handled"
    );
    let history = &decision["state"]["context"]["execution_goals"][0];
    assert_eq!(history["suggested_goal"], draft["objective"]);
    assert!(history.get("output").is_none());
    assert!(!decision
        .to_string()
        .contains(draft["output"].as_str().unwrap()));
    h.app
        .db
        .forget_memory(&note, &h.app.workspace.root)
        .unwrap();
    assert_eq!(
        h.request("POST", &url, json!({"handled":false})).await.0,
        StatusCode::BAD_REQUEST
    );
    assert!(!std::path::Path::new(draft["result_path"].as_str().unwrap()).exists());
    h.close().await;
}

#[tokio::test]
async fn context_only_draft_needs_neither_a_user_task_nor_a_tool_or_delivery() {
    let h = reactive_harness().await;
    let start = next_morning(&h);
    let detail = "我想把家里以前在渡口的照片整理成相册。地点还没有核实。";
    let goal = "根据相册资料整理一个待核实的问题";
    let draft = "照片标了渡口，但地点还没确定。可以问家人那座渡口叫什么。";
    let job = data::id();
    h.app.db.lock().execute(
        "INSERT INTO jobs(id,kind,objective,status,due_at,created_at) VALUES(?,'cold_start','已授权的资料','done',?,?)",
        rusqlite::params![job,start,start]).unwrap();
    h.app
        .db
        .store_classified(
            &data::id(),
            "album.md",
            &[crate::memory::Item {
                text: detail.into(),
                kind: Some("plan".into()),
                replaces: vec![],
            }],
            &[job],
        )
        .unwrap();
    let note = h.app.db.memories().unwrap()[0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    *h.fake.heartbeat_action.lock().unwrap() = "draft".into();
    *h.fake.scripted_goal.lock().unwrap() = Some((goal.into(), draft.into()));
    assert!(h.app.router.config().exploration_goal.is_empty());
    crate::heartbeat::tick(&h.app, start).await.unwrap();
    let goals = crate::execution::list(&h.app).unwrap();
    assert_eq!(goals.len(), 1);
    let result = &goals[0];
    assert_eq!(result["mode"], "draft");
    assert_eq!(result["autonomous"], true);
    assert_eq!(result["status"], "done");
    assert_eq!(result["objective"], goal);
    assert_eq!(result["output"], draft);
    let path = std::path::Path::new(result["result_path"].as_str().unwrap());
    assert!(std::fs::read_to_string(path).unwrap().contains(draft));
    let requests = h.fake.requests.lock().unwrap().clone();
    let mode = requests
        .iter()
        .find(|r| r["questions"]["mode"].is_object())
        .unwrap();
    let current = &mode["state"]["context"]["current_event"];
    assert_eq!(current["new_notes"][0]["kind"], "plan");
    assert_eq!(current["new_notes"][0]["text"], detail);
    assert!(mode["questions"]["mode"]["criteria"]["draft"].is_string());
    assert_eq!(mode["state"]["tool_sets"]["draft"], json!([]));
    assert!(requests.iter().all(|r| r.get("tools").is_none()));
    crate::heartbeat::tick(&h.app, start + 60_000)
        .await
        .unwrap();
    assert_eq!(h.fake.requests.lock().unwrap().len(), requests.len());
    assert!(h.app.db.messages(1).unwrap().is_empty());
    for table in ["workspace_events", "outbox", "execution_steps"] {
        assert_eq!(
            h.app
                .db
                .lock()
                .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r
                    .get::<_, i64>(0))
                .unwrap(),
            0
        );
    }
    h.app
        .db
        .forget_memory(&note, &h.app.workspace.root)
        .unwrap();
    assert!(!path.exists());
    let erased = &crate::execution::list(&h.app).unwrap()[0];
    assert_eq!(erased["status"], "cancelled");
    assert_eq!(erased["retryable"], false);
    assert!(!erased.to_string().contains("渡口"));
    let url = format!("/api/goals/{}/retry", result["id"].as_str().unwrap());
    assert_eq!(
        h.request("POST", &url, json!({})).await.0,
        StatusCode::BAD_REQUEST
    );
    h.close().await;
}

#[tokio::test]
async fn draft_rejects_unrequested_tools_even_if_the_model_returns_them() {
    let h = reactive_harness().await;
    let guard = crate::execution::RunContext::capture(&h.app, true);
    h.app.router.settings.write().unwrap().teamorouter.model = "unexpected-tool-fixture".into();
    let id = crate::execution::create(
        &h.app,
        crate::execution::TaskMode::Draft,
        "Draft a question",
        vec![json!({"role":"user","content":"a photo with no date"})],
        &[],
        None,
        &guard,
    )
    .unwrap();
    let err = crate::execution::run(&h.app, &id, &guard, 1)
        .await
        .unwrap_err();
    assert!(err.contains("未执行工具"));
    assert!(!h.app.workspace.root.join("fixture.txt").exists());
    assert!(h.app.db.messages(1).unwrap().is_empty());
    h.close().await;
}

#[cfg(unix)]
#[tokio::test]
async fn snapshot_branches_share_only_the_initial_context_and_diverge_offline() {
    let root = tempfile::Builder::new()
        .prefix("agent-snapshot-")
        .tempdir()
        .unwrap();
    let path = root.path().canonicalize().unwrap();
    let source = path.join("person.md");
    let a = path.join("one");
    let b = path.join("two");
    let seed = include_str!("../../../examples/personal.md");
    std::fs::write(&source, seed).unwrap();
    for dir in [&a, &b] {
        assert_eq!(crate::bootstrap::seed(dir, &source).unwrap(), 1);
    }
    std::fs::write(&source, "New text must not sync").unwrap();
    assert!(crate::bootstrap::seed(&a, &source).is_err());
    let left = App::open(&a, 4317).await.unwrap();
    let right = App::open(&b, 4318).await.unwrap();
    let first = &left.db.memories().unwrap()[0];
    let second = &right.db.memories().unwrap()[0];
    assert_eq!(first["content"], seed);
    assert_eq!(first["content"], second["content"]);
    assert_ne!(first["id"], second["id"]);
    for app in [&left, &right] {
        let settings = app.router.config();
        assert!(settings.active_key().is_empty());
        assert!(!settings.guards.cloud_allowed);
        assert!(settings.primary_channel == data::PrimaryChannel::Local);
        assert_eq!(
            crate::bootstrap::public(app).unwrap()["needs_prompt"],
            false
        );
        assert!(app.db.jobs().unwrap().is_empty());
        assert_eq!(app.db.memories().unwrap()[0]["source"], "起始上下文");
        assert!(app
            .dialogue_context()
            .unwrap()
            .0
            .iter()
            .any(|m| m.to_string().contains("渡口")));
        assert!(app.loop_state().unwrap().0.to_string().contains("渡口"));
        crate::heartbeat::tick(app, data::now() + 90_000)
            .await
            .unwrap();
        assert!(app.db.calls().unwrap().is_empty());
    }
    left.db
        .add_memory("user_note", "妈妈说那时渡口还没有名字。", &[])
        .unwrap();
    assert_eq!(left.db.memories().unwrap().len(), 2);
    assert_eq!(right.db.memories().unwrap().len(), 1);
    right
        .db
        .forget_memory(second["id"].as_str().unwrap(), &right.workspace.root)
        .unwrap();
    assert!(right.db.memories().unwrap().is_empty());
    assert_eq!(left.db.memories().unwrap().len(), 2);
    left.mind.shutdown().await.unwrap();
    right.mind.shutdown().await.unwrap();
    drop((left, right));
    std::fs::remove_file(source).unwrap();
    let reopened = App::open(&a, 4317).await.unwrap();
    assert_eq!(reopened.db.memories().unwrap().len(), 2);
    assert!(!reopened.router.config().guards.cloud_allowed);
    reopened.mind.shutdown().await.unwrap();
}

#[cfg(unix)]
#[test]
fn snapshot_validation_creates_no_data_for_invalid_or_linked_sources() {
    let root = tempfile::Builder::new()
        .prefix("agent-snapshot-")
        .tempdir()
        .unwrap();
    let path = root.path().canonicalize().unwrap();
    let dir = path.join("instance");
    for (file, content) in [
        ("empty.md", ""),
        ("binary.txt", "A\0B"),
        (".env", "SECRET"),
        ("notes.key", "SECRET"),
        ("notes.txt", "real"),
    ] {
        std::fs::write(path.join(file), content).unwrap();
        if file != "notes.txt" {
            assert!(crate::bootstrap::seed(&dir, &path.join(file)).is_err());
        }
    }
    let linked = path.join("shortcut.md");
    std::os::unix::fs::symlink(path.join("notes.txt"), &linked).unwrap();
    assert!(crate::bootstrap::seed(&dir, &linked).is_err());
    assert!(!dir.exists());
    std::fs::write(path.join("notes.txt"), "中".repeat(700_000)).unwrap();
    assert!(crate::bootstrap::seed(&dir, &path.join("notes.txt")).is_err());
    assert!(!dir.exists());
}

#[tokio::test]
async fn snapshot_adds_local_context_while_cloud_is_disabled() {
    let h = Harness::new().await;
    use_jev(&h).await;
    h.app.router.settings.write().unwrap().guards.cloud_allowed = false;
    let (status, response) = h
        .request("POST", "/api/memories", json!({"content":"周日回家。"}))
        .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert!(response["id"].is_string());
    assert_eq!(h.app.db.memories().unwrap()[0]["content"], "周日回家。");
    assert!(h.fake.requests.lock().unwrap().is_empty());
    h.close().await;
}

#[tokio::test]
async fn fork_takes_committed_context_from_a_running_instance_without_replaying_it() {
    let root = TempDir::new().unwrap();
    let dir = root.path().canonicalize().unwrap();
    let parent_dir = dir.join("family album");
    let child_dir = dir.join("另一份");
    let parent = App::open(&parent_dir, 4317).await.unwrap();
    let db = &parent.db;
    let mut settings = db.settings().unwrap();
    settings.teamorouter.api_key = TEST_KEY.into();
    settings.api_key = TEST_KEY.into();
    settings.guards.cloud_allowed = true;
    settings.persona_notes = "private setting".into();
    db.save_settings(&settings).unwrap();
    let old = db.add_memory("user_note", "Unconfirmed date", &[]).unwrap();
    let keep = db
        .add_memory("user_note", "July at the ferry", &[])
        .unwrap();
    db.lock()
        .execute("INSERT INTO memory_revisions VALUES(?,?)", [&old, &keep])
        .unwrap();
    db.lock()
        .execute(
            "UPDATE agent_drive SET payload=?",
            [
                json!({"long_term":"Save our family photos","medium_term":"","short_term":""})
                    .to_string(),
            ],
        )
        .unwrap();
    db.lock()
        .execute(
            "UPDATE decision_preferences SET payload=json_set(payload,'$.message',42)",
            [],
        )
        .unwrap();
    for value in ["balanced", "concise"] {
        db.commit_adaptation(
            &data::id(),
            &[("user".into(), json!({"preferences":{"expression":value}}))],
        )
        .unwrap();
    }
    let reply = db.begin_chat(&data::id(), "Where?").unwrap().unwrap();
    db.complete_chat(&reply, "By the river.", std::slice::from_ref(&keep))
        .unwrap();
    db.lock().execute("INSERT INTO messages VALUES('prior','assistant','Older suggestion','done','proactive',?,NULL,NULL)",[data::now()]).unwrap();
    db.lock()
        .execute(
            "INSERT INTO dependencies VALUES ('message','prior','past-work'),('job','past-work',?)",
            [&keep],
        )
        .unwrap();
    db.begin_chat(&data::id(), "Unfinished turn").unwrap();
    db.create_job("reminder", "Do not repeat", 0).unwrap();
    std::fs::write(parent.workspace.root.join("secret.txt"), "parent only").unwrap();
    // The parent keeps its uncommitted write, the fork sees the previous consistent snapshot.
    db.lock()
        .execute_batch(
            "BEGIN IMMEDIATE; INSERT INTO memories VALUES('later','user_note','New fact',1);",
        )
        .unwrap();
    assert_eq!(
        crate::bootstrap::fork(&child_dir, &parent_dir).unwrap(),
        (2, 3)
    );
    db.lock().execute_batch("COMMIT").unwrap();
    assert!(crate::bootstrap::fork(&child_dir, &parent_dir).is_err());
    assert!(crate::bootstrap::fork(&parent.workspace.root.join("nested"), &parent_dir).is_err());
    let child = App::open(&child_dir, 4318).await.unwrap();
    let config = child.router.config();
    assert!(!config.guards.cloud_allowed);
    assert!(config.api_key.is_empty() && config.teamorouter.api_key.is_empty());
    assert_ne!(config.persona_notes, "private setting");
    assert!(config.primary_channel == data::PrimaryChannel::Local);
    assert_eq!(
        crate::bootstrap::public(&child).unwrap()["needs_prompt"],
        false
    );
    assert!(!child.workspace.root.join("secret.txt").exists());
    assert!(child.db.jobs().unwrap().is_empty());
    assert!(child.db.calls().unwrap().is_empty());
    assert!(crate::execution::list(&child).unwrap().is_empty());
    let messages = child.db.messages(10).unwrap();
    assert_eq!(messages.len(), 3);
    assert!(messages
        .iter()
        .all(|m| m["mode"] == "history" && m["status"] == "done"));
    assert_eq!(messages[2]["content"], "Older suggestion");
    assert!(crate::skills::sources(&child.db)
        .unwrap()
        .as_array()
        .unwrap()
        .is_empty());
    assert_eq!(crate::decision_tree::public(&child).unwrap()["message"], 42);
    assert_eq!(
        child.db.adaptive_profiles().unwrap()["user"]["preferences"]["expression"],
        "concise"
    );
    let (state, _) = child.loop_state().unwrap();
    assert_eq!(state["purpose"]["long_term"], "Save our family photos");
    assert!(state.to_string().contains("July at the ferry"));
    assert!(state.to_string().contains("分身前的历史对话"));
    for absent in [
        "Unconfirmed date",
        "New fact",
        "Unfinished turn",
        "Do not repeat",
        TEST_KEY,
    ] {
        assert!(!state.to_string().contains(absent));
    }
    let observe = |time| {
        crate::stimulus::observe(&child.db.lock(), time, &data::id(), &[], "")
            .unwrap()
            .unwrap()
    };
    assert_eq!(observe(0)["changes"], json!(["day"]));
    child
        .db
        .add_memory("user_note", "New account", &[])
        .unwrap();
    assert_eq!(observe(60_000)["changes"], json!(["note"]));
    child
        .db
        .forget_memory(&keep, &child.workspace.root)
        .unwrap();
    assert!(!child
        .db
        .messages(10)
        .unwrap()
        .iter()
        .any(|m| m["id"] == reply));
    assert!(
        !child
            .db
            .messages(10)
            .unwrap()
            .iter()
            .any(|m| m["id"] == "prior"),
        "a message derived through a job must follow its original evidence"
    );
    let pending = dir.join("during-erasure");
    assert!(crate::bootstrap::fork(&pending, &child_dir).is_err());
    assert!(!pending.exists());
    assert!(db.messages(10).unwrap().iter().any(|m| m["id"] == reply));
    assert!(db
        .messages(10)
        .unwrap()
        .iter()
        .any(|m| m["status"] == "pending"));
    assert_eq!(db.jobs().unwrap()[0]["status"], "queued");
    assert_eq!(
        db.relevant_memories("New fact", 1).unwrap()[0]["id"],
        "later"
    );
    parent.mind.shutdown().await.unwrap();
    child.mind.shutdown().await.unwrap();
}

#[tokio::test]
async fn recall_local_search_finds_and_removes_records_beyond_the_recent_view() {
    let h = reactive_harness().await;
    let db = &h.app.db;
    let text = format!("{}青石渡 / Old ferry ticket", "手记。".repeat(500));
    let target = db.add_memory("user_note", &text, &[]).unwrap();
    let stale = db.add_memory("user_note", "青石渡的旧推测", &[]).unwrap();
    db.lock()
        .execute(
            "INSERT INTO memory_revisions VALUES(?,?)",
            [&stale, &target],
        )
        .unwrap();
    db.lock()
        .execute(
            "WITH RECURSIVE n(i) AS (VALUES(1) UNION ALL SELECT i+1 FROM n WHERE i<220)
         INSERT INTO memories SELECT 'other-'||i, 'user_note','阅读记录 '||i, ?+i FROM n",
            [data::now()],
        )
        .unwrap();
    assert!(!db.memories().unwrap().iter().any(|m| m["id"] == target));
    let before = crate::stimulus::Evidence::read(&db.lock()).unwrap();
    let endpoint = "/api/memories/search";
    for cue in ["青石渡", "渡", "FERRY", "票据 ferry"] {
        let (status, result) = h.request("POST", endpoint, json!({"query":cue})).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(result["items"].as_array().unwrap().len(), 1);
        assert_eq!(result["items"][0]["content"], text);
        assert_eq!(result["more"], false);
    }
    let (_, many) = h
        .request("POST", endpoint, json!({"query":"阅读记录"}))
        .await;
    assert_eq!(many["items"].as_array().unwrap().len(), 30);
    assert_eq!(many["more"], true);
    for query in ["  ".to_string(), "界".repeat(721)] {
        assert_eq!(
            h.request("POST", endpoint, json!({"query":query})).await.0,
            StatusCode::BAD_REQUEST
        );
    }
    assert_eq!(crate::stimulus::Evidence::read(&db.lock()).unwrap(), before);
    assert!(h.fake.requests.lock().unwrap().is_empty());
    assert!(db.calls().unwrap().is_empty());
    assert_eq!(
        h.request("DELETE", &format!("/api/memories/{target}"), json!({}))
            .await
            .0,
        StatusCode::OK
    );
    let (_, result) = h.request("POST", endpoint, json!({"query":"ferry"})).await;
    assert_eq!(result["items"], json!([]));
    h.close().await;
}

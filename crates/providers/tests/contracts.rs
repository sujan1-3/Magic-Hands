use magichands_providers::*;
use serde_json::{Value, json};

fn route(p: Provider) -> Route {
    Route {
        provider: p,
        endpoint: "http://127.0.0.1:11434/v1".into(),
    }
}
fn fixtures() -> Vec<Value> {
    serde_json::from_str(include_str!("fixtures/contracts.json")).unwrap()
}
#[test]
fn all_protocols() {
    let mut providers = Vec::new();
    for f in fixtures() {
        let p: Provider = serde_json::from_value(f["provider"].clone()).unwrap();
        providers.push(p);
        let m = models(p, &f["catalog"]).unwrap();
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].id, "model-a");
        let (path, body) = route(p)
            .request("model-a", Role::Planner, "Copy article", &m[0].profile)
            .unwrap();
        assert_eq!(path.path(), f["path"].as_str().unwrap());
        let req = route(p)
            .authorize(client().unwrap().post(path), "fixture")
            .unwrap()
            .build()
            .unwrap();
        let header = match p {
            Provider::Anthropic => "x-api-key",
            Provider::Gemini => "x-goog-api-key",
            _ => "authorization",
        };
        assert!(req.headers().contains_key(header));
        assert!(!req.url().as_str().contains("fixture"));
        if p == Provider::Plan {
            let o = body.as_object().unwrap();
            assert_eq!(o.len(), 5);
            for k in ["model", "stream", "store", "input", "instructions"] {
                assert!(o.contains_key(k))
            }
            assert_eq!(body["store"], false);
            assert_eq!(body["stream"], true);
            assert_eq!(body["input"][0]["role"], "user");
        }
        if p == Provider::Openrouter {
            assert!(m[0].profile.tools && m[0].profile.vision);
            assert_eq!(m[0].profile.context, Some(12345));
            assert_eq!(m[0].profile.cost_out, Some(5.0))
        }
        let data = f["reply"]
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| f["reply"].to_string());
        let output = decode(p, data.as_bytes()).unwrap();
        assert_eq!(
            output,
            Output {
                script: "done".into(),
                input: Some(21),
                output: Some(1)
            }
        );
    }
    for p in [
        Provider::Openai,
        Provider::Plan,
        Provider::Gemini,
        Provider::Anthropic,
        Provider::Openrouter,
        Provider::Compatible,
    ] {
        assert!(providers.contains(&p))
    }
}
#[test]
fn partial_limit_and_unsupported() {
    let partial = "data: {\"type\":\"response.output_text.delta\",\"delta\":\"done\"}\n\n";
    for failure in [
        "",
        "data: [DONE]\n\n",
        "data: {\"type\":\"response.failed\"}\n\n",
        "data: {\"type\":\"response.incomplete\"}\n\n",
    ] {
        assert!(decode(Provider::Plan, format!("{partial}{failure}").as_bytes()).is_err())
    }
    for err in [
        json!({"type":"error","code":"subscription_sharing_usage_limit_exceeded"}),
        json!({"type":"response.failed","response":{"error":{"code":"subscription_sharing_usage_limit_exceeded"}}}),
    ] {
        assert_eq!(
            decode(
                Provider::Plan,
                format!("{partial}data: {err}\n\n").as_bytes()
            )
            .unwrap_err(),
            PLAN_LIMIT
        )
    }
    assert_eq!(problem(429, &Value::Null, true), PLAN_LIMIT);
    assert_ne!(problem(429, &Value::Null, false), PLAN_LIMIT);
    assert!(problem(403, &Value::Null, true).contains("denied"));
    assert!(
        decode(
            Provider::Compatible,
            br#"{"choices":[{"finish_reason":"length","message":{"content":"done"}}]}"#
        )
        .is_err()
    )
}
#[test]
fn endpoint_isolation() {
    for endpoint in [
        "http://example.test",
        "https://user:pass@example.test",
        "https://test/#frag",
        "https://test?key=no",
        "file:///tmp/a",
        "http://127.0.0.1.evil.test",
    ] {
        let r = Route {
            provider: Provider::Compatible,
            endpoint: endpoint.to_string(),
        };
        assert!(r.base().is_err());
    }
    let mut r = route(Provider::Compatible);
    let slot = r.slot().unwrap();
    r.endpoint = "http://127.0.0.1:9999/v1".into();
    assert_ne!(slot, r.slot().unwrap());
    assert_ne!(
        route(Provider::Openai).slot().unwrap(),
        route(Provider::Plan).slot().unwrap()
    );
    assert!(
        r.request("../invalid", Role::Actor, "task", &Profile::default())
            .is_err()
    );
    assert!(
        r.request("ok", Role::Actor, "my password", &Profile::default())
            .is_err()
    )
}
#[test]
fn completed_scripts_only() {
    for s in [
        "",
        "some text",
        "done\ndone",
        "click @copy \"Copy\"",
        "open app \"Notes\"\nkey ctrl+s",
    ] {
        assert!(validate_script(s).is_err())
    }
    assert!(validate_script("click @copy \"Copy\"\ndone").is_ok())
}
#[tokio::test]
async fn switching_stops_old_work() {
    let mut router = Switch::default();
    let old = router.begin(10).unwrap();
    let wait =
        tokio::spawn(async move { old.run_until_cancelled(std::future::pending::<()>()).await });
    let current = router.begin(11).unwrap();
    assert_eq!(wait.await.unwrap(), None);
    assert!(router.begin(9).is_err());
    router.stop(10);
    assert!(!current.is_cancelled());
    router.stop(12);
    assert!(current.is_cancelled())
}

#[test]
fn recorded_ollama_reply_and_missing_wait() {
    use magichands_core::{Command, Session, Status};
    let reply = decode(Provider::Compatible, include_bytes!("fixtures/ollama.json")).unwrap();
    assert_eq!(reply.input, Some(262));
    for source in [&reply.script, &reply.script.replace("wait ready 500\n", "")] {
        let input = validate_script(source).unwrap();
        assert_eq!(input, reply.script);
        let mut session = Session::default();
        session.command(Command::Start {
            id: "custom".into(),
            input,
            day: 1,
            month: 1,
        });
        for _ in 0..20 {
            if session.status != Status::Running {
                break;
            }
            session.command(Command::Tick {
                epoch: session.epoch,
            });
        }
        assert_eq!(session.status, Status::Done);
        assert!(session.desk.saved);
        assert_eq!(session.desk.note, "Bring tea");
    }
    let overflow = format!(
        "{}done",
        "open app \"Notes\"\ntype @note \"text\"\n".repeat(12)
    );
    assert!(validate_script(&overflow).is_err());
    assert!(problem(400, &json!({"error":"invalid_grant"}), true).contains("Sign in again"));
}

#[test]
fn windows_model_has_no_raw_input_or_process_authority() {
    let ok = r#"{"action":"note","value":"Pack a raincoat"}"#;
    assert_eq!(windows_proposal(ok), Ok("note Pack a raincoat".into()));
    for raw in [
        r#"{"action":"type","value":"anything"}"#,
        r#"{"action":"note","value":"private","file":"somewhere"}"#,
        r#"{"action":"rename","value":"../report"}"#,
        r#"{"action":"appearance","value":"dark\nsearch test"}"#,
    ] {
        assert!(windows_proposal(raw).is_err());
    }
}

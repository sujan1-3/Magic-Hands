//! Opt-in only. A hosted route needs an explicit model and a key piped on stdin.
use magichands_providers::{Profile, Provider, Role, Route, client, generate, list};
use std::{
    env,
    io::{self, Read},
};

#[tokio::test]
#[ignore = "Requires MAGICHANDS_LIVE=1 and an explicit route"]
async fn smoke() {
    if env::var("MAGICHANDS_LIVE").as_deref() != Ok("1") {
        return;
    }
    let provider: Provider = serde_json::from_value(
        env::var("MAGICHANDS_PROVIDER")
            .expect("Choose provider")
            .into(),
    )
    .unwrap();
    assert_ne!(
        provider,
        Provider::Plan,
        "Use the native browser flow for subscriptions"
    );
    let route = Route {
        provider,
        endpoint: env::var("MAGICHANDS_ENDPOINT").unwrap_or_default(),
    };
    let model = env::var("MAGICHANDS_MODEL").expect("Choose model");
    let mut secret = String::new();
    if provider != Provider::Compatible || env::var("MAGICHANDS_READ_STDIN").as_deref() == Ok("1") {
        io::stdin().read_to_string(&mut secret).unwrap();
    }
    let client = client().unwrap();
    let models = list(&client, &route, secret.trim()).await.unwrap();
    assert!(
        models.iter().any(|m| m.id == model),
        "Model absent from discovery"
    );
    let task = "Write a note saying Bring tea and save it. Use exactly the example action lines, including done.";
    let output = generate(
        &client,
        &route,
        secret.trim(),
        &model,
        Role::Planner,
        task,
        &Profile {
            system: true,
            ..Profile::default()
        },
    )
    .await
    .unwrap();
    let mut session = magichands_core::Session::default();
    use magichands_core::{Command, Status};
    session.command(Command::Start {
        id: "custom".into(),
        input: output.script,
        day: 1,
        month: 1,
    });
    for _ in 0..106 {
        if session.status != Status::Running {
            break;
        }
        session.command(Command::Tick {
            epoch: session.epoch,
        });
    }
    assert_eq!(session.status, Status::Done);
    assert!(session.desk.saved && session.desk.note.contains("tea"));
    println!(
        "Discovered model, received a complete plan, verified note save. Usage {:?} in / {:?} out.",
        output.input, output.output
    );
}

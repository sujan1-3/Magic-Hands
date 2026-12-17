//! Opt-in planner benchmark. Contains only generated fixtures, never a live window.
use magichands_core::supervised::{Mode, Node, Screen, Turn, parse, policy};
use magichands_providers::{Provider, Route, client, supervised::step};
use std::{env, time::Instant};

#[tokio::main]
async fn main() {
    let provider = match env::var("MH_BENCH_ROUTE").as_deref() {
        Ok("ollama") => Provider::Compatible,
        Ok("gemini") => Provider::Gemini,
        _ => panic!("Select MH_BENCH_ROUTE=ollama or gemini explicitly."),
    };
    let model = env::var("MH_BENCH_MODEL").expect("Select MH_BENCH_MODEL");
    let route = Route {
        provider,
        endpoint: env::var("MH_BENCH_ENDPOINT").unwrap_or("http://127.0.0.1:11434/v1".into()),
    };
    let key = if provider == Provider::Gemini {
        env::var("GEMINI_API_KEY").expect("Configure Gemini developer key locally")
    } else {
        assert_eq!(route.base().unwrap().host_str(), Some("127.0.0.1"));
        String::new()
    };
    let client = client().unwrap();
    let mut times = vec![];
    let mut correct = 0;
    for i in 0..10 {
        let names = ["Cedar", "Pine", "Ash", "Oak", "Fir"];
        let mut screen = Screen {
            app: "sample.exe".into(),
            nodes: vec![],
            pointed: None,
        };
        for (k, name) in names.iter().enumerate() {
            let top = k as i32 * 40;
            screen.nodes.push(Node {
                id: format!("@e{}", k + 1),
                parent: None,
                role: "button".into(),
                name: name.to_string(),
                state: "enabled".into(),
                bounds: [0, top, 90, top + 35],
            });
        }
        let k = (i * 3 + 1) % 5;
        let mode = if i < 5 { Mode::Do } else { Mode::Guide };
        let verb = if mode == Mode::Do { "click" } else { "point" };
        let task = format!("Please {verb} the {} button.", names[k]);
        let turn = Turn {
            mode,
            task: &task,
            step: 1,
            previous: &[],
            untrusted_screen: &screen,
        };
        let now = Instant::now();
        let reply = step(&client, &route, &key, &model, &turn, None).await;
        let elapsed = now.elapsed().as_millis();
        let ok = match reply {
            Ok(reply) => {
                let action = parse(&reply.script).unwrap();
                policy(mode, &screen, &action, &task, "").is_ok()
                    && action.target == screen.nodes[k].id
                    && reply.script.to_ascii_lowercase().starts_with(verb)
            }
            Err(supervised_error) if supervised_error == magichands_core::supervised::BAD => false,
            Err(e) => {
                eprintln!("Stopped after {} steps. {e}", times.len());
                std::process::exit(1)
            }
        };
        correct += usize::from(ok);
        times.push(elapsed);
        println!("{} {}ms valid_target={ok}", i + 1, elapsed);
    }
    times.sort();
    println!(
        "Synthetic planner n=10 correct={correct} p50={}ms p95={}ms",
        times[4], times[9]
    );
}

use magichands_core::{Command::*, Session, Status, desktop::Desktop, dsl::parse};
use std::{hint::black_box, time::Instant};
fn report(name: &str, mut samples: Vec<u128>) {
    samples.sort_unstable();
    println!(
        "{} n={} p50={} ns p95={} ns",
        name,
        samples.len(),
        samples[samples.len() / 2],
        samples[samples.len() * 95 / 100]
    );
}
fn main() {
    let mut ticks = Vec::new();
    let mut runs = Vec::new();
    let mut policy = Vec::new();
    let a = parse("click @copy \"Copy article\"").unwrap();
    for i in 0..1100 {
        let desk = Desktop::default();
        let now = Instant::now();
        black_box(desk.check(black_box(&a), false));
        if i >= 100 {
            policy.push(now.elapsed().as_nanos())
        }
        let mut s = Session::default();
        let start = Instant::now();
        s.command(Start {
            id: "clip".into(),
            input: String::new(),
            day: 1,
            month: 1,
        });
        while s.status == Status::Running {
            let t = Instant::now();
            s.command(Tick { epoch: s.epoch });
            if i >= 100 {
                ticks.push(t.elapsed().as_nanos())
            }
        }
        assert_eq!(s.status, Status::Done);
        if i >= 100 {
            runs.push(start.elapsed().as_nanos())
        }
    }
    report("policy", policy);
    report("loop tick", ticks);
    report("complete clip task", runs)
}

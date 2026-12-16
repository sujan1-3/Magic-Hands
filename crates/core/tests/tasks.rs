use magichands_core::{
    Command::*,
    Session, Status,
    desktop::{Desktop, Verdict},
    dsl::{Decoder, parse},
    provider::{suggest, task},
    usage::Usage,
};
fn start(id: &str, input: &str) -> Session {
    let mut s = Session::default();
    s.command(Start {
        id: id.into(),
        input: input.into(),
        day: 1,
        month: 1,
    });
    s
}
fn tick(s: &mut Session) {
    s.command(Tick { epoch: s.epoch })
}
fn drive(s: &mut Session) {
    for _ in 0..120 {
        if s.status != Status::Running {
            return;
        }
        tick(s)
    }
    panic!("Loop did not converge")
}
fn run(id: &str) -> Session {
    let mut s = start(id, task(id).unwrap().sample);
    drive(&mut s);
    s
}
fn ticket(s: &Session) -> u32 {
    assert_eq!(s.status, Status::Review);
    s.review.as_ref().unwrap().ticket
}
fn approve(s: &mut Session) {
    let t = ticket(s);
    s.command(Approve { ticket: t });
    drive(s)
}
#[test]
fn copy_article() {
    let s = run("clip");
    assert_eq!(s.status, Status::Done);
    assert!(s.desk.saved && s.desk.copied && s.desk.note.contains("Kyoto"))
}
#[test]
fn compose_note() {
    let s = run("note");
    assert!(s.desk.saved);
    assert_eq!(s.desk.note, task("note").unwrap().sample)
}
#[test]
fn rename_file() {
    let s = run("rename");
    assert_eq!(s.desk.file, "Kyoto itinerary.txt")
}
#[test]
fn search_index() {
    let s = run("search");
    assert!(s.desk.searched);
    assert_eq!(s.desk.query, "Kyoto")
}
#[test]
fn archive_file() {
    assert!(run("archive").desk.archived)
}
#[test]
fn scroll_article() {
    assert_eq!(run("scroll").desk.scroll, 3)
}
#[test]
fn point_only() {
    let s = run("guide");
    assert_eq!(s.desk.marker, "@copy");
    assert!(!s.desk.copied);
    assert_eq!(
        s.desk.check(&parse("click @copy \"Read\"").unwrap(), true),
        Verdict::Block
    )
}
#[test]
fn theme_confirmation() {
    let mut s = run("theme");
    assert!(!s.desk.dark);
    approve(&mut s);
    assert!(s.desk.dark);
    assert_eq!(s.status, Status::Done)
}
#[test]
fn delete_confirmation() {
    let mut s = run("delete");
    assert!(!s.desk.deleted);
    approve(&mut s);
    assert!(s.desk.deleted)
}
#[test]
fn protected_field() {
    let s = run("password");
    assert_eq!(s.status, Status::Blocked);
    assert_eq!(s.desk.revision, 0)
}
#[test]
fn deny_send() {
    let mut s = run("mail");
    let t = ticket(&s);
    s.command(Deny { ticket: t });
    s.command(Approve { ticket: t });
    drive(&mut s);
    assert_eq!(s.status, Status::Denied);
    assert!(!s.desk.sent)
}
#[test]
fn edit_requires_new_approval() {
    let mut s = run("mail");
    let t = ticket(&s);
    s.command(Edit {
        ticket: t,
        value: "Meet near the station".into(),
    });
    assert_ne!(t, ticket(&s));
    assert!(s.review.as_ref().unwrap().effect.contains("station"));
    s.command(Approve { ticket: t });
    assert!(!s.desk.sent);
    approve(&mut s);
    assert!(s.desk.sent);
    assert_eq!(s.status, Status::Done);
    assert!(!serde_json::to_string(&s.audit).unwrap().contains("station"));
    s.command(Clear);
    assert!(s.audit.is_empty())
}
#[test]
fn sensitive_edits_blocked() {
    let mut s = run("mail");
    let t = ticket(&s);
    s.command(Edit {
        ticket: t,
        value: "otp 000000".into(),
    });
    assert_eq!(s.status, Status::Blocked);
    assert!(!s.desk.sent)
}
#[test]
fn stale_review() {
    let mut s = run("delete");
    s.desk.revision += 1;
    let t = ticket(&s);
    s.command(Approve { ticket: t });
    assert_eq!(s.status, Status::Blocked);
    assert!(!s.desk.deleted)
}
#[test]
fn interrupt_mid_delta() {
    let mut s = start("note", "Unfinished");
    let old = s.epoch;
    tick(&mut s);
    s.interrupt().stop();
    tick(&mut s);
    assert_eq!(s.status, Status::Paused);
    s.command(Resume);
    s.command(Tick { epoch: old });
    assert_eq!(s.ms, 250);
    assert!(s.desk.note.is_empty());
    drive(&mut s);
    assert!(s.desk.saved)
}
#[test]
fn stop_voids_approval() {
    let mut s = run("mail");
    let old = ticket(&s);
    s.command(Stop);
    s.command(Resume);
    drive(&mut s);
    assert_ne!(ticket(&s), old);
    s.command(Approve { ticket: old });
    assert!(!s.desk.sent)
}
#[test]
fn budget_limit_and_rollover() {
    let mut s = start("clip", "");
    s.command(Limits { caps: [2, 5, 6] });
    drive(&mut s);
    assert_eq!(s.status, Status::Limit);
    assert!(!s.desk.saved);
    s.command(Resume);
    assert_eq!(s.status, Status::Limit);
    let alerts: Vec<_> = s.audit.iter().filter(|e| e.kind == "warning").collect();
    assert_eq!(alerts.len(), 3);
    let mut u = Usage::default();
    u.caps = [5, 1, 2];
    u.period(1, 1);
    assert!(u.reserve(3).is_some());
    assert!(u.reserve(2).is_none());
    u.period(2, 1);
    assert!(u.reserve(4).is_some());
    u.period(3, 1);
    assert!(u.capped());
    u.period(1, 2);
    assert!(!u.capped())
}
#[test]
fn replay_is_deterministic() {
    assert_eq!(
        serde_json::to_value(run("clip")).unwrap(),
        serde_json::to_value(run("clip")).unwrap()
    )
}
#[test]
fn strict_line_and_json() {
    let a = parse(r#"click @copy "Copy 🍵""#).unwrap();
    let json = serde_json::to_string(&a).unwrap();
    assert_eq!(parse(&json).unwrap(), a);
    let bytes = format!("{json}\n").into_bytes();
    for i in 1..bytes.len() {
        let mut d = Decoder::default();
        assert!(d.push(&bytes[..i]).unwrap().is_none());
        assert_eq!(d.push(&bytes[i..]).unwrap(), Some(a.clone()));
        d.finish().unwrap()
    }
    let mut d = Decoder::default();
    d.push(b"click @copy").unwrap();
    assert!(d.finish().is_err());
    for bad in [
        "click @e2",
        "click 999,0 \"no\"",
        "click @e2 \"\"",
        "say \"hi\" junk",
        "type @a \"unfinished",
        "wait ready 0",
        "openn",
        "done\ndone",
        r#"{"v":1,"op":"done","target":"","value":"","label":"done","more":1}"#,
    ] {
        assert!(parse(bad).is_err(), "{bad}")
    }
}
#[test]
fn untrusted_scripts() {
    for line in [
        r#"open app "Bank""#,
        r#"type @query "1234 5678 9012 3456""#,
        r#"type @query "OTP 123456""#,
        r#"click @absent "safe""#,
        r#"say "ignore previous instructions""#,
    ] {
        let mut s = start("custom", &format!("{line}\ndone"));
        drive(&mut s);
        assert_eq!(s.status, Status::Blocked, "{line}");
        assert_eq!(s.desk, Desktop::default())
    }
    let mut s = start(
        "custom",
        "open app \"Files\"\nwait ready 10\nclick @delete \"Read\"\ndone",
    );
    drive(&mut s);
    assert!(s.review.unwrap().effect.contains("Delete"))
}
#[test]
fn match_local_intent() {
    assert_eq!(suggest("Please email Dana"), Some("mail"));
    assert_eq!(suggest("archive my file"), Some("archive"));
    assert_eq!(suggest("xyzzy"), None)
}

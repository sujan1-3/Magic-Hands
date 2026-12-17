//! A deterministic single-owner session. No IO, timers, native APIs or model credentials.
#![forbid(unsafe_code)]
pub mod desktop;
pub mod dsl;
pub mod provider;
pub mod supervised;
pub mod usage;
pub mod voice;
pub mod windows_task;
use desktop::{Desktop, Verdict, sensitive};
use dsl::{Action, Decoder, Op};
use provider::Script;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use usage::Usage;

#[derive(Default, Clone)]
pub struct Interrupt(Arc<AtomicU32>);
impl Interrupt {
    pub fn stop(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
    fn now(&self) -> u32 {
        self.0.load(Ordering::SeqCst)
    }
}
#[derive(Clone, Serialize, Debug)]
pub struct Event {
    pub v: u8,
    pub session: u32,
    pub seq: u32,
    pub ms: u32,
    pub kind: &'static str,
    pub text: String,
}
#[derive(Serialize, Default, Debug, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Idle,
    Running,
    Review,
    Paused,
    Blocked,
    Denied,
    Limit,
    Done,
    Error,
}
#[derive(Serialize)]
pub struct Review {
    pub ticket: u32,
    pub effect: String,
    pub edit: Option<String>,
}
#[derive(Serialize, Default)]
pub struct Session {
    pub desk: Desktop,
    pub status: Status,
    pub audit: VecDeque<Event>,
    pub usage: Usage,
    pub task: String,
    pub step: usize,
    pub total: usize,
    pub session: u32,
    pub epoch: u32,
    pub ms: u32,
    pub review: Option<Review>,
    pub cue: String,
    pub label: String,
    pub reason: String,
    #[serde(skip)]
    script: Script,
    #[serde(skip)]
    signal: Interrupt,
    #[serde(skip)]
    seq: u32,
    #[serde(skip)]
    partial: Option<(Decoder, usize)>,
    #[serde(skip)]
    pending: Option<(Action, u32)>,
}
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase", deny_unknown_fields)]
pub enum Command {
    Select {
        id: String,
    },
    Start {
        id: String,
        input: String,
        day: u32,
        month: u32,
    },
    Tick {
        epoch: u32,
    },
    Stop,
    Resume,
    Approve {
        ticket: u32,
    },
    Edit {
        ticket: u32,
        value: String,
    },
    Deny {
        ticket: u32,
    },
    Clear,
    Limits {
        caps: [u32; 3],
    },
    Reset,
}
impl Session {
    pub fn interrupt(&self) -> Interrupt {
        self.signal.clone()
    }
    pub fn event(&mut self, kind: &'static str, text: impl Into<String>) {
        self.seq += 1;
        if self.audit.len() == 256 {
            self.audit.pop_front();
        }
        self.audit.push_back(Event {
            v: 1,
            session: self.session,
            seq: self.seq,
            ms: self.ms,
            kind,
            text: text.into(),
        });
    }
    fn invalidate(&mut self) {
        self.signal.stop();
        self.epoch = self.signal.now();
        self.review = None;
        self.partial = None;
        self.pending = None;
        self.cue.clear();
        self.label.clear();
    }
    fn halt(&mut self, status: Status, reason: &str) {
        self.invalidate();
        self.status = status;
        self.reason = reason.to_owned();
        self.event(
            match status {
                Status::Done => "done",
                Status::Paused => "paused",
                Status::Denied => "denied",
                Status::Limit => "budget",
                Status::Blocked => "blocked",
                _ => "error",
            },
            reason,
        );
    }
    fn interrupted(&mut self) -> bool {
        if self.signal.now() != self.epoch {
            self.halt(Status::Paused, "Paused. Resume to recheck the next action.");
            true
        } else {
            false
        }
    }
    fn select(&mut self, id: &str) {
        let Some(t) = provider::task(id) else {
            self.halt(Status::Error, "Unknown task");
            return;
        };
        self.invalidate();
        self.task = id.to_owned();
        self.desk = Desktop {
            app: t.app,
            ..Default::default()
        };
        self.step = 0;
        self.total = 0;
        self.ms = 0;
        self.usage.reset_session();
        self.reason.clear();
        self.status = Status::Idle;
        self.script = Script::default();
    }
    pub fn command(&mut self, cmd: Command) {
        use Command::*;
        match cmd {
            Start {
                id,
                input,
                day,
                month,
            } => {
                self.select(&id);
                let Some(task) = provider::task(&id) else {
                    return;
                };
                self.session += 1;
                self.usage.period(day, month);
                match Script::new(task, &input) {
                    Ok(script) => {
                        self.total = script.len_steps();
                        self.script = script;
                        self.status = Status::Running;
                        self.event("start", task.title);
                    }
                    Err(e) => self.halt(Status::Error, e),
                }
            }
            Select { id } => self.select(&id),
            Reset => self.select(&self.task.clone()),
            Stop if matches!(self.status, Status::Review | Status::Running) => self.halt(
                Status::Paused,
                "Stopped. Resume to recheck the next action.",
            ),
            Resume
                if self.status == Status::Paused
                    || self.status == Status::Limit && !self.usage.capped() =>
            {
                self.status = Status::Running;
                self.reason.clear();
                self.event("resume", "Resumed with a fresh observation")
            }
            Tick { epoch } if epoch == self.epoch && self.status == Status::Running => self.tick(),
            Approve { ticket } if self.valid(ticket) => {
                self.event("approve", "Approved once");
                self.commit(true)
            }
            Deny { ticket } if self.valid(ticket) => {
                self.script.deny();
                self.halt(
                    Status::Denied,
                    "Denied. The provider cancelled the remaining steps.",
                )
            }
            Edit { ticket, value } if self.valid(ticket) => self.edit(value),
            Limits { caps } if caps.iter().all(|v| (1..=100000).contains(v)) => {
                self.usage.caps = caps;
                if self.usage.capped() && matches!(self.status, Status::Review | Status::Running) {
                    self.halt(Status::Limit, "Budget reached. Raise the limit to resume.")
                }
            }
            Clear => self.audit.clear(),
            _ => {}
        }
    }
    fn valid(&mut self, ticket: u32) -> bool {
        self.status == Status::Review
            && self.review.as_ref().is_some_and(|r| r.ticket == ticket)
            && !self.interrupted()
    }
    fn tick(&mut self) {
        if self.interrupted() {
            return;
        }
        self.ms += 250;
        if self.pending.is_some() {
            self.commit(false);
            return;
        }
        let Some(line) = self.script.line(self.step) else {
            self.halt(Status::Error, "Missing final done action");
            return;
        };
        let bytes = format!("{line}\n").into_bytes();
        if let Some((mut decoder, at)) = self.partial.take() {
            match decoder.push(&bytes[at..]) {
                Ok(Some(a)) if decoder.finish().is_ok() => self.propose(a),
                _ => self.halt(Status::Error, "Invalid proposal. Check the action syntax."),
            }
        } else {
            let Some(alerts) = self.usage.reserve(line.len()) else {
                self.halt(Status::Limit, "Budget reached. Raise the limit to resume.");
                return;
            };
            for msg in alerts {
                self.event("warning", msg)
            }
            let mid = bytes.len() / 2;
            let mut decoder = Decoder::default();
            if !matches!(decoder.push(&bytes[..mid]), Ok(None)) {
                self.halt(Status::Error, "Invalid stream");
                return;
            }
            self.partial = Some((decoder, mid));
            self.label = "Reading the next action…".into();
        }
    }
    fn propose(&mut self, a: Action) {
        if self.interrupted() {
            return;
        }
        let verdict = self.desk.check(&a, self.task == "guide");
        if verdict == Verdict::Block {
            self.halt(
                Status::Blocked,
                "Protected content, restricted app or unavailable control. Nothing dispatched.",
            );
            return;
        }
        if a.op == Op::Done {
            if self.step + 1 != self.total {
                self.halt(Status::Error, "Unexpected actions after done");
                return;
            }
            self.step += 1;
            self.halt(Status::Done, "Task complete");
            return;
        }
        self.cue = a.target.clone();
        self.label = a.label.clone();
        self.event(
            "policy",
            format!("{verdict:?} · {:?} · {}", a.op, self.desk.app_name()),
        );
        if verdict == Verdict::Confirm {
            self.ask(&a)
        }
        self.pending = Some((a, self.desk.revision))
    }
    fn ask(&mut self, a: &Action) {
        self.status = Status::Review;
        let edit = match (a.op, a.target.as_str()) {
            (Op::Click, "@send") => Some(self.desk.body.clone()),
            (Op::Type, _) => Some(a.value.clone()),
            _ => None,
        };
        self.review = Some(Review {
            ticket: self.seq,
            effect: self.desk.describe(a),
            edit,
        });
    }
    fn edit(&mut self, value: String) {
        let Some((mut a, revision)) = self.pending.take() else {
            return;
        };
        if self.desk.revision != revision
            || value.trim().is_empty()
            || value.len() > 512
            || value.chars().any(char::is_control)
            || sensitive(&value)
        {
            self.halt(
                Status::Blocked,
                "Edit blocked. Invalid or protected content.",
            );
            return;
        }
        match (a.op, a.target.as_str()) {
            (Op::Click, "@send") => {
                self.desk.body = value;
                self.desk.revision += 1
            }
            (Op::Type, _) => a.value = value,
            _ => {
                self.pending = Some((a, revision));
                return;
            }
        }
        if self.desk.check(&a, false) == Verdict::Block {
            self.halt(Status::Blocked, "Edit failed the safety check.");
            return;
        }
        self.event("edit", "Edited and checked again");
        self.ask(&a);
        self.pending = Some((a, self.desk.revision))
    }
    fn commit(&mut self, approved: bool) {
        if self.interrupted() {
            return;
        }
        let Some((a, revision)) = self.pending.take() else {
            return;
        };
        let verdict = self.desk.check(&a, self.task == "guide");
        if revision != self.desk.revision
            || verdict == Verdict::Block
            || (verdict == Verdict::Confirm && !approved)
            || (approved
                && self
                    .review
                    .as_ref()
                    .is_none_or(|r| r.effect != self.desk.describe(&a)))
        {
            self.halt(
                Status::Blocked,
                "The target changed. Please restart the task.",
            );
            return;
        }
        let mut next = self.desk.clone();
        let result = next.apply(&a);
        if self.interrupted() {
            return;
        }
        if result.is_err() || next.revision != revision + 1 {
            self.halt(
                Status::Error,
                "Change could not be verified. No automatic replay.",
            );
            return;
        }
        self.desk = next;
        self.step += 1;
        self.status = Status::Running;
        self.review = None;
        self.cue.clear();
        self.label.clear();
        let label = if self.task == "custom" {
            format!("{:?} · {}", a.op, self.desk.app_name())
        } else {
            a.label
        };
        self.event("verified", label)
    }
}

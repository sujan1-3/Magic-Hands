//! One complete UTF-8 line is one proposal. Never dispatch a partial delta.
use serde::{Deserialize, Serialize};
pub type Result<T> = std::result::Result<T, &'static str>;
pub const MAX_LINE: usize = 2048;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Op {
    Open,
    Click,
    Type,
    Key,
    Scroll,
    Drag,
    Wait,
    Point,
    Note,
    Say,
    Confirm,
    Ask,
    Done,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Action {
    pub v: u8,
    pub op: Op,
    pub target: String,
    pub value: String,
    pub label: String,
}
pub fn point(s: &str) -> Option<(u16, u16)> {
    let (x, y) = s.split_once(',')?;
    let (x, y) = (x.parse().ok()?, y.parse().ok()?);
    (x < 960 && y < 640).then_some((x, y))
}
fn element(t: &str) -> bool {
    t.strip_prefix('@').is_some_and(|s| {
        !s.is_empty() && s.len() <= 32 && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
    })
}
impl Action {
    pub fn validate(self) -> Result<Self> {
        use Op::*;
        let t = self.target.as_str();
        let v = self.value.as_str();
        let valid = match self.op {
            Open => !t.is_empty() && t.len() <= 32 && v.is_empty(),
            Click | Point => (element(t) || point(t).is_some()) && v.is_empty(),
            Type => element(t) && !v.trim().is_empty(),
            Key => t.is_empty() && matches!(v, "ctrl+s" | "enter" | "escape"),
            Scroll => {
                element(t)
                    && v.split_once(' ').is_some_and(|(dir, n)| {
                        matches!(dir, "up" | "down")
                            && n.parse::<u8>().is_ok_and(|n| (1..=10).contains(&n))
                    })
            }
            Drag => point(t).is_some() && point(v).is_some(),
            Wait => t == "ready" && v.parse::<u16>().is_ok_and(|ms| (1..=5000).contains(&ms)),
            Note => (point(t).is_some() || element(t)) && v.is_empty(),
            Say | Confirm | Ask | Done => t.is_empty() && v.is_empty(),
        };
        if self.v != 1
            || !valid
            || self.label.trim().is_empty()
            || self.label.len() > 180
            || v.len() > 512
            || [t, v, self.label.as_str()]
                .iter()
                .any(|s| s.chars().any(|c| c.is_control()))
        {
            return Err("Invalid action, label or target");
        }
        Ok(self)
    }
}
fn word(s: &str) -> Result<(&str, &str)> {
    let s = s.trim_start();
    if s.is_empty() {
        return Err("Missing argument");
    }
    Ok(s.split_once(char::is_whitespace).unwrap_or((s, "")))
}
fn quoted(s: &str) -> Result<(String, &str)> {
    let s = s.trim_start();
    let mut stream = serde_json::Deserializer::from_str(s).into_iter::<String>();
    let text = stream
        .next()
        .and_then(|item| item.ok())
        .ok_or("Expected a quoted string")?;
    Ok((text, s[stream.byte_offset()..].trim_start()))
}
pub fn parse(line: &str) -> Result<Action> {
    use Op::*;
    if line.len() > MAX_LINE || line.contains(['\r', '\n']) {
        return Err("Invalid action length");
    }
    let line = line.trim();
    if line.starts_with('{') {
        let action: Action = serde_json::from_str(line).map_err(|_| "Invalid action JSON")?;
        return action.validate();
    }
    let (verb, args) = word(line)?;
    let mut a = Action {
        v: 1,
        op: serde_json::from_value(verb.into()).map_err(|_| "Unknown action")?,
        target: String::new(),
        value: String::new(),
        label: String::new(),
    };
    let rest = match a.op {
        Open => {
            let (what, tail) = word(args)?;
            if what != "app" {
                return Err("Expected app");
            }
            let (name, tail) = quoted(tail)?;
            a.label = format!("Open {name}");
            a.target = name;
            tail
        }
        Type => {
            let (t, tail) = word(args)?;
            a.target = t.into();
            let (v, tail) = quoted(tail)?;
            a.value = v;
            a.label = "Enter text".into();
            tail
        }
        Click | Point | Note => {
            let (t, tail) = word(args)?;
            a.target = t.into();
            tail
        }
        Key => {
            let (v, tail) = word(args)?;
            a.value = v.into();
            a.label = format!("Press {v}");
            tail
        }
        Drag => {
            let (t, tail) = word(args)?;
            let (arrow, tail) = word(tail)?;
            if arrow != "->" {
                return Err("Expected ->");
            }
            let (v, tail) = word(tail)?;
            a.target = t.into();
            a.value = v.into();
            tail
        }
        Scroll => {
            let (t, tail) = word(args)?;
            let (dir, tail) = word(tail)?;
            let (n, tail) = word(tail)?;
            a.target = t.into();
            a.value = format!("{dir} {n}");
            a.label = "Scroll".into();
            tail
        }
        Wait => {
            let (t, tail) = word(args)?;
            let (n, tail) = word(tail)?;
            a.target = t.into();
            a.value = n.into();
            a.label = "Wait for app".into();
            tail
        }
        Done => {
            a.label = "Done".into();
            args
        }
        _ => args,
    };
    if !rest.trim().is_empty() && !rest.trim_start().starts_with('#') {
        let (label, end) = quoted(rest)?;
        if !end.is_empty() && !end.starts_with('#') {
            return Err("Unexpected arguments");
        }
        a.label = label;
    }
    a.validate()
}
#[derive(Default)]
pub struct Decoder(Vec<u8>);
impl Decoder {
    pub fn push(&mut self, bytes: &[u8]) -> Result<Option<Action>> {
        if self.0.len() + bytes.len() > MAX_LINE + 1 {
            return Err("Action too long");
        }
        self.0.extend(bytes);
        if !self.0.contains(&b'\n') {
            return Ok(None);
        }
        if self.0.pop() != Some(b'\n') {
            return Err("Unexpected data after line");
        }
        let line = std::mem::take(&mut self.0);
        parse(std::str::from_utf8(&line).map_err(|_| "Invalid UTF-8")?).map(Some)
    }
    pub fn finish(self) -> Result<()> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err("Incomplete proposal")
        }
    }
}

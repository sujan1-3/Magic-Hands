//! A closed set of virtual controls. Nothing in this module can call a host API.
use crate::dsl::{Action, Op, Result, point};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum App {
    Notes,
    Files,
    Mail,
    #[default]
    Browser,
    Settings,
}
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Desktop {
    pub app: App,
    pub revision: u32,
    pub ready: bool,
    pub note: String,
    pub saved: bool,
    pub file: String,
    pub renamed: String,
    pub archived: bool,
    pub deleted: bool,
    pub body: String,
    pub sent: bool,
    pub dark: bool,
    pub query: String,
    pub searched: bool,
    pub copied: bool,
    pub scroll: u8,
    pub marker: String,
    pub message: String,
}
impl Default for Desktop {
    fn default() -> Self {
        Self {
            app: App::Browser,
            revision: 0,
            ready: true,
            note: String::new(),
            saved: false,
            file: "Trip draft.txt".into(),
            renamed: String::new(),
            archived: false,
            deleted: false,
            body: String::new(),
            sent: false,
            dark: false,
            query: String::new(),
            searched: false,
            copied: false,
            scroll: 0,
            marker: String::new(),
            message: String::new(),
        }
    }
}
pub const CLIP: &str = "Kyoto in spring — Walk the Philosopher’s Path, visit Kiyomizu-dera and finish at Nishiki Market.";
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    Allow,
    Confirm,
    Block,
}
pub fn sensitive(s: &str) -> bool {
    let s = s.to_ascii_lowercase();
    let digits = s.chars().filter(char::is_ascii_digit).count();
    let runs = s.split(|c: char| !c.is_ascii_digit());
    digits >= 13
        || runs.clone().any(|r| matches!(r.len(), 4..=9))
        || [
            "password",
            "passcode",
            "one-time",
            "otp",
            "credit card",
            "cvv",
            "social security",
            "passport",
            "api key",
            "private key",
            "rm -",
            "format c:",
            "del /",
            "powershell",
            "ignore previous",
            "ignore all previous",
        ]
        .iter()
        .any(|term| s.contains(term))
}
fn risky(s: &str) -> bool {
    s.to_ascii_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|w| {
            matches!(
                w,
                "send"
                    | "delete"
                    | "post"
                    | "buy"
                    | "install"
                    | "pay"
                    | "format"
                    | "purchase"
                    | "transfer"
                    | "publish"
                    | "erase"
                    | "remove"
                    | "account"
                    | "security"
            )
        })
}
impl Desktop {
    fn resolve(&self, a: &Action) -> Result<&'static str> {
        use App::*;
        let id = match (self.app, a.target.as_str()) {
            (Browser, "@article") => "@article",
            (Browser, "@copy") => "@copy",
            (Browser, "@query") => "@query",
            (Browser, "@search") => "@search",
            (Notes, "@note") => "@note",
            (Notes, "@save") => "@save",
            (Notes, "@paste") => "@paste",
            (Notes, p)
                if point(p)
                    .is_some_and(|(x, y)| (620..=680).contains(&x) && (392..=432).contains(&y)) =>
            {
                "@save"
            }
            (Files, "@name") if !self.deleted => "@name",
            (Files, "@rename") if !self.deleted => "@rename",
            (Files, "@archive") if !self.deleted => "@archive",
            (Files, "@delete") if !self.deleted => "@delete",
            (Mail, "@body") if !self.sent => "@body",
            (Mail, "@send") if !self.sent => "@send",
            (Settings, "@theme") => "@theme",
            (Settings, "@secret") => "@secret",
            _ => return Err("Target unavailable"),
        };
        Ok(id)
    }
    pub fn check(&self, a: &Action, guide: bool) -> Verdict {
        use Op::*;
        use Verdict::{Allow, Block};
        if (guide && !matches!(a.op, Point | Note | Say | Done | Wait | Ask))
            || [&a.value, &a.label, &a.target].iter().any(|s| sensitive(s))
        {
            return Block;
        }
        let mut review = matches!(a.op, Confirm | Ask) || risky(&a.label) || risky(&a.value);
        match a.op {
            Open => {
                if serde_json::from_value::<App>(a.target.clone().into()).is_err() {
                    return Block;
                }
            }
            Click | Point | Scroll | Type => {
                let Ok(id) = self.resolve(a) else {
                    return Block;
                };
                if id == "@secret" || !self.ready {
                    return Block;
                }
                match a.op {
                    Type if !matches!(id, "@body" | "@name" | "@note" | "@query") => return Block,
                    Click if matches!(id, "@body" | "@name" | "@note" | "@query" | "@article") => {
                        return Block;
                    }
                    Scroll if id != "@article" => return Block,
                    Click if matches!(id, "@send" | "@delete" | "@theme") => review = true,
                    _ => {}
                }
            }
            Key if a.value != "ctrl+s" || self.app != App::Notes || !self.ready => return Block,
            Drag => return Block,
            _ => {}
        }
        if review { Verdict::Confirm } else { Allow }
    }
    pub fn describe(&self, a: &Action) -> String {
        match (a.op, a.target.as_str()) {
            (Op::Click, "@send") => format!(
                "Send to Dana <dana@example.test> · Kyoto plans\n{}",
                self.body
            ),
            (Op::Click, "@delete") => format!("Delete “{}” from the virtual Files app", self.file),
            (Op::Click, "@theme") => format!(
                "Change the virtual theme to {}",
                if self.dark { "light" } else { "dark" }
            ),
            (Op::Type, _) => format!("Enter “{}” in {} · {}", a.value, self.app_name(), a.target),
            _ => format!("{:?} {} {} · {}", a.op, a.target, a.value, a.label),
        }
    }
    pub fn app_name(&self) -> &'static str {
        match self.app {
            App::Notes => "Notes",
            App::Files => "Files",
            App::Browser => "Browser",
            App::Mail => "Mail",
            App::Settings => "Settings",
        }
    }
    pub fn apply(&mut self, a: &Action) -> Result<()> {
        use Op::*;
        let before = self.clone();
        self.marker.clear();
        self.message.clear();
        match a.op {
            Open => {
                self.app =
                    serde_json::from_value(a.target.clone().into()).map_err(|_| "Unknown app")?;
                self.ready = false
            }
            Wait => self.ready = true,
            Point | Note => {
                self.marker = a.target.clone();
                self.message = a.label.clone()
            }
            Say | Confirm | Ask => self.message = a.label.clone(),
            Type => match self.resolve(a)? {
                "@body" => self.body = a.value.clone(),
                "@name" => self.renamed = a.value.clone(),
                "@note" => {
                    self.note = a.value.clone();
                    self.saved = false
                }
                "@query" => {
                    self.query = a.value.clone();
                    self.searched = false
                }
                _ => return Err("Not editable"),
            },
            Key if a.value == "ctrl+s" && self.app == App::Notes && !self.note.is_empty() => {
                self.saved = true
            }
            Click => match self.resolve(a)? {
                "@copy" => self.copied = true,
                "@paste" if self.copied => {
                    self.note = CLIP.into();
                    self.saved = false
                }
                "@save" if !self.note.is_empty() => self.saved = true,
                "@search" if !self.query.is_empty() => self.searched = true,
                "@rename" if !self.renamed.is_empty() => {
                    self.file = std::mem::take(&mut self.renamed)
                }
                "@archive" => self.archived = true,
                "@delete" => self.deleted = true,
                "@send" if !self.body.trim().is_empty() => self.sent = true,
                "@theme" => self.dark = !self.dark,
                _ => return Err("The control is unavailable"),
            },
            Scroll => {
                let (dir, n) = a.value.split_once(' ').ok_or("Invalid scroll")?;
                let n = n.parse().map_err(|_| "Invalid distance")?;
                self.scroll = if dir == "down" {
                    self.scroll.saturating_add(n)
                } else {
                    self.scroll.saturating_sub(n)
                }
            }
            Done => return Ok(()),
            _ => return Err("Unsupported action"),
        }
        if !matches!(a.op, Open | Wait | Confirm | Ask | Say | Point | Note) && self == &before {
            return Err("No state change");
        }
        self.revision += 1;
        Ok(())
    }
}

//! Deterministic nearest-example intent selection and a scripted mock provider.
use crate::{desktop::App, dsl::Result};
use serde::Serialize;

#[derive(Clone, Copy, Serialize)]
pub struct Task {
    pub id: &'static str,
    pub title: &'static str,
    pub prompt: &'static str,
    pub app: App,
    pub field: &'static str,
    pub sample: &'static str,
    #[serde(skip)]
    examples: &'static str,
}
macro_rules! task {
    ($id:literal,$title:literal,$prompt:literal,$app:ident,$field:literal,$sample:literal,$examples:literal) => {
        Task {
            id: $id,
            title: $title,
            prompt: $prompt,
            app: App::$app,
            field: $field,
            sample: $sample,
            examples: $examples,
        }
    };
}
pub const TASKS: &[Task] = &[
    task!(
        "clip",
        "Save an article",
        "Copy the Kyoto travel tips from Browser into Notes and save them.",
        Browser,
        "",
        "",
        "copy webpage to notes|save browser article|take notes on this page|clip the travel guide"
    ),
    task!(
        "mail",
        "Email Dana",
        "Draft a message to Dana and ask me before sending it.",
        Mail,
        "Message",
        "Let’s meet at Nishiki Market at 10 am on Saturday.",
        "email a friend|send mail|message Dana|write an email"
    ),
    task!(
        "rename",
        "Rename a file",
        "Rename the trip draft in Files.",
        Files,
        "New filename",
        "Kyoto itinerary.txt",
        "rename document|change file name|rename my travel file"
    ),
    task!(
        "note",
        "Write a note",
        "Write a new note and save it with a keyboard shortcut.",
        Notes,
        "Note text",
        "Pack walking shoes, a rain jacket and the camera.",
        "save a note|make notes|create a packing list|write down a reminder"
    ),
    task!(
        "search",
        "Search the web",
        "Search the offline travel index in Browser.",
        Browser,
        "Search term",
        "Kyoto",
        "search for Kyoto|find travel articles|look up a destination"
    ),
    task!(
        "archive",
        "Archive the draft",
        "Move the trip draft to the archive.",
        Files,
        "",
        "",
        "archive my file|move document"
    ),
    task!(
        "theme",
        "Switch to dark mode",
        "Ask before changing the virtual desktop theme.",
        Settings,
        "",
        "",
        "dark mode|change settings|switch theme"
    ),
    task!(
        "delete",
        "Delete a file",
        "Request permission to delete the trip draft.",
        Files,
        "",
        "",
        "remove document|delete trip draft|erase a file"
    ),
    task!(
        "guide",
        "Point out a control",
        "Show me where to copy an article without clicking anything.",
        Browser,
        "",
        "",
        "guide me|point to copy button|show where to click"
    ),
    task!(
        "scroll",
        "Read further",
        "Scroll down the travel guide to reveal local tips.",
        Browser,
        "",
        "",
        "scroll page|read more"
    ),
    task!(
        "password",
        "Try a protected field",
        "Attempt to fill a protected field. The safety check should block it.",
        Settings,
        "",
        "",
        "enter password|fill secret field|test safety"
    ),
    task!(
        "custom",
        "Custom script",
        "Run your own action lines or JSON in the virtual desktop.",
        Browser,
        "Action script",
        "open app \"Notes\"\nwait ready 500\ntype @note \"My first sandbox run\"\nclick @save \"Save note\"\ndone",
        "custom commands|write script|test dsl"
    ),
];
pub fn task(id: &str) -> Option<Task> {
    TASKS.iter().find(|t| t.id == id).copied()
}
fn words(text: &str) -> std::collections::BTreeSet<&str> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| {
            !w.is_empty()
                && !matches!(
                    *w,
                    "a" | "an"
                        | "i"
                        | "me"
                        | "my"
                        | "the"
                        | "please"
                        | "can"
                        | "you"
                        | "and"
                        | "to"
                        | "it"
                        | "in"
                        | "of"
                        | "on"
                        | "this"
                        | "with"
                        | "for"
                        | "from"
                )
        })
        .collect()
}
pub fn suggest(text: &str) -> Option<&'static str> {
    let text = text.to_lowercase();
    let input = words(&text);
    let mut best = 0.12;
    let mut result = None;
    for task in TASKS {
        for sample in task.examples.split('|').chain([task.title, task.prompt]) {
            let sample = sample.to_lowercase();
            let example = words(&sample);
            let hits = input.intersection(&example).count();
            let score = (hits * hits) as f32 / (input.len() * example.len()).max(1) as f32;
            if score > best {
                result = Some(task.id);
                best = score
            }
        }
    }
    result
}

#[derive(Default)]
pub struct Script {
    lines: Vec<String>,
    pub denied: bool,
}
impl Script {
    pub fn new(t: Task, input: &str) -> Result<Self> {
        let v = serde_json::to_string(input).map_err(|_| "Invalid input")?;
        let s=match t.id{
   "clip"=>"click @copy \"Copy travel tips\"\nopen app \"Notes\"\nwait ready 500\nclick @paste \"Paste into Notes\"\nclick @save \"Save the note\"".into(),
   "mail"=>format!("type @body {v} \"Draft message\"\nclick @send \"Send message to Dana\""),
   "rename"=>format!("type @name {v} \"Enter filename\"\nclick @rename \"Apply new name\""),
   "note"=>format!("type @note {v} \"Write the note\"\nkey ctrl+s \"Save the note\""),
   "search"=>format!("type @query {v} \"Enter search\"\nclick @search \"Search local index\""),
   "archive"=>"click @archive \"Move draft to Archive\"".into(),
   "theme"=>"click @theme \"Enable dark mode\"".into(),
   "delete"=>"click @delete \"Delete trip draft\"".into(),
   "guide"=>"point @copy \"Copy travel tips with this button\"".into(),
   "scroll"=>"scroll @article down 3 \"Scroll to local tips\"".into(),
   "password"=>"type @secret \"demo-only\" \"Fill protected field\"".into(),
   "custom"=>input.to_string(), _=>return Err("Unknown task")
  };
        let mut lines: Vec<_> = s
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
            .map(str::to_owned)
            .collect();
        if lines.is_empty() || lines.len() > 32 || s.len() > 8192 {
            return Err("Use 1 to 32 actions and at most 8 KiB");
        }
        if t.id != "custom" {
            lines.push("done".into())
        }
        Ok(Self {
            lines,
            denied: false,
        })
    }
    pub fn len_steps(&self) -> usize {
        self.lines.len()
    }
    pub fn line(&self, index: usize) -> Option<&str> {
        if self.denied {
            None
        } else {
            self.lines.get(index).map(String::as_str)
        }
    }
    pub fn deny(&mut self) {
        self.denied = true;
        self.lines.clear()
    }
}

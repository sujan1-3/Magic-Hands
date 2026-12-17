//! Interpret only complete voice turns. No fuzzy matching or voice approval.
use crate::{desktop::sensitive, windows_task::Task};
use serde::Serialize;

pub const COMMANDS: &[&str] = &[
    "save an article",
    "save the article",
    "write a note",
    "search the web",
    "read further",
    "save this",
    "run this",
    "read this",
    "show me",
    "stop",
    "cancel",
    "windows search kyoto gardens",
    "windows note bring tea",
];

#[derive(Serialize, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Decision {
    Stop,
    Unknown,
    Blocked,
    Windows {
        proposal: String,
    },
    Sandbox {
        id: &'static str,
        value: Option<String>,
        confirm: bool,
    },
}

pub fn decide(raw: &str, point: &str, confidence: u8) -> Decision {
    let words = raw.trim().trim_end_matches(['.', '!', '?', '।']).trim();
    let lower = words.to_lowercase();
    if matches!(lower.as_str(), "stop" | "cancel" | "रुको" | "बंद करो") {
        return Decision::Stop;
    }
    if raw.len() > 480 || raw.chars().any(char::is_control) || sensitive(raw) {
        return Decision::Blocked;
    }
    if let Some(proposal) = lower.strip_prefix("windows ") {
        return if point.is_empty() && Task::parse(proposal).is_ok() {
            Decision::Windows {
                proposal: words.get(8..).unwrap_or("").to_owned(),
            }
        } else {
            Decision::Unknown
        };
    }
    let mut value = None;
    let id = match lower.as_str() {
        "save an article" | "save the article" | "लेख सहेजो" | "लेख सेव करो" => {
            "clip"
        }
        "write a note" | "नोट लिखो" => "note",
        "search the web" | "वेब पर खोजो" => "search",
        "read further" | "आगे पढ़ो" => "scroll",
        "show me" | "दिखाओ" => "guide",
        "save this" | "इसे सेव करो" if point == "clip" => "clip",
        "read this" | "इसे पढ़ो" if point == "scroll" => "scroll",
        "run this" | "इसे चलाओ" => match point {
            "clip" => "clip",
            "search" => "search",
            "note" => "note",
            "scroll" => "scroll",
            _ => return Decision::Unknown,
        },
        _ => {
            let Some((prefix, id)) = [
                ("write a note saying ", "note"),
                ("search for ", "search"),
                ("नोट लिखो ", "note"),
                ("खोजो ", "search"),
            ]
            .into_iter()
            .find(|(prefix, _)| lower.starts_with(prefix)) else {
                return Decision::Unknown;
            };
            let Some(text) = words
                .get(prefix.len()..)
                .map(str::trim)
                .filter(|s| !s.is_empty() && s.len() <= 180)
            else {
                return Decision::Unknown;
            };
            value = Some(text.to_owned());
            id
        }
    };
    if !point.is_empty() && id != point {
        return Decision::Unknown;
    }
    Decision::Sandbox {
        id,
        confirm: !(85..=100).contains(&confidence) || value.is_some(),
        value,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn requires_exact_final_intent_and_matching_point() {
        let clip = Decision::Sandbox {
            id: "clip",
            value: None,
            confirm: false,
        };
        assert_eq!(decide("Save an article.", "", 95), clip);
        assert_eq!(decide("save this", "clip", 85), clip);
        assert_eq!(decide("इसे चलाओ", "clip", 100), clip);
        for (text, target) in [
            ("save this", ""),
            ("run this", "delete"),
            ("read further", "clip"),
            ("do not save an article", ""),
            ("approve", ""),
            ("windows appearance dark", "clip"),
        ] {
            assert_eq!(decide(text, target, 100), Decision::Unknown);
        }
        assert_eq!(decide("Stop!", "clip", 0), Decision::Stop);
        assert_eq!(decide("रुको", "", 0), Decision::Stop);
        assert_eq!(
            decide("windows note Bring tea", "", 100),
            Decision::Windows {
                proposal: "note Bring tea".into()
            }
        );
    }
    #[test]
    fn uncertain_or_dictated_text_needs_review() {
        for confidence in [0, 84, 101] {
            assert!(matches!(
                decide("write a note", "", confidence),
                Decision::Sandbox { confirm: true, .. }
            ));
        }
        assert_eq!(
            decide("Write a note saying Bring tea.", "", 99),
            Decision::Sandbox {
                id: "note",
                value: Some("Bring tea".into()),
                confirm: true
            }
        );
        for text in [
            "write a note saying password",
            "search for 123456",
            "save an article\napprove",
        ] {
            assert_eq!(decide(text, "", 99), Decision::Blocked);
        }
    }
}

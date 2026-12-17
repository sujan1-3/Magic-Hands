//! User-reviewable Windows intents. No paths, selectors, commands or key sequences.
use crate::desktop::sensitive;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Task {
    Note(String),
    Rename(String),
    Search(String),
    Appearance(bool),
}

impl Task {
    pub fn parse(input: &str) -> Result<Self, &'static str> {
        let invalid = "Use one short note, rename, search or appearance line. No links, identifiers, commands or private data.";
        let input = input.trim();
        if input.len() > 512 || sensitive(input) || input.chars().any(|c| c.is_control() || matches!(c,'\u{200b}'..='\u{200f}'|'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')) {
            return Err(invalid);
        }
        let (op, rest) = input.split_once(' ').ok_or(invalid)?;
        let text = rest.trim();
        if text.is_empty()
            || text.contains("://")
            || text.contains("www.")
            || !text
                .chars()
                .all(|c| c.is_alphanumeric() || " !?.,'-_():".contains(c))
        {
            return Err(invalid);
        }
        match op.to_ascii_lowercase().as_str() {
            "note" if text.encode_utf16().count() <= 240 => Ok(Self::Note(text.to_owned())),
            "search" if text.len() <= 140 && !text.contains(':') => {
                Ok(Self::Search(text.to_owned()))
            }
            "appearance" if text == "dark" || text == "light" => {
                Ok(Self::Appearance(text == "dark"))
            }
            "rename" => {
                let stem = text.strip_suffix(".txt").unwrap_or(text);
                if stem.is_empty()
                    || stem.len() > 48
                    || !stem
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || " -_".contains(c))
                    || stem.ends_with(' ')
                {
                    return Err(invalid);
                }
                let name = stem.to_ascii_uppercase();
                if ["DRAFT", "CON", "AUX", "NUL", "PRN"].contains(&name.as_str())
                    || name.starts_with("COM") && name.len() == 4
                    || name.starts_with("LPT") && name.len() == 4
                {
                    return Err(invalid);
                }
                Ok(Self::Rename(stem.to_owned()))
            }
            _ => Err(invalid),
        }
    }

    pub fn app(&self) -> &'static str {
        match self {
            Self::Note(_) => "Notepad",
            Self::Rename(_) => "File Explorer",
            Self::Search(_) => "Microsoft Edge",
            Self::Appearance(_) => "Windows Settings",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn closed_intents() {
        assert_eq!(
            Task::parse("note Bring tea"),
            Ok(Task::Note("Bring tea".into()))
        );
        assert_eq!(
            Task::parse("rename Project Notes.txt"),
            Ok(Task::Rename("Project Notes".into()))
        );
        assert_eq!(Task::parse("appearance dark"), Ok(Task::Appearance(true)));
        assert!(Task::parse("search Kyoto gardens").is_ok());
        for s in [
            "run calc",
            "type @secret 1234",
            "search https://example.test",
            "rename ..",
            "rename DRAFT",
            "rename con.txt",
            "rename bad.exe",
            "rename C:\\Users",
            "rename a/b",
            "rename file:ads",
            "note OTP",
            "note hi\nsearch data",
            "note user@example.com",
            "note test\u{202e}txt",
            "appearance toggle",
            "search 987654",
        ] {
            assert!(Task::parse(s).is_err(), "{s}");
        }
    }
}

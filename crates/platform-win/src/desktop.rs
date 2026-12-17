use super::{
    Result, View, allowed,
    capture::Visual,
    eyes::{self, Element, Eyes, cue, id, matches_title, name, role, value},
    input::{Gesture, Target},
    overlay,
};
use magichands_core::windows_task::Task;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    ptr::null_mut,
    sync::Mutex,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use windows::Win32::{
    System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize},
    UI::Accessibility::*,
};
use windows_sys::{
    Win32::{
        System::Registry::*,
        UI::{Shell::ShellExecuteW, WindowsAndMessaging::*},
    },
    core::w,
};
pub(crate) static OWNER: Mutex<()> = Mutex::new(());
const CHANGED: &str = "Target changed. Verify the result manually before trying again.";
const VERIFY: &str = "Could not verify the result. Check the app manually. No retry was sent.";
const LAUNCH: &str = "Could not open the approved Windows app.";
pub(crate) struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { RoUninitialize() }
    }
}
pub(crate) fn init() -> Result<Apartment> {
    unsafe { RoInitialize(RO_INIT_MULTITHREADED) }
        .map_err(|_| "Windows automation could not initialize.")?;
    Ok(Apartment)
}
pub fn stop() {
    crate::supervised::stop()
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn clock() -> Result<String> {
    Ok(format!(
        "Hands-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| LAUNCH)?
            .as_millis()
    ))
}
fn system() -> Result<PathBuf> {
    std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .ok_or(LAUNCH)
}
fn edge() -> Result<PathBuf> {
    ["ProgramFiles(x86)", "ProgramFiles"]
        .iter()
        .filter_map(std::env::var_os)
        .map(|d| PathBuf::from(d).join(r"Microsoft\Edge\Application\msedge.exe"))
        .find(|p| p.is_file())
        .ok_or("Microsoft Edge was not found in Program Files.")
}
pub(crate) fn confirm(owner: usize, msg: &str) -> Result<()> {
    let answer = unsafe {
        MessageBoxW(
            owner as _,
            wide(msg).as_ptr(),
            w!("MagicHands • Approve once"),
            MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2 | MB_SETFOREGROUND,
        )
    };
    if answer != IDYES {
        return Err("Declined. No Windows task started.");
    }
    Ok(())
}
fn editor(e: &Element) -> bool {
    [UIA_DocumentControlTypeId, UIA_EditControlTypeId].contains(&role(e))
        && unsafe { e.CurrentClassName() }.is_ok_and(|s| {
            matches!(
                s.to_string().to_lowercase().as_str(),
                "richeditd2dpt" | "richeditd2d" | "edit" | "richedit50w"
            )
        })
}
fn address(e: &Element) -> bool {
    role(e) == UIA_EditControlTypeId
        && (name(e).to_lowercase().contains("address and search")
            || id(e) == "addressEditBox"
            || name(e).to_lowercase().contains("address bar"))
}
fn wait_result(ok: impl Fn() -> bool) -> Result<()> {
    let until = Instant::now() + Duration::from_secs(7);
    while Instant::now() < until {
        overlay::delay(75)?;
        if ok() {
            return Ok(());
        }
    }
    Err(VERIFY)
}
fn visual(enabled: bool, e: &Eyes, v: View) -> Result<Option<Visual>> {
    enabled.then(|| Visual::start(e, v)).transpose()
}
fn report(v: Option<Visual>, e: &Eyes, text: &str) -> String {
    match v {
        None => String::new(),
        Some(v) => v
            .finish(e, text)
            .unwrap_or_else(|_| " · Visual check unavailable".into()),
    }
}
fn notepad(eyes: &Eyes, dir: &Path, marker: &str, text: &str, capture: bool) -> Result<String> {
    let file = dir.join(format!("{marker}.txt"));
    fs::File::create_new(&file).map_err(|_| "Could not create a fresh note.")?;
    overlay::check()?;
    Command::new(system()?.join("System32/notepad.exe"))
        .arg(&file)
        .spawn()
        .map_err(|_| LAUNCH)?;
    let v = eyes::ready("Notepad", marker)?;
    let e = eyes.wait(v, editor)?;
    let target = Target {
        eyes,
        v,
        marker,
        field: editor,
    };
    let visual = visual(capture, eyes, v)?;
    cue(&e, v)?;
    if fs::metadata(&file).map_err(|_| CHANGED)?.len() != 0 {
        return Err(CHANGED);
    }
    target.type_text(text)?;
    target.press(Gesture::Save)?;
    wait_result(|| {
        fs::read_to_string(&file).is_ok_and(|s| s.trim_start_matches('\u{feff}').trim_end() == text)
    })?;
    Ok(format!(
        "Verified saved note · {}{}",
        file.display(),
        report(visual, eyes, text)
    ))
}
fn explorer(eyes: &Eyes, dir: &Path, marker: &str, stem: &str, capture: bool) -> Result<String> {
    let file = dir.join("Draft.txt");
    let dest = dir.join(format!("{stem}.txt"));
    fs::File::create_new(&file).map_err(|_| "Could not create a fresh draft.")?;
    overlay::check()?;
    Command::new(system()?.join("explorer.exe"))
        .arg(format!("/select,{}", file.display()))
        .spawn()
        .map_err(|_| LAUNCH)?;
    let v = eyes::ready("File Explorer", marker)?;
    let draft = |e: &Element| {
        [UIA_ListItemControlTypeId, UIA_DataItemControlTypeId].contains(&role(e))
            && matches!(name(e).as_str(), "Draft" | "Draft.txt")
    };
    let e = eyes.wait(v, draft).map_err(|e| {
        if e == eyes::MISSING {
            "Explorer did not focus the new Draft.txt item."
        } else {
            e
        }
    })?;
    let visual = visual(capture, eyes, v)?;
    cue(&e, v)?;
    Target {
        eyes,
        v,
        marker,
        field: draft,
    }
    .press(Gesture::Rename)?;
    let edit = |e: &Element| {
        role(e) == UIA_EditControlTypeId
            && unsafe { e.CurrentClassName() }
                .is_ok_and(|s| matches!(s.to_string().as_str(), "Edit" | "UIRenameTextElement"))
    };
    let field = eyes.wait(v, edit).map_err(|e| {
        if e == eyes::MISSING {
            "Explorer did not focus the file name editor."
        } else {
            e
        }
    })?;
    let new = match value(&field)
        .map_err(|_| "Cannot verify the original file name in Explorer.")?
        .as_str()
    {
        "Draft.txt" => format!("{stem}.txt"),
        "Draft" => stem.to_owned(),
        _ => return Err(CHANGED),
    };
    let target = Target {
        eyes,
        v,
        marker,
        field: edit,
    };
    target.press(Gesture::SelectAll)?;
    target.type_text(&new)?;
    if value(&target.checked()?)? != new || dest.exists() {
        return Err(CHANGED);
    }
    target.press(Gesture::Enter)?;
    wait_result(|| dest.is_file() && !file.exists())?;
    Ok(format!(
        "Verified rename · {}{}",
        dest.display(),
        report(visual, eyes, stem)
    ))
}
fn search(eyes: &Eyes, query: &str) -> Result<String> {
    let mut url = url::Url::parse("https://www.bing.com/search").map_err(|_| LAUNCH)?;
    url.query_pairs_mut().append_pair("q", query);
    overlay::check()?;
    Command::new(edge()?)
        .args(["--new-window", "about:blank"])
        .spawn()
        .map_err(|_| LAUNCH)?;
    let v = eyes::ready("Microsoft Edge", "Edge")?;
    let fresh = |e: &Element| address(e) || role(e) == UIA_DocumentControlTypeId;
    Target {
        eyes,
        v,
        marker: "Edge",
        field: fresh,
    }
    .press(Gesture::Address)?;
    let bar = eyes.wait(v, address)?;
    cue(&bar, v)?;
    let target = Target {
        eyes,
        v,
        marker: "Edge",
        field: address,
    };
    let initial = value(&bar)?;
    if !matches!(
        initial.as_str(),
        "" | "about:blank" | "edge://newtab/" | "edge://newtab"
    ) {
        return Err("Edge did not open a fresh tab. No query typed.");
    }
    target.type_text(url.as_str())?;
    if value(&target.checked()?)? != url.as_str() {
        return Err(CHANGED);
    }
    target.press(Gesture::Enter)?;
    wait_result(|| eyes::view() == Some(v) && matches_title(v, query))?;
    Ok("Verified search title in Microsoft Edge.".into())
}
fn theme(key: &[u16]) -> Option<bool> {
    let mut val = 0u32;
    let mut size = 4u32;
    // SAFETY: read-only query into one DWORD. Changes go through Windows Settings UI.
    let result = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            key.as_ptr(),
            RRF_RT_REG_DWORD,
            null_mut(),
            (&mut val as *mut u32).cast(),
            &mut size,
        )
    };
    (result == 0 && val <= 1).then_some(val == 0)
}
fn settings(eyes: &Eyes, dark: bool) -> Result<String> {
    let key = wide("AppsUseLightTheme");
    let system_key = wide("SystemUsesLightTheme");
    let app = theme(&key).ok_or(VERIFY)?;
    let system = theme(&system_key).ok_or(VERIFY)?;
    let desired = if dark { "Dark" } else { "Light" };
    overlay::check()?;
    let result = unsafe {
        ShellExecuteW(
            null_mut(),
            w!("open"),
            w!("ms-settings:colors"),
            null_mut(),
            null_mut(),
            SW_SHOWNORMAL,
        )
    };
    if result as usize <= 32 {
        return Err(LAUNCH);
    }
    let v = eyes::ready("Windows Settings", "Settings")?;
    let custom = app != system;
    let mut dropdown = None;
    for _ in 0..12 {
        overlay::delay(150)?;
        dropdown = eyes
            .nodes(v, UIA_ComboBoxControlTypeId)?
            .into_iter()
            .find(|e| {
                let n = name(e).to_lowercase();
                if custom {
                    n.contains("default app mode")
                } else {
                    n.contains("choose your mode") || n.contains("choose your color")
                }
            });
        if dropdown.is_some() {
            break;
        }
    }
    let dropdown = dropdown
        .ok_or("The Windows color mode menu is unavailable. Check language and Windows version.")?;
    cue(&dropdown, v)?;
    if theme(&key) != Some(app) || theme(&system_key) != Some(system) {
        return Err(CHANGED);
    }
    if app == dark {
        return Ok(format!(
            "Verified Settings · already {desired}. No change made."
        ));
    }
    eyes.check(v)?;
    unsafe {
        dropdown
            .GetCurrentPatternAs::<IUIAutomationExpandCollapsePattern>(UIA_ExpandCollapsePatternId)
            .and_then(|p| p.Expand())
    }
    .map_err(|_| CHANGED)?;
    overlay::delay(350)?;
    let item = eyes
        .nodes(v, UIA_ListItemControlTypeId)?
        .into_iter()
        .find(|e| name(e) == desired)
        .ok_or("Could not locate the requested mode.")?;
    cue(&item, v)?;
    eyes.check(v)?;
    if theme(&key) != Some(app) || theme(&system_key) != Some(system) {
        return Err(CHANGED);
    }
    overlay::check()?;
    unsafe {
        item.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId)
            .and_then(|p| p.Select())
    }
    .map_err(|_| CHANGED)?;
    wait_result(|| theme(&key) == Some(dark))?;
    Ok(format!("Verified Windows app mode · {desired}"))
}
/// A single task owns the foreground. Every execution requires native approval.
pub fn run(
    owner: usize,
    root: &Path,
    input: &str,
    exclusions: &str,
    capture: bool,
) -> Result<String> {
    let _lock = OWNER
        .try_lock()
        .map_err(|_| "Another Windows task is active.")?;
    let _apt = init()?;
    let eyes = Eyes::new()?;
    let task = Task::parse(input)?;
    if !allowed(&task, exclusions) {
        return Err("This app is on your exclusion list.");
    }
    let marker = clock()?;
    let dir = root.join("MagicHands").join(&marker);
    let description = match &task {
        Task::Note(text) => format!(
            "Type and save a new text file in Notepad.\n{}\n\n{text}",
            dir.join(format!("{marker}.txt")).display()
        ),
        Task::Rename(stem) => format!(
            "Create Draft.txt in a new folder, then rename it in File Explorer.\n{}\n\nNew name: {stem}.txt",
            dir.display()
        ),
        Task::Search(query) => {
            format!("Send this search to Bing in a new Microsoft Edge window.\n\n{query}")
        }
        Task::Appearance(dark) => format!(
            "Set Windows appearance to {} in Settings. This changes the theme of apps and may also change the system theme.",
            if *dark { "Dark" } else { "Light" }
        ),
    };
    let files = matches!(task, Task::Note(_) | Task::Rename(_));
    let capture = capture && files;
    if eyes::foreground() != owner {
        return Err("Bring MagicHands to the foreground and try again.");
    }
    eyes.focus()?;
    confirm(
        owner,
        &format!(
            "{description}\n\n{}Move the mouse or press any key to stop. Approve this action once?",
            if capture {
                "Allow temporary local capture of the target window, including visible tabs, for comparison and OCR. No upload.\n\n"
            } else {
                ""
            }
        ),
    )?;
    if eyes::foreground() != owner {
        return Err("Focus changed after confirmation.");
    }
    eyes.focus()?;
    let _watch = overlay::Watch::start(owner)?;
    overlay::delay(550)?;
    if eyes::foreground() != owner {
        return Err(CHANGED);
    }
    eyes.focus()?;
    if files {
        if !root.is_absolute() {
            return Err("Invalid task folder.");
        }
        let base = root.join("MagicHands");
        fs::create_dir_all(&base).map_err(|_| "Unable to create the task folder.")?;
        if base
            .canonicalize()
            .ok()
            .and_then(|p| p.parent().map(Path::to_owned))
            != root.canonicalize().ok()
        {
            return Err("The task folder must not be redirected.");
        }
        fs::create_dir(&dir).map_err(|_| "Task folder already exists or is unavailable.")?;
    }
    match task {
        Task::Note(text) => notepad(&eyes, &dir, &marker, &text, capture),
        Task::Rename(stem) => explorer(&eyes, &dir, &marker, &stem, capture),
        Task::Search(q) => search(&eyes, &q),
        Task::Appearance(dark) => settings(&eyes, dark),
    }
}

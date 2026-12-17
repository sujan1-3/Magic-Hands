//! Only this worker holds UIA objects. A pick can start one bounded run.
//! Every effect is reviewed, then resolved against a fresh observation.
use crate::{
    Result, View,
    capture::Visual,
    desktop,
    eyes::{self, Element, Eyes},
    input, overlay,
};
use magichands_core::{
    desktop::sensitive,
    dsl::{Action, Op},
    supervised::*,
};
use serde::Serialize;
use std::{
    collections::{HashMap, VecDeque},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::{HWND, POINT},
        System::Ole::*,
        UI::Accessibility::*,
    },
    core::BSTR,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursorPos, SetForegroundWindow};

const EXCLUDED: &str = "Excluded, protected or unidentified app. Nothing sent.";
const UNAVAILABLE: &str =
    "No accessible window. Choose an ordinary app at the same Windows integrity level.";
static STOP: AtomicU64 = AtomicU64::new(0);
pub fn stop() {
    STOP.fetch_add(1, Ordering::SeqCst);
    overlay::cancel()
}
pub fn epoch() -> u64 {
    STOP.load(Ordering::SeqCst)
}
fn valid(epoch: u64) -> Result<()> {
    if STOP.load(Ordering::SeqCst) != epoch {
        Err("Stopped.")
    } else {
        Ok(())
    }
}
pub fn live(epoch: u64) -> Result<()> {
    valid(epoch)?;
    overlay::check()
}
fn process(pid: u32) -> Result<String> {
    eyes::image(pid)
        .and_then(|p| p.file_name()?.to_str().map(str::to_owned))
        .ok_or(EXCLUDED)
}
fn app(v: View, exclude: &str) -> Result<String> {
    let exe = process(v.pid)?;
    let title = eyes::title(v.handle);
    if !allowed_app(&exe, &title, exclude) || v.pid == std::process::id() {
        return Err(EXCLUDED);
    }
    Ok(exe)
}
// Runtime IDs stay in Rust. Never accept an element pointer, window handle or
// coordinate from the webview or planner.
fn runtime(e: &Element) -> Result<Vec<i32>> {
    // SAFETY: UIA transfers an array of signed 32-bit runtime identifiers.
    unsafe {
        let p = e.GetRuntimeId().map_err(|_| STALE)?;
        if p.is_null() {
            return Err(STALE);
        }
        let read = || -> windows::core::Result<Vec<i32>> {
            let first = SafeArrayGetLBound(p, 1)?;
            let last = SafeArrayGetUBound(p, 1)?;
            let mut ids = vec![];
            if (0..64).contains(&last.saturating_sub(first)) {
                for i in first..=last {
                    let mut n = 0i32;
                    SafeArrayGetElement(p, &i, (&mut n as *mut i32).cast())?;
                    ids.push(n)
                }
            }
            Ok(ids)
        };
        let r = read();
        let _ = SafeArrayDestroy(p);
        r.ok().filter(|v| !v.is_empty()).ok_or(STALE)
    }
}
fn at(eyes: &Eyes, x: i32, y: i32) -> Result<Element> {
    unsafe { eyes.0.ElementFromPoint(POINT { x, y }) }.map_err(|_| STALE)
}
fn rect(e: &Element) -> Result<[i32; 4]> {
    let r = unsafe { e.CurrentBoundingRectangle() }.map_err(|_| STALE)?;
    Ok([r.left, r.top, r.right, r.bottom])
}
#[derive(Clone, PartialEq)]
struct Identity {
    runtime: Vec<i32>,
    bounds: [i32; 4],
    name: String,
    role: UIA_CONTROLTYPE_ID,
    pid: i32,
}
fn identity(e: &Element) -> Result<Identity> {
    if !eyes::safe(e) {
        return Err(UNSAFE);
    }
    let name = eyes::name(e);
    if !printable(&name) || sensitive(&name) || private(&name) || injection(&name) {
        return Err(UNSAFE);
    }
    Ok(Identity {
        runtime: runtime(e)?,
        bounds: rect(e)?,
        name,
        role: eyes::role(e),
        pid: unsafe { e.CurrentProcessId() }.map_err(|_| STALE)?,
    })
}
pub struct Pick {
    view: View,
    exe: String,
    title: String,
    when: Instant,
    point: Option<Identity>,
    exclusions: String,
}
impl Pick {
    pub fn description(&self) -> String {
        match &self.point {
            None => self.exe.clone(),
            Some(id) => format!(
                "{} · {} · {}",
                self.exe,
                role(id.role),
                id.name.chars().take(60).collect::<String>()
            ),
        }
    }
    fn verify(&self, eyes: &Eyes) -> Result<()> {
        if eyes::view() != Some(self.view) || app(self.view, &self.exclusions)? != self.exe {
            return Err(STALE);
        }
        let focus = eyes.focus()?;
        if !eyes.belongs(self.view, &focus) {
            return Err(UNSAFE);
        }
        let pid = unsafe { focus.CurrentProcessId() }.map_err(|_| UNSAFE)? as u32;
        if !allowed_app(
            &process(pid)?,
            &eyes::title(self.view.handle),
            &self.exclusions,
        ) {
            return Err(EXCLUDED);
        }
        Ok(())
    }
}
pub fn pick(point: bool, exclusions: String, serial: u64) -> Result<Pick> {
    let _guard = desktop::OWNER
        .try_lock()
        .map_err(|_| "Another task is active.")?;
    let _apt = desktop::init()?;
    let mut eyes = Eyes::new()?;
    eyes.1 = true;
    valid(serial)?;
    let v = eyes::view().ok_or(UNAVAILABLE)?;
    let exe = app(v, &exclusions)?;
    let mut p = Pick {
        view: v,
        exe,
        title: eyes::title(v.handle),
        when: Instant::now(),
        point: None,
        exclusions,
    };
    p.verify(&eyes)?;
    if point {
        let mut pos = Default::default();
        if unsafe { GetCursorPos(&mut pos) } == 0 {
            return Err(STALE);
        }
        let element = at(&eyes, pos.x, pos.y)?;
        if !eyes.belongs(v, &element) {
            return Err(STALE);
        }
        let id = identity(&element)?;
        if !contained(id.bounds, v.bounds) {
            return Err(STALE);
        }
        p.point = Some(id)
    }
    p.verify(&eyes)?;
    valid(serial)?;
    Ok(p)
}
fn contained([l, t, r, b]: [i32; 4], [x, y, u, v]: [i32; 4]) -> bool {
    r > l && b > t && l >= x - 2 && t >= y - 2 && r <= u + 2 && b <= v + 2
}
fn role(id: UIA_CONTROLTYPE_ID) -> &'static str {
    match id.0 {
        50000 => "button",
        50002 => "checkbox",
        50003 => "combo",
        50004 => "edit",
        50005 => "link",
        50007 => "item",
        50008 => "list",
        50011 => "menuitem",
        50013 => "radio",
        50014 => "scrollbar",
        50015 => "slider",
        50019 => "tab",
        50020 => "text",
        50024 => "treeitem",
        50029 => "data",
        50030 => "document",
        50033 => "pane",
        50036 => "table",
        50038 => "heading",
        _ => "group",
    }
}
struct Frame {
    screen: Screen,
    elements: Vec<Element>,
    focus: Vec<i32>,
    title: String,
}
fn observe(eyes: &Eyes, p: &Pick, pointed: bool) -> Result<Frame> {
    p.verify(eyes)?;
    let focus = runtime(&eyes.check(p.view)?)?;
    let title = eyes::title(p.view.handle);
    let mut screen = Screen {
        app: p.exe.clone(),
        nodes: vec![],
        pointed: None,
    };
    let mut elements = vec![];
    let mut labels = String::new();
    let mut processes = HashMap::new();
    // Cache properties in one round trip. Traverse only the selected HWND.
    // SAFETY: all interfaces and children are confined to this COM apartment.
    unsafe {
        let req = eyes.0.CreateCacheRequest().map_err(|_| UNAVAILABLE)?;
        req.SetTreeScope(TreeScope_Subtree)
            .map_err(|_| UNAVAILABLE)?;
        req.SetTreeFilter(&eyes.0.ControlViewCondition().map_err(|_| UNAVAILABLE)?)
            .map_err(|_| UNAVAILABLE)?;
        for key in [
            UIA_NamePropertyId,
            UIA_ControlTypePropertyId,
            UIA_ProcessIdPropertyId,
            UIA_IsEnabledPropertyId,
            UIA_BoundingRectanglePropertyId,
            UIA_IsOffscreenPropertyId,
            UIA_IsPasswordPropertyId,
            UIA_HasKeyboardFocusPropertyId,
            UIA_ToggleToggleStatePropertyId,
            UIA_SelectionItemIsSelectedPropertyId,
            UIA_ExpandCollapseExpandCollapseStatePropertyId,
        ] {
            req.AddProperty(key).map_err(|_| UNAVAILABLE)?;
        }
        let root = eyes
            .0
            .ElementFromHandleBuildCache(HWND(p.view.handle as _), &req)
            .map_err(|_| UNAVAILABLE)?;
        let mut queue = VecDeque::from([(root, None::<String>, 0u8)]);
        let mut visited = 0;
        while let Some((e, parent, depth)) = queue.pop_front() {
            overlay::check()?;
            visited += 1;
            if visited > 1800 || depth > 64 {
                return Err("Window too complex. Choose a smaller window.");
            }
            let mut ancestor = parent.clone();
            if depth != 0 && !e.CachedIsOffscreen().map_err(|_| UNSAFE)?.as_bool() {
                if e.CachedIsPassword().map_err(|_| UNSAFE)?.as_bool() {
                    return Err(UNSAFE);
                }
                let pid = e.CachedProcessId().map_err(|_| UNSAFE)? as u32;
                if let std::collections::hash_map::Entry::Vacant(slot) = processes.entry(pid) {
                    let child = process(pid)?;
                    if !allowed_app(&child, &title, &p.exclusions) {
                        return Err(EXCLUDED);
                    }
                    slot.insert(child);
                }
                let name = e.CachedName().map_err(|_| UNSAFE)?.to_string();
                if injection(&name) || private(&name) {
                    return Err(UNSAFE);
                }
                labels.extend(name.chars().take(500));
                let role = role(e.CachedControlType().map_err(|_| STALE)?);
                let r = e.CachedBoundingRectangle().map_err(|_| STALE)?;
                let bounds = [r.left, r.top, r.right, r.bottom];
                if screen.nodes.len() < 96
                    && role != "group"
                    && contained(bounds, p.view.bounds)
                    && printable(&name)
                    && !sensitive(&name)
                    && (role == "edit" || !name.is_empty())
                {
                    let id = format!("@e{}", elements.len() + 1);
                    let mut state = if e.CachedIsEnabled().map_err(|_| STALE)?.as_bool() {
                        "enabled"
                    } else {
                        "disabled"
                    }
                    .to_owned();
                    if e.CachedHasKeyboardFocus().map_err(|_| STALE)?.as_bool() {
                        state.push_str(" focused")
                    }
                    if let Ok(v) = e.GetCachedPropertyValue(UIA_ToggleToggleStatePropertyId)
                        && let Ok(n) = i32::try_from(&v)
                    {
                        state.push_str(if n == 1 { " on" } else { " off" })
                    }
                    if let Ok(v) = e.GetCachedPropertyValue(UIA_SelectionItemIsSelectedPropertyId)
                        && bool::try_from(&v).unwrap_or(false)
                    {
                        state.push_str(" selected")
                    }
                    if let Ok(v) =
                        e.GetCachedPropertyValue(UIA_ExpandCollapseExpandCollapseStatePropertyId)
                        && let Ok(n) = i32::try_from(&v)
                    {
                        state.push_str(if n == 1 { " expanded" } else { " collapsed" })
                    }
                    if pointed
                        && let Some(target) = &p.point
                        && target.bounds == bounds
                        && identity(&e).as_ref() == Ok(target)
                    {
                        screen.pointed = Some(id.clone());
                    }
                    ancestor = Some(id.clone());
                    screen.nodes.push(Node {
                        id,
                        parent,
                        role: role.into(),
                        name: name.chars().take(88).collect(),
                        state,
                        bounds,
                    });
                    elements.push(e.clone())
                }
            }
            if let Ok(kids) = e.GetCachedChildren() {
                let count = kids.Length().map_err(|_| UNAVAILABLE)?;
                if count > 1800 || queue.len() + count as usize > 1800 {
                    return Err(UNAVAILABLE);
                }
                for i in 0..count {
                    queue.push_back((
                        kids.GetElement(i).map_err(|_| UNAVAILABLE)?,
                        ancestor.clone(),
                        depth + 1,
                    ))
                }
            }
        }
    }
    if injection(&labels) {
        return Err(UNSAFE);
    }
    if screen.nodes.is_empty() {
        return Err(UNAVAILABLE);
    }
    if pointed && p.point.is_some() && screen.pointed.is_none() {
        return Err(STALE);
    }
    p.verify(eyes)?;
    if runtime(&eyes.check(p.view)?)? != focus || eyes::title(p.view.handle) != title {
        return Err(STALE);
    }
    Ok(Frame {
        screen,
        elements,
        focus,
        title,
    })
}

fn center([x, y, r, b]: [i32; 4]) -> (i32, i32) {
    (x + (r - x) / 2, y + (b - y) / 2)
}
fn unchanged(
    eyes: &Eyes,
    p: &Pick,
    f: &Frame,
    id: &Identity,
    e: &Element,
    serial: u64,
) -> Result<()> {
    live(serial)?;
    p.verify(eyes)?;
    if eyes::title(p.view.handle) != f.title
        || runtime(&eyes.check(p.view)?)? != f.focus
        || !eyes.belongs(p.view, e)
        || identity(e)? != *id
        || !contained(id.bounds, p.view.bounds)
    {
        return Err(STALE);
    }
    live(serial)
}
fn effect(eyes: &Eyes, p: &Pick, f: &Frame, a: &Action, serial: u64) -> Result<()> {
    let el = if a.target.starts_with("@e") {
        let index = f
            .screen
            .nodes
            .iter()
            .position(|v| v.id == a.target)
            .ok_or(STALE)?;
        f.elements[index].clone()
    } else {
        eyes.check(p.view)?
    };
    let id = identity(&el)?;
    let check = || unchanged(eyes, p, f, &id, &el, serial);
    let (x, y) = center(id.bounds);
    let blocked = "The app did not accept the requested pattern. No retry sent.";
    check()?;
    // A failed pattern might already have acted. Never fall through after calling it.
    unsafe {
        match a.op {
            Op::Click => {
                overlay::cue(x, y)?;
                if let Ok(pat) =
                    el.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)
                {
                    check()?;
                    pat.Invoke().map_err(|_| blocked)?
                } else if let Ok(pat) =
                    el.GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId)
                {
                    check()?;
                    pat.Toggle().map_err(|_| blocked)?
                } else if let Ok(pat) = el
                    .GetCurrentPatternAs::<IUIAutomationExpandCollapsePattern>(
                        UIA_ExpandCollapsePatternId,
                    )
                {
                    let state = pat.CurrentExpandCollapseState().map_err(|_| blocked)?;
                    check()?;
                    if state == ExpandCollapseState_Expanded {
                        pat.Collapse()
                    } else {
                        pat.Expand()
                    }
                    .map_err(|_| blocked)?
                } else if let Ok(pat) = el.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(
                    UIA_SelectionItemPatternId,
                ) {
                    check()?;
                    pat.Select().map_err(|_| blocked)?
                } else {
                    if identity(&at(eyes, x, y)?)? != id {
                        return Err(STALE);
                    }
                    check()?;
                    input::click(x, y)?
                }
            }
            Op::Type => {
                let pat = el
                    .GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
                    .map_err(|_| blocked)?;
                if pat.CurrentIsReadOnly().map_err(|_| blocked)?.as_bool() {
                    return Err(blocked);
                }
                check()?;
                pat.SetValue(&BSTR::from(&a.value)).map_err(|_| blocked)?;
                // Some web controls reflect a successful SetValue asynchronously.
                // Poll the same element, never replay the edit or inspect a replacement.
                let until = Instant::now() + Duration::from_millis(850);
                loop {
                    live(serial)?;
                    p.verify(eyes)?;
                    if identity(&el)? != id {
                        return Err(STALE);
                    }
                    if pat.CurrentValue().map_err(|_| blocked)? == a.value.as_str() {
                        break;
                    }
                    if Instant::now() >= until {
                        return Err("Text not verified. Inspect the field.");
                    }
                    overlay::delay(50)?;
                }
            }
            Op::Key => {
                let key = match a.value.as_str() {
                    "escape" => input::Gesture::Escape,
                    "enter" => input::Gesture::Enter,
                    "ctrl+s" => input::Gesture::Save,
                    _ => return Err(BAD),
                };
                check()?;
                input::dispatch(&key.batch())?
            }
            Op::Scroll => {
                let pat = el
                    .GetCurrentPatternAs::<IUIAutomationScrollPattern>(UIA_ScrollPatternId)
                    .map_err(|_| blocked)?;
                let (dir, n) = a.value.split_once(' ').ok_or(BAD)?;
                for _ in 0..n.parse::<u8>().map_err(|_| BAD)? {
                    check()?;
                    pat.Scroll(
                        ScrollAmount_NoAmount,
                        if dir == "up" {
                            ScrollAmount_SmallDecrement
                        } else {
                            ScrollAmount_SmallIncrement
                        },
                    )
                    .map_err(|_| blocked)?;
                }
            }
            Op::Open => {
                // "open app" may activate only the already approved running window.
                check()?;
                if SetForegroundWindow(p.view.handle as _) == 0 {
                    return Err(STALE);
                }
            }
            Op::Confirm => (),
            _ => return Err(BAD),
        }
    }
    overlay::delay(260)
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub status: String,
    pub steps: Vec<String>,
    pub latencies: Vec<u64>,
    pub model_ms: Vec<u64>,
}
pub struct Options<'a> {
    pub owner: usize,
    pub mode: Mode,
    pub task: &'a str,
    pub destination: &'a str,
    pub share_image: bool,
    pub exclusions: &'a str,
    pub serial: u64,
    pub limit: usize,
}
fn ms(start: Instant) -> u64 {
    start.elapsed().as_millis() as u64
}
fn wait_foreground(p: &Pick, serial: u64) -> Result<()> {
    let until = Instant::now() + Duration::from_secs(12);
    while eyes::view() != Some(p.view) {
        valid(serial)?;
        if Instant::now() > until {
            return Err("Bring the chosen window to the front within 12 seconds.");
        }
        std::thread::sleep(Duration::from_millis(40))
    }
    Ok(())
}
fn compare(before: &Frame, after: &Frame) -> Result<()> {
    if before.title != after.title
        || before.focus != after.focus
        || before.screen.nodes != after.screen.nodes
        || before.screen.pointed != after.screen.pointed
    {
        return Err(STALE);
    }
    Ok(())
}
pub fn run(
    p: Pick,
    options: Options<'_>,
    mut plan: impl FnMut(&Turn<'_>, Option<&[u8]>) -> Result<String>,
) -> Result<Report> {
    let _guard = desktop::OWNER
        .try_lock()
        .map_err(|_| "Another Windows task is active.")?;
    let _apt = desktop::init()?;
    let mut eyes = Eyes::new()?;
    eyes.1 = true;
    let Options {
        owner,
        mode,
        task,
        destination,
        share_image,
        exclusions,
        serial,
        limit,
    } = options;
    valid(serial)?;
    check_goal(task)?;
    if exclusions != p.exclusions
        || p.when.elapsed() > Duration::from_secs(180)
        || !(1..=LIMIT).contains(&limit)
        || eyes::foreground() != owner
        || p.title != eyes::title(p.view.handle)
        || app(p.view, exclusions)? != p.exe
    {
        return Err(STALE);
    }
    eyes.focus()?;
    let media = if share_image {
        "control names, states, bounds AND a reduced image of the entire chosen window"
    } else {
        "control names, states and bounds only"
    };
    let behavior = if mode == Mode::Guide {
        "Guide draws instructions only."
    } else {
        "Do requests a new Yes for each effect."
    };
    desktop::confirm(
        owner,
        &format!(
            "{behavior}\n{}\n\nTask: {task}\n\nSend this request and {media} to:\n{destination}\nUp to {limit} steps. Provider charges may apply.\n\nAfter Yes, switch to the selected window within 12 seconds. Once the border appears, any physical input stops the run.",
            p.description()
        ),
    )?;
    valid(serial)?;
    wait_foreground(&p, serial)?;
    std::thread::sleep(Duration::from_millis(320));
    valid(serial)?;
    if eyes::title(p.view.handle) != p.title {
        return Err(STALE);
    }
    p.verify(&eyes)?;
    let mut watch = Some(overlay::Watch::start(owner)?);
    let mut report = Report {
        status: "Step limit reached. Inspect the app.".into(),
        steps: vec![],
        latencies: vec![],
        model_ms: vec![],
    };
    let mut history = vec![];
    let mut previous_nodes = Vec::new();
    let started = Instant::now();
    for step in 1..=limit {
        live(serial)?;
        if started.elapsed() > Duration::from_secs(240) {
            return Err("Session expired.");
        }
        let start = Instant::now();
        let f = observe(&eyes, &p, true)?;
        check_screen(&f.screen, exclusions)?;
        let image = if share_image {
            Some(Visual::thumbnail(&eyes, p.view)?)
        } else {
            None
        };
        p.verify(&eyes)?;
        live(serial)?;
        let turn = Turn {
            mode,
            task,
            step,
            previous: &history,
            untrusted_screen: &f.screen,
        };
        let clock = Instant::now();
        let reply = plan(&turn, image.as_deref())?;
        report.model_ms.push(ms(clock));
        drop(image);
        live(serial)?;
        let a = parse(&reply)?;
        let decision = policy(mode, &f.screen, &a, task, exclusions)?;
        if history.last() == Some(&reply)
            && !matches!(a.op, Op::Wait | Op::Scroll)
            && !(a.op == Op::Click && f.screen.nodes != previous_nodes)
        {
            return Err("Repeated action. Inspect the app.");
        }
        let current = observe(&eyes, &p, true)?;
        compare(&f, &current)?;
        let selected = f.screen.nodes.iter().position(|v| v.id == a.target);
        let original = selected.map(|i| identity(&f.elements[i])).transpose()?;
        if let Some(i) = selected
            && Some(identity(&current.elements[i])?) != original
        {
            return Err(STALE);
        }
        let mut review = 0;
        let summary = match selected {
            Some(i) => format!("{:?} {} · {}", a.op, a.target, f.screen.nodes[i].name),
            None => format!("{:?}", a.op),
        };
        match decision {
            Gate::Complete => {
                report.status = "Planner finished. Check the visible result.".into();
            }
            Gate::Stop => {
                report.status = format!("Stopped for your input · {}", a.label);
            }
            Gate::Wait => overlay::delay(a.value.parse().map_err(|_| BAD)?)?,
            Gate::Annotate => {
                if let Some(i) = selected
                    && a.label == "Selected control"
                {
                    overlay::caption(&format!("Here · {}", f.screen.nodes[i].name))?;
                } else {
                    overlay::caption(&a.label)?;
                }
                if let Some(i) = selected {
                    let (x, y) = center(f.screen.nodes[i].bounds);
                    overlay::cue(x, y)?;
                }
                for _ in 0..25 {
                    overlay::delay(100)?;
                    p.verify(&eyes)?;
                }
            }
            Gate::Review => {
                let field = if let Some(i) = selected {
                    let n = &f.screen.nodes[i];
                    format!("{} {} · {} · {:?}", n.id, n.role, n.name, n.bounds)
                } else {
                    format!(
                        "Focused {} · {}",
                        role(eyes::role(&eyes.focus()?)),
                        eyes::name(&eyes.focus()?)
                            .chars()
                            .take(80)
                            .collect::<String>()
                    )
                };
                let action = match a.op {
                    Op::Type => format!("Replace the entire field with: {}", a.value),
                    Op::Click => {
                        "Activate this control once. This can submit or change data.".into()
                    }
                    Op::Open => "Activate the selected running window.".into(),
                    Op::Confirm => format!(
                        "Model asks: {}. This does not approve any other step.",
                        a.label
                    ),
                    _ => format!("{:?} {}", a.op, a.value),
                };
                let message = format!(
                    "Step {step} · {}\nYour task: {task}\n\n{action}\nTarget: {field}\n\nApprove only this step? Verify the target and its effect. The next action requires a new decision.",
                    p.exe
                );
                live(serial)?;
                // The run is paused during the native dialog. No input hooks
                // interpret the user's click on the confirmation as a grant.
                drop(watch.take());
                let paused = Instant::now();
                desktop::confirm(0, &message)?;
                valid(serial)?;
                wait_foreground(&p, serial)?;
                review = ms(paused);
                if review > 60_000 {
                    return Err("Approval expired.");
                }
                watch = Some(overlay::Watch::start(owner)?);
                let fresh = observe(&eyes, &p, true)?;
                compare(&f, &fresh)?;
                if let Some(i) = selected
                    && Some(identity(&fresh.elements[i])?) != original
                {
                    return Err(STALE);
                }
                if policy(mode, &fresh.screen, &a, task, exclusions)? != Gate::Review {
                    return Err(STALE);
                }
                effect(&eyes, &p, &fresh, &a, serial)?;
            }
        }
        report.latencies.push(ms(start).saturating_sub(review));
        report.steps.push(summary);
        if matches!(decision, Gate::Stop | Gate::Complete) {
            break;
        }
        previous_nodes = f.screen.nodes;
        history.push(reply);
    }
    drop(watch);
    Ok(report)
}

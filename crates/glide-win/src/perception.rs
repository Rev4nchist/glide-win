use anyhow::{Context, Result, ensure};
use glide_core::{
    coords::*,
    instant,
    observation::{Element, Screen},
};
use std::collections::HashMap;
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        Security::*,
        System::{Com::*, Threading::*},
        UI::{Accessibility::*, WindowsAndMessaging::*},
    },
    core::PWSTR,
};
pub struct Reader {
    pub uia: IUIAutomation,
    cache: IUIAutomationCacheRequest,
    edge: i32,
    pub refs: HashMap<u32, IUIAutomationElement>,
    notes: HashMap<String, String>,
}
pub fn foreground(s: &Screen) -> Result<()> {
    unsafe {
        let hwnd = GetForegroundWindow();
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        ensure!(
            hwnd.0 as isize == s.window && pid == s.pid,
            "foreground window changed"
        );
    }
    Ok(())
}
struct Handle(HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
fn elevated(h: HANDLE) -> Result<bool> {
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(h, TOKEN_QUERY, &mut token)?;
        let token = Handle(token);
        let mut level = TOKEN_ELEVATION::default();
        let mut len = 0;
        GetTokenInformation(
            token.0,
            TokenElevation,
            Some((&mut level as *mut TOKEN_ELEVATION).cast()),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut len,
        )?;
        Ok(level.TokenIsElevated != 0)
    }
}
fn process(pid: u32) -> Result<String> {
    unsafe {
        let proc = Handle(
            OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid)
                .context("cannot inspect foreground process")?,
        );
        ensure!(
            !elevated(proc.0)? || elevated(GetCurrentProcess())?,
            "UIPI: cannot control elevated window"
        );
        let mut buf = [0; 32768];
        let mut n = buf.len() as u32;
        QueryFullProcessImageNameW(proc.0, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut n)?;
        Ok(String::from_utf16_lossy(&buf[..n as usize])
            .rsplit('\\')
            .next()
            .unwrap()
            .to_owned())
    }
}
fn rect(r: RECT) -> Rect {
    Rect(
        r.left,
        r.top,
        r.right.saturating_sub(r.left),
        r.bottom.saturating_sub(r.top),
    )
}
#[allow(non_upper_case_globals)]
pub fn role(id: UIA_CONTROLTYPE_ID) -> &'static str {
    match id {
        UIA_ButtonControlTypeId => "button",
        UIA_EditControlTypeId => "field",
        UIA_DocumentControlTypeId => "document",
        UIA_ComboBoxControlTypeId => "combo",
        UIA_MenuItemControlTypeId => "menu",
        UIA_TabItemControlTypeId => "tab",
        UIA_HyperlinkControlTypeId => "link",
        UIA_CheckBoxControlTypeId => "checkbox",
        UIA_RadioButtonControlTypeId => "radio",
        UIA_ListItemControlTypeId | UIA_TreeItemControlTypeId | UIA_DataItemControlTypeId => "row",
        UIA_TextControlTypeId => "text",
        UIA_WindowControlTypeId => "window",
        _ => "control",
    }
}
impl Reader {
    pub fn new(edge: i32) -> Result<Self> {
        let mut notes = HashMap::new();
        if let Some(dir) = std::env::var_os("APPDATA") {
            let path = std::path::PathBuf::from(dir)
                .join("Glide")
                .join("AppNotes.json");
            if path.exists() {
                notes = serde_json::from_slice(&std::fs::read(path)?)?
            }
        }
        unsafe {
            let uia: IUIAutomation = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)?;
            let cache = uia.CreateCacheRequest()?;
            for p in [
                UIA_NamePropertyId,
                UIA_ControlTypePropertyId,
                UIA_BoundingRectanglePropertyId,
                UIA_IsEnabledPropertyId,
                UIA_IsPasswordPropertyId,
                UIA_HasKeyboardFocusPropertyId,
                UIA_IsOffscreenPropertyId,
            ] {
                cache.AddProperty(p)?
            }
            cache.SetTreeScope(TreeScope_Subtree)?;
            cache.SetTreeFilter(&uia.ControlViewCondition()?)?;
            Ok(Self {
                uia,
                cache,
                edge,
                refs: HashMap::new(),
                notes,
            })
        }
    }
    pub fn read(&mut self) -> Result<Screen> {
        let s = self.read_window(unsafe { GetForegroundWindow() })?;
        foreground(&s)?;
        Ok(s)
    }
    fn read_window(&mut self, hwnd: HWND) -> Result<Screen> {
        unsafe {
            ensure!(!hwnd.0.is_null(), "no foreground window on this desktop");
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            let app = process(pid)?;
            let mut title = [0; 1024];
            let n = GetWindowTextW(hwnd, &mut title);
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info).ok()?;
            let canvas = Canvas::fit(rect(info.rcMonitor), self.edge);
            // Fetch the entire control view once, then walk the local cache.
            // Retaining the parent window lets the gate isolate dialog warnings.
            let root = self.uia.ElementFromHandleBuildCache(hwnd, &self.cache)?;
            let mut stack = vec![(root, None)];
            let mut dialogs = HashMap::<u32, String>::new();
            let mut parents = vec![];
            let mut visited = 0;
            let mut truncated = false;
            let mut elements = vec![];
            self.refs.clear();
            while let Some((el, parent)) = stack.pop() {
                visited += 1;
                if visited > 6001 {
                    truncated = true;
                    break;
                }
                let id = visited - 1;
                let role = role(el.CachedControlType()?);
                let dialog = if id != 0 && role == "window" {
                    Some(id)
                } else {
                    parent
                };
                if let Ok(children) = el.GetCachedChildren() {
                    let count = children.Length()?;
                    let budget = 6001 - visited as i32 - stack.len() as i32;
                    truncated |= count > budget;
                    for j in (0..count.min(budget)).rev() {
                        stack.push((children.GetElement(j)?, dialog))
                    }
                }
                if id == 0 {
                    continue;
                }
                if el.CachedIsOffscreen().is_ok_and(|v| v.as_bool()) {
                    continue;
                }
                let Ok(r) = el.CachedBoundingRectangle() else {
                    continue;
                };
                let r = rect(r);
                if r.2 <= 0
                    || r.3 <= 0
                    || r.2 > 100000
                    || r.3 > 100000
                    || !canvas.screen.contains(r.center())
                {
                    continue;
                }
                let password = el.CachedIsPassword().map(|p| p.as_bool()).unwrap_or(true);
                let focused = el.CachedHasKeyboardFocus().is_ok_and(|v| v.as_bool());
                let label = if password {
                    "Protected input".into()
                } else {
                    el.CachedName().unwrap_or_default().to_string()
                };
                if role == "control" && label.is_empty() && !focused {
                    continue;
                }
                // Never request Value for the whole tree. Only read verified public edit controls.
                let value = if !password
                    && matches!(role, "field" | "combo")
                    && el.CurrentIsPassword().is_ok_and(|p| !p.as_bool())
                {
                    el.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
                        .and_then(|p| p.CurrentValue())
                        .ok()
                        .map(|v| v.to_string())
                } else {
                    None
                };
                if let Some(layer) = dialog {
                    let context = dialogs.entry(layer).or_default();
                    if !password
                        && matches!(role, "text" | "window" | "control")
                        && context.len() < 4096
                    {
                        context.push(' ');
                        context.extend(label.chars().take(500));
                    }
                }
                parents.push(dialog);
                elements.push(Element {
                    id,
                    role: role.into(),
                    label,
                    value,
                    focused,
                    password,
                    rect: r,
                    disabled: !el.CachedIsEnabled().is_ok_and(|v| v.as_bool()),
                    ..Default::default()
                });
                self.refs.insert(id, el);
                if elements.len() == 500 {
                    break;
                }
            }
            for (e, layer) in elements.iter_mut().zip(parents) {
                if matches!(e.role.as_str(), "button" | "menu" | "link") {
                    e.dialog = layer
                        .and_then(|l| dialogs.get(&l))
                        .filter(|s| !s.trim().is_empty())
                        .cloned()
                }
            }
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs()
                % 86400;
            let s = Screen {
                window: hwnd.0 as isize,
                pid,
                title: String::from_utf16_lossy(&title[..n as usize]),
                notes: instant::notes(&app, &self.notes),
                app,
                canvas,
                time: format!("{:02}:{:02}:{:02}", now / 3600, now / 60 % 60, now % 60),
                truncated: truncated || elements.len() == 500,
                elements,
                jpeg: None,
            };
            Ok(s)
        }
    }
}

#[test]
#[ignore = "reads visible UIA trees on the interactive Windows desktop"]
fn app_latency() -> Result<()> {
    use std::time::Instant;
    unsafe extern "system" fn collect(hwnd: HWND, data: LPARAM) -> windows::core::BOOL {
        unsafe {
            if IsWindowVisible(hwnd).as_bool()
                && !IsIconic(hwnd).as_bool()
                && GetWindowTextLengthW(hwnd) > 0
            {
                (*(data.0 as *mut Vec<HWND>)).push(hwnd);
            }
        }
        true.into()
    }
    crate::worker(false, 1280, |d| {
        let mut handles = Vec::<HWND>::new();
        unsafe {
            EnumWindows(
                Some(collect),
                LPARAM((&mut handles as *mut Vec<HWND>) as isize),
            )?
        }
        let mut seen = std::collections::HashSet::new();
        for hwnd in handles {
            let mut pid = 0;
            unsafe {
                GetWindowThreadProcessId(hwnd, Some(&mut pid));
            }
            let Ok(app) = process(pid) else { continue };
            if !matches!(
                app.to_lowercase().as_str(),
                "chrome.exe"
                    | "msedge.exe"
                    | "notepad.exe"
                    | "explorer.exe"
                    | "systemsettings.exe"
                    | "applicationframehost.exe"
                    | "slack.exe"
                    | "code.exe"
                    | "t3 code (beta).exe"
            ) || !seen.insert(app.clone())
            {
                continue;
            }
            let mut times = vec![];
            let mut count = 0;
            for _ in 0..6 {
                let start = Instant::now();
                match d.reader.read_window(hwnd) {
                    Ok(s) => {
                        times.push(start.elapsed().as_secs_f64() * 1000.);
                        count = s.elements.len();
                    }
                    Err(e) => {
                        println!("{app} {e}");
                        break;
                    }
                }
            }
            if times.len() == 6 {
                times[1..].sort_by(f64::total_cmp);
                println!(
                    "{app} elements {count} first {:.1} ms warm median {:.1} ms",
                    times[0], times[3]
                );
            }
        }
        Ok(())
    })
}

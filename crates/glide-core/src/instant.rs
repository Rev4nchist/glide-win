use crate::action_dsl::Action;
use std::collections::HashMap;
pub fn notes(app: &str, custom: &HashMap<String, String>) -> String {
    let app = app.to_lowercase();
    if let Some(note) = custom.get(&app) {
        return note.clone();
    }
    match app.as_str() {
        "chrome.exe" | "msedge.exe" | "firefox.exe" | "brave.exe" => {
            "Ctrl+L address bar, Ctrl+T new tab, Ctrl+W close tab, Alt+Left back, Alt+Right forward."
        }
        "explorer.exe" => "Ctrl+L address bar, Alt+Up parent, Alt+Left back.",
        "notepad.exe" => "Ctrl+F find, Ctrl+H replace.",
        _ => ""
    }.into()
}
pub fn app_exe(name: &str) -> Option<&'static str> {
    Some(match name.to_lowercase().trim_end_matches(".exe") {
        "calculator" | "calc" => "calc.exe",
        "notepad" => "notepad.exe",
        "file explorer" | "explorer" => "explorer.exe",
        "paint" | "mspaint" => "mspaint.exe",
        "edge" | "microsoft edge" | "msedge" => "msedge.exe",
        "chrome" | "google chrome" => "chrome.exe",
        "firefox" => "firefox.exe",
        "vscode" | "visual studio code" | "vs code" | "code" => "Code.exe",
        _ => return None,
    })
}
pub fn command(task: &str, app: &str) -> Option<Action> {
    let task = task.trim().to_lowercase();
    if let Some(name) = task
        .strip_prefix("open ")
        .or_else(|| task.strip_prefix("launch "))
    {
        return app_exe(name).map(|exe| Action::Open(exe.into()));
    }
    if !matches!(
        app.to_lowercase().as_str(),
        "chrome.exe" | "msedge.exe" | "firefox.exe" | "brave.exe"
    ) {
        return None;
    }
    let key = match task.as_str() {
        "new tab" | "open a new tab" => "ctrl+t",
        "close tab" => "ctrl+w",
        "address bar" => "ctrl+l",
        "back" | "go back" => "alt+left",
        "forward" | "go forward" => "alt+right",
        _ => return None,
    };
    Some(Action::Key(vec![key.into()]))
}

use crate::coords::*;
use std::collections::BTreeMap;
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Element {
    pub id: u32,
    pub role: String,
    pub label: String,
    pub value: Option<String>,
    pub rect: Rect,
    pub focused: bool,
    pub password: bool,
    pub disabled: bool,
    pub selected: bool,
    pub default_button: bool,
    pub dialog: Option<String>,
}
impl Element {
    pub fn editable(&self) -> bool {
        !self.disabled
            && !self.password
            && matches!(self.role.as_str(), "field" | "document" | "combo")
    }
    fn line(&self, c: Canvas) -> String {
        let (x, y) = c.project(self.rect.center());
        let mut s = format!("#{} {} \"{}\"", self.id, self.role, clean(&self.label, 140));
        if self.password {
            s.push_str(" (password)")
        } else if let Some(value) = &self.value {
            s.push_str(&format!(" =\"{}\"", clean(value, 200)))
        }
        s.push_str(&format!(" @{x},{y}"));
        for (flag, name) in [
            (self.disabled, "disabled"),
            (self.focused, "focused"),
            (self.selected, "selected"),
            (self.default_button, "default"),
        ] {
            if flag {
                s.push_str(&format!(" ({name})"))
            }
        }
        s
    }
}
pub fn clean(s: &str, n: usize) -> String {
    s.chars()
        .filter(|c| {
            !matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' |
                '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{ad}')
        })
        .map(|c| match c {
            '<' => '‹',
            '>' => '›',
            '"' => '”',
            c if c.is_control() || c.is_whitespace() => ' ',
            _ => c,
        })
        .take(n)
        .collect()
}
#[derive(Clone, Debug, Default)]
pub struct Screen {
    pub app: String,
    pub title: String,
    pub pid: u32,
    pub window: isize,
    pub canvas: Canvas,
    pub elements: Vec<Element>,
    pub time: String,
    pub notes: String,
    pub jpeg: Option<Vec<u8>>,
    pub truncated: bool,
}
impl Screen {
    pub fn same_window(&self, b: &Self) -> bool {
        self.window == b.window
            && self.app == b.app
            && self.pid == b.pid
            && self.title == b.title
            && self.canvas == b.canvas
    }
    pub fn unchanged(&self, b: &Self) -> bool {
        self.same_window(b) && self.elements == b.elements
    }
    pub fn focused(&self) -> Option<&Element> {
        self.elements.iter().find(|e| e.focused)
    }
    pub fn full(&self) -> String {
        Memory::default().render(self, true)
    }
}
#[derive(Default)]
pub struct Memory {
    base: Option<(Screen, BTreeMap<u32, String>)>,
    count: u8,
}
impl Memory {
    pub fn render(&mut self, s: &Screen, force: bool) -> String {
        let lines: BTreeMap<_, _> = s
            .elements
            .iter()
            .map(|e| (e.id, e.line(s.canvas)))
            .collect();
        let mut body = format!(
            "elements:\n{}",
            lines.values().cloned().collect::<Vec<_>>().join("\n")
        );
        let mut full = true;
        if let Some((base, old)) = &self.base {
            if !force
                && self.count < 8
                && !lines.is_empty()
                && !old.is_empty()
                && s.same_window(base)
            {
                let mut changes = String::new();
                for (kind, existing) in [("changed", true), ("added", false)] {
                    let group: Vec<_> = lines
                        .iter()
                        .filter(|(k, v)| old.contains_key(k) == existing && old.get(k) != Some(v))
                        .map(|(_, v)| v.as_str())
                        .collect();
                    if !group.is_empty() {
                        changes += &format!("\n{kind}:\n{}", group.join("\n"))
                    }
                }
                let removed: Vec<_> = old
                    .keys()
                    .filter(|k| !lines.contains_key(k))
                    .map(|k| format!("#{k}"))
                    .collect();
                if !removed.is_empty() {
                    changes += &format!("\nremoved: {}", removed.join(" "))
                }
                let delta = if changes.is_empty() {
                    format!(
                        "elements: same as the full list at {} (no changes)",
                        base.time
                    )
                } else {
                    format!(
                        "elements: same window as the full list at {}; only changes are listed (every other element there is unchanged){changes}",
                        base.time
                    )
                };
                if delta.chars().count() * 5 <= body.chars().count() * 3 {
                    body = delta;
                    self.count += 1;
                    full = false
                }
            }
        }
        let mut header = format!(
            "<screen time=\"{}\">\napp: {}  window: \"{}\"\ncanvas: {}x{}",
            s.time,
            clean(&s.app, 60),
            clean(&s.title, 80),
            s.canvas.width,
            s.canvas.height
        );
        if full {
            self.count = 0;
            let mut base = s.clone();
            base.jpeg = None;
            base.elements.clear();
            self.base = Some((base, lines));
            if !s.notes.is_empty() {
                header += &format!("\napp notes: {}", clean(&s.notes, 300))
            }
        }
        if s.jpeg.is_some() {
            header += "\nscreenshot: attached"
        }
        if s.truncated {
            body += "\n… (list truncated)"
        }
        format!("{header}\n{body}\n</screen>")
    }
}
pub fn message(screen: &str, task: Option<&str>) -> String {
    match task {
        Some(t) => format!("{screen}\nUser task: {t}"),
        None => format!("{screen}\nContinue the same task."),
    }
}

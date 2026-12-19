use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;
#[derive(Debug, Copy, Clone, PartialEq, Serialize)]
pub enum Target {
    Id(u32),
    Point(i32, i32),
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Action {
    Click(Target, String, u8, Vec<String>),
    Move(Target),
    Drag(Target, Target),
    Scroll(Option<Target>, i32, i32),
    Type(String),
    Set(Target, String),
    Key(Vec<String>),
    Open(String),
    Wait(u64),
    Look(bool),
    Say(String),
    Confirm(String),
    Draw(String, String),
    Clear,
    Done,
    Prose(String),
}
#[derive(Default)]
pub struct Parser(String);
impl Parser {
    pub fn feed(&mut self, s: &str) -> Vec<Result<Action>> {
        self.0.push_str(s);
        let mut out = vec![];
        while let Some(i) = self.0.find(['\r', '\n']) {
            if let Some(a) = parse(&self.0[..i]).transpose() {
                out.push(a)
            }
            self.0.drain(..=i);
        }
        out
    }
    pub fn finish(&mut self) -> Result<Option<Action>> {
        parse(&std::mem::take(&mut self.0))
    }
}
fn pop<'a>(s: &mut &'a str) -> &'a str {
    let (a, b) = s.split_once(char::is_whitespace).unwrap_or((s, ""));
    *s = b.trim_start();
    a
}
fn target(s: &mut &str) -> Result<Target> {
    let a = pop(s);
    if let Some(id) = a
        .strip_prefix('#')
        .map(|v| v.trim_end_matches([',', ';', ':', '.', ')', ']']))
        .or_else(|| a.strip_prefix('[')?.strip_suffix(']'))
    {
        ensure!(id.len() <= 5, "invalid element id");
        return Ok(Target::Id(id.parse()?));
    }
    let (x, y) = a
        .trim_start_matches(['@', '('])
        .split_once(',')
        .context("expected #id or x,y")?;
    let y = if y.is_empty() { pop(s) } else { y };
    Ok(Target::Point(x.parse()?, y.trim_end_matches(')').parse()?))
}
fn string(s: &str) -> Result<String> {
    let mut chars = s.chars();
    let end = match chars.next() {
        Some('"') => Some('"'),
        Some('“' | '”') => Some('”'),
        Some('‘') if s.ends_with('’') => Some('’'),
        Some(q @ ('\'' | '`')) if s.ends_with(q) && s.len() > 1 => Some(q),
        _ => {
            chars = s.chars();
            None
        }
    };
    let mut out = String::new();
    while let Some(c) = chars.next() {
        if Some(c) == end || (end == Some('”') && c == '"') {
            return Ok(out);
        }
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some(c @ ('\\' | '"' | '“' | '”')) => out.push(c),
                Some(c) => {
                    out.push('\\');
                    out.push(c)
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c)
        }
    }
    ensure!(end.is_none(), "unterminated quote");
    Ok(out)
}
fn key_name(k: &str) -> &str {
    match k {
        "cmd" | "command" | "control" | "⌘" => "ctrl",
        "opt" | "option" => "alt",
        "windows" | "meta" => "win",
        "return" => "enter",
        "del" => "delete",
        "escape" => "esc",
        _ => k,
    }
}
pub fn combo(s: &str) -> Result<String> {
    if let Some(prefix) = s.strip_suffix('+') {
        return combo(&format!("{prefix}shift+="));
    }
    if let Some(prefix) = s.strip_suffix('?') {
        return combo(&format!("{prefix}shift+/"));
    }
    if s.len() == 1 && s.as_bytes()[0].is_ascii_uppercase() {
        return Ok(format!("shift+{}", s.to_lowercase()));
    }
    let lower = s.to_lowercase();
    let mut parts: Vec<_> = lower.split('+').map(key_name).collect();
    let k = parts.pop().context("missing key")?;
    ensure!(
        k.len() == 1 && k.as_bytes()[0].is_ascii_alphanumeric()
            || matches!(
                k,
                "enter"
                    | "space"
                    | "tab"
                    | "esc"
                    | "backspace"
                    | "delete"
                    | "home"
                    | "end"
                    | "left"
                    | "right"
                    | "up"
                    | "down"
                    | "pageup"
                    | "pagedown"
                    | "insert"
                    | ","
                    | "."
                    | "/"
                    | "-"
                    | "="
                    | "["
                    | "]"
            )
            || k.strip_prefix('f')
                .and_then(|n| n.parse::<u8>().ok())
                .is_some_and(|n| (1..=24).contains(&n)),
        "unknown key"
    );
    ensure!(
        parts
            .iter()
            .all(|m| matches!(*m, "ctrl" | "shift" | "alt" | "win")),
        "unknown modifier"
    );
    parts.sort();
    parts.dedup();
    parts.push(k);
    Ok(parts.join("+"))
}
pub fn parse(raw: &str) -> Result<Option<Action>> {
    use Action::*;
    let mut line = raw.trim();
    if line.is_empty()
        || line.starts_with("```")
        || line.starts_with("//")
        || line == "#"
        || line.starts_with("# ")
    {
        return Ok(None);
    }
    if let Some((a, b)) = line.split_once(char::is_whitespace) {
        if matches!(a, "-" | "*" | "•")
            || a.len() <= 3 && a.ends_with(['.', ')']) && a[..a.len() - 1].parse::<u8>().is_ok()
        {
            line = b.trim()
        }
    }
    if let Some(inner) = line.strip_prefix('`').and_then(|s| s.strip_suffix('`')) {
        line = inner.trim()
    }
    if line.contains("DSML") && line.contains('<') {
        let Some((_, s)) = line.split_once("invoke name=\"") else {
            return Ok(None);
        };
        line = s
            .split("</")
            .next()
            .unwrap()
            .trim_end_matches(['>', '/'])
            .trim();
        if line.matches('"').count() % 2 == 1 {
            line = line.trim_end_matches('"')
        }
        if line.contains("DSML") {
            return Ok(None);
        }
    }
    let mut s = line;
    let verb = pop(&mut s);
    let cmd = verb
        .trim_end_matches([':', '.', '!'])
        .to_lowercase()
        .replace(['-', '_'], "");
    let capital = verb.starts_with(char::is_uppercase) && !s.starts_with(['"', '“']);
    let prose = || Prose(line.into());
    let a = match cmd.as_str() {
        "click" | "tap" | "leftclick" | "doubleclick" | "dblclick" | "tripleclick"
        | "rightclick" | "contextclick" | "middleclick" => {
            let t = target(&mut s)?;
            let mut n = match cmd.as_str() {
                "doubleclick" | "dblclick" => 2,
                "tripleclick" => 3,
                _ => 1,
            };
            let mut button = match cmd.as_str() {
                "rightclick" | "contextclick" => "right",
                "middleclick" => "middle",
                _ => "left",
            };
            let mut mods = vec![];
            for word in s.to_lowercase().split_whitespace() {
                match word {
                    "double" | "twice" | "dbl" | "x2" | "2x" => n = 2,
                    "triple" | "thrice" | "3x" | "x3" => n = 3,
                    "right" | "secondary" | "context" => button = "right",
                    "middle" => button = "middle",
                    _ => {
                        for m in word.split('+').map(key_name) {
                            if matches!(m, "ctrl" | "alt" | "shift" | "win")
                                && !mods.iter().any(|x| x == m)
                            {
                                mods.push(m.to_string())
                            }
                        }
                    }
                }
            }
            Click(t, button.into(), n, mods)
        }
        "move" | "hover" | "mouse" | "moveto" | "mouseto" => Move(target(&mut s)?),
        "drag" | "dragto" => {
            let a = target(&mut s)?;
            if s.starts_with("to ") || s.starts_with("-> ") || s.starts_with("→ ") {
                pop(&mut s);
            }
            Drag(a, target(&mut s)?)
        }
        "scroll" | "swipe" => {
            let mut t = None;
            let mut dir = None;
            let mut nums = vec![];
            while !s.is_empty() {
                let mut tmp = s;
                if let Ok(v) = target(&mut tmp) {
                    t = Some(v);
                    s = tmp;
                    continue;
                }
                let w = pop(&mut s);
                if let Ok(v) = w.parse::<i32>() {
                    nums.push(v.clamp(-100, 100))
                } else if matches!(w, "left" | "right" | "up" | "down") {
                    dir = Some(w)
                }
            }
            let v = nums.first().copied().unwrap_or(5);
            let a = v.abs();
            let (dx, dy) = match dir {
                Some("left") => (-a, 0),
                Some("right") => (a, 0),
                Some("up") => (0, -a),
                Some(_) => (0, a),
                None if nums.len() > 1 => (v, nums[1]),
                _ => (0, v),
            };
            Scroll(t, dx, dy)
        }
        "type" | "write" | "input" | "entertext" | "typetext" => {
            if capital && (s.split_whitespace().count() > 1 || s.ends_with(['.', '!', '?', ':'])) {
                prose()
            } else {
                let v = string(s)?;
                ensure!(!v.is_empty(), "missing text");
                Type(v)
            }
        }
        "set" | "fill" | "replace" | "settext" => {
            let t = target(&mut s)?;
            Set(
                t,
                string(
                    s.strip_prefix("to ")
                        .or_else(|| s.strip_prefix("= "))
                        .unwrap_or(s),
                )?,
            )
        }
        "key" | "keys" | "press" | "hotkey" | "shortcut" | "keypress" | "keystroke" => {
            let mut ks = vec![];
            for w in string(s)?
                .split_whitespace()
                .filter(|w| !matches!(*w, "then" | "and" | ","))
            {
                let w = if w.ends_with("+,") {
                    w
                } else {
                    w.trim_matches(',')
                };
                let (key, n) = w.split_once('*').unwrap_or((w, "1"));
                let n = n.parse::<usize>()?;
                ensure!(n > 0 && n <= 32 - ks.len(), "invalid key repeat count");
                ks.extend(std::iter::repeat_n(combo(key)?, n))
            }
            ensure!(!ks.is_empty(), "missing key");
            Key(ks)
        }
        "open" | "launch" | "goto" | "go" | "navigate" | "visit" | "activate" => {
            let v = string(
                s.strip_prefix("to ")
                    .or_else(|| s.strip_prefix("app "))
                    .unwrap_or(s),
            )?;
            ensure!(!v.is_empty(), "missing app");
            if capital
                && matches!(
                    v.split_whitespace().next(),
                    Some(
                        "the" | "a" | "an" | "it" | "this" | "that" | "your" | "my" | "up" | "into"
                    )
                )
            {
                prose()
            } else {
                Open(v)
            }
        }
        "wait" | "sleep" | "pause" | "delay" => {
            let w = pop(&mut s);
            let secs = w.ends_with('s') && !w.ends_with("ms")
                || matches!(s, "s" | "sec" | "secs" | "second" | "seconds");
            let v = w
                .trim_end_matches("ms")
                .trim_end_matches('s')
                .parse::<f64>()
                .unwrap_or(500.);
            Wait(
                (v * if secs { 1000. } else { 1. })
                    .round()
                    .clamp(0., 15000.) as u64,
            )
        }
        "look" | "observe" | "refresh" | "inspect" => Look(
            ["screen", "shot", "image"]
                .iter()
                .any(|x| s.to_lowercase().contains(x)),
        ),
        "screenshot" | "snap" | "capture" => Look(true),
        "say" | "tell" | "reply" | "answer" | "respond" | "speak" => {
            if s.is_empty() {
                return Ok(None);
            }
            Say(string(s)?)
        }
        "circle" | "ring" | "mark" | "arrow" | "point" | "pointer" | "pointto" | "indicate"
        | "box" | "rect" | "rectangle" | "outline" | "frame" | "highlight" | "hl" | "emphasize"
        | "note" | "label" | "caption" | "bubble" | "annotate" | "text" | "draw" | "path"
        | "line" | "scribble" | "sketch" | "polyline" => {
            ensure!(!s.is_empty(), "missing annotation");
            Draw(cmd, s.into())
        }
        "clear" | "erase" | "cleanup" | "clearall" | "clearannotations" => Clear,
        "confirm" | "ask" | "approve" | "askuser" => Confirm(if s.is_empty() {
            "Continue?".into()
        } else {
            string(s)?
        }),
        "done" | "finish" | "finished" | "complete" | "completed" | "end" | "stop" | "exit" => Done,
        _ if verb.starts_with(char::is_alphabetic)
            && (line.contains(' ') || line.ends_with(['.', '!', '?'])) =>
        {
            prose()
        }
        _ => bail!("unknown command"),
    };
    Ok(Some(a))
}

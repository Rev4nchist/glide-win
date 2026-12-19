use crate::{
    action_dsl::{Action, Target},
    instant::app_exe,
    observation::{Element, Screen, clean},
};
use anyhow::{Context, Result, ensure};

fn words(s: &str) -> String {
    clean(s, s.len())
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
fn contains(s: &str, phrases: &[&str]) -> bool {
    let s = format!(" {s} ");
    phrases.iter().any(|p| s.contains(&format!(" {p} ")))
}
const COMMIT: &[&str] = &[
    "send",
    "post",
    "publish",
    "submit",
    "reply",
    "tweet",
    "buy",
    "purchase",
    "pay",
    "place order",
    "place your order",
    "order now",
    "checkout",
    "check out",
    "transfer",
    "delete",
    "remove",
    "erase",
    "discard",
    "empty trash",
    "empty bin",
    "move to trash",
    "move to bin",
    "uninstall",
    "sign out",
    "log out",
    "overwrite",
];
pub fn covers(question: &str, label: &str) -> bool {
    let q = words(question);
    let l = words(label.split('(').next().unwrap());
    contains(&l, COMMIT)
        && l.split_whitespace()
            .filter(|w| {
                !matches!(
                    *w,
                    "to" | "the" | "a" | "an" | "your" | "my" | "now" | "this" | "it"
                )
            })
            .all(|w| contains(&q, &[w]))
}
fn risky(e: &Element, s: &Screen) -> bool {
    if matches!(
        e.role.as_str(),
        "field" | "document" | "combo" | "text" | "window"
    ) {
        return false;
    }
    let label = words(&e.label);
    if ["cancel", "keep", "don t", "do not", "no", "back"]
        .iter()
        .any(|w| label == *w || label.starts_with(&format!("{w} ")))
    {
        return false;
    }
    if contains(&label, COMMIT) && (e.role != "link" || label.split_whitespace().count() <= 4) {
        return true;
    }
    if !matches!(
        label.split_whitespace().next(),
        Some(
            "ok" | "yes"
                | "agree"
                | "allow"
                | "confirm"
                | "continue"
                | "proceed"
                | "replace"
                | "accept"
        )
    ) && !label.starts_with("i understand")
    {
        return false;
    }
    let warning = |t: &str| {
        let t = words(t);
        contains(&t, COMMIT)
            || contains(
                &t,
                &[
                    "permanently",
                    "cannot be undone",
                    "can t be undone",
                    "can not be undone",
                    "will be lost",
                    "factory reset",
                    "replace it",
                    "replace the existing",
                ],
            )
    };
    if let Some(d) = &e.dialog {
        return warning(d);
    }
    warning(&s.title) || s.elements.iter().any(|e| warning(&e.label))
}
pub fn point(s: &Screen, t: Target) -> Result<(i32, i32)> {
    match t {
        Target::Id(id) => {
            let e = s
                .elements
                .iter()
                .find(|e| e.id == id)
                .context("missing element")?;
            ensure!(!e.disabled, "disabled element");
            let p = e.rect.center();
            ensure!(s.canvas.screen.contains(p), "element off monitor");
            Ok(p)
        }
        Target::Point(x, y) => s.canvas.physical(x, y).context("outside canvas"),
    }
}
pub fn element(s: &Screen, t: Target) -> Option<&Element> {
    match t {
        Target::Id(id) => s.elements.iter().find(|e| e.id == id),
        Target::Point(..) => {
            let p = point(s, t).ok()?;
            s.elements
                .iter()
                .filter(|e| e.rect.contains(p))
                .min_by_key(|e| i64::from(e.rect.2) * i64::from(e.rect.3))
        }
    }
}
pub fn web(url: &str) -> bool {
    !url.chars().any(|c| c.is_control() || c.is_whitespace())
        && reqwest::Url::parse(url).is_ok_and(|u| {
            matches!(u.scheme(), "http" | "https")
                && u.has_host()
                && u.username().is_empty()
                && u.password().is_none()
        })
}
pub fn check(s: &Screen, a: &Action) -> Result<()> {
    use Action::*;
    let app = s.app.to_lowercase();
    let chat = contains(
        &words(&app),
        &[
            "slack",
            "teams",
            "discord",
            "whatsapp",
            "telegram",
            "signal",
            "messenger",
            "wechat",
            "skype",
        ],
    );
    let terminal = matches!(
        app.as_str(),
        "cmd.exe"
            | "powershell.exe"
            | "pwsh.exe"
            | "windowsterminal.exe"
            | "regedit.exe"
            | "wsl.exe"
            | "bash.exe"
    );
    let guarded = "confirmation required (headless mode declines)";
    match a {
        Confirm(_) => anyhow::bail!("{guarded}"),
        Open(v) => ensure!(
            app_exe(v).is_some() || web(v),
            "{guarded}: application or URI"
        ),
        Click(t, ..) | Drag(_, t) | Set(t, _) => {
            let p = point(s, *t)?;
            ensure!(
                !s.elements.iter().any(|e| e.rect.contains(p)
                    && (risky(e, s)
                        || matches!(a, Drag(..))
                            && contains(&words(&e.label), &["trash", "recycle bin", "bin"]))),
                "{guarded}: risky target"
            );
            ensure!(element(s, *t).is_some(), "{guarded}: unclassified target");
        }
        Key(keys) => {
            for k in keys {
                let has = |x: &str| k.split('+').any(|v| v == x);
                if has("space") || has("backspace") || has("enter") {
                    ensure!(
                        !s.focused().is_some_and(|e| e.password),
                        "{guarded}: protected input"
                    );
                }
                if !has("ctrl") && !has("alt") && k.rsplit('+').next().is_some_and(|v| v.len() == 1)
                {
                    ensure!(
                        s.focused().is_some_and(Element::editable),
                        "{guarded}: unclassified input"
                    );
                }
                ensure!(
                    !(has("win")
                        || has("alt") && has("f4")
                        || has("ctrl")
                            && (has("enter")
                                || has("alt") && has("delete")
                                || has("shift") && has("esc"))
                        || has("delete")
                        || has("ctrl") && has("v")
                        || has("shift") && has("insert")
                        || has("alt") && has("space")
                        || has("alt")
                            && has("s")
                            && contains(&words(&app), &["mail", "outlook", "olk"])
                        || has("ctrl")
                            && has("shift")
                            && has("d")
                            && contains(&words(&app), &["mail", "outlook"])
                        || terminal),
                    "{guarded}: shortcut"
                );
                if has("enter") || has("space") {
                    ensure!(
                        !s.elements.iter().any(|e| (e.focused
                            || e.default_button
                            || (has("enter") || has("space")) && e.role == "button")
                            && risky(e, s)),
                        "{guarded}: risky button"
                    );
                    ensure!(!has("enter") || has("shift") || !chat, "{guarded}: send");
                }
            }
        }
        _ => (),
    }
    if let Type(v) | Set(_, v) = a {
        ensure!(
            !chat || !v.contains(['\n', '\r']),
            "{guarded}: multiline chat"
        );
        let field = if let Set(t, _) = a {
            element(s, *t)
        } else {
            s.focused()
        };
        ensure!(
            field.is_some_and(Element::editable) && !terminal,
            "{guarded}: password or unclassified input"
        );
        let lower = v.to_lowercase();
        ensure!(
            ![
                "sudo ",
                "rm -",
                "git push --force",
                "format ",
                "powershell",
                "cmd.exe",
                "diskpart",
                "reg delete",
                "shutdown "
            ]
            .iter()
            .any(|w| lower.contains(w))
                && !(lower.contains('|') && (lower.contains("curl") || lower.contains("wget"))),
            "{guarded}: destructive command"
        );
    }
    Ok(())
}

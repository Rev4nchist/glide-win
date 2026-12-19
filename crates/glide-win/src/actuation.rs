use super::{Windows, perception::*};
use anyhow::{Context, Result, bail, ensure};
use glide_core::{
    action_dsl::{Action, Target},
    agent_loop::Desktop,
    coords::Rect,
    instant::app_exe,
    observation::Screen,
    risk_gate::*,
};
use windows::{
    Win32::{
        Foundation::*,
        UI::{Input::KeyboardAndMouse::*, Shell::ShellExecuteW, WindowsAndMessaging::*},
    },
    core::HSTRING,
};

fn send(events: &[INPUT]) -> Result<()> {
    ensure!(
        unsafe { SendInput(events, size_of::<INPUT>() as i32) } as usize == events.len(),
        "SendInput incomplete (possible UIPI block)"
    );
    Ok(())
}
fn mouse(flags: MOUSE_EVENT_FLAGS, x: i32, y: i32, data: i32) -> INPUT {
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: x,
                dy: y,
                mouseData: data as u32,
                dwFlags: flags,
                ..Default::default()
            },
        },
    }
}
fn button(flags: MOUSE_EVENT_FLAGS) -> INPUT {
    mouse(flags, 0, 0, 0)
}
fn vk(key: &str) -> Result<VIRTUAL_KEY> {
    Ok(match key {
        "ctrl" => VK_CONTROL,
        "alt" => VK_MENU,
        "shift" => VK_SHIFT,
        "enter" => VK_RETURN,
        "esc" => VK_ESCAPE,
        "tab" => VK_TAB,
        "space" => VK_SPACE,
        "home" => VK_HOME,
        "end" => VK_END,
        "backspace" => VK_BACK,
        "delete" => VK_DELETE,
        "insert" => VK_INSERT,
        "up" => VK_UP,
        "down" => VK_DOWN,
        "left" => VK_LEFT,
        "right" => VK_RIGHT,
        "pageup" => VK_PRIOR,
        "pagedown" => VK_NEXT,
        "," => VK_OEM_COMMA,
        "." => VK_OEM_PERIOD,
        "/" => VK_OEM_2,
        "-" => VK_OEM_MINUS,
        "=" => VK_OEM_PLUS,
        "[" => VK_OEM_4,
        "]" => VK_OEM_6,
        s if s.len() == 1 && s.as_bytes()[0].is_ascii_alphanumeric() => {
            VIRTUAL_KEY(s.as_bytes()[0].to_ascii_uppercase() as u16)
        }
        s if s.starts_with('f') => VIRTUAL_KEY(VK_F1.0 + s[1..].parse::<u16>()? - 1),
        _ => bail!("unsupported key"),
    })
}
fn key(v: VIRTUAL_KEY, up: bool) -> INPUT {
    let mut flags = if up {
        KEYEVENTF_KEYUP
    } else {
        KEYBD_EVENT_FLAGS(0)
    };
    if matches!(
        v,
        VK_HOME
            | VK_END
            | VK_UP
            | VK_DOWN
            | VK_LEFT
            | VK_RIGHT
            | VK_PRIOR
            | VK_NEXT
            | VK_INSERT
            | VK_DELETE
    ) {
        flags |= KEYEVENTF_EXTENDEDKEY
    }
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: v,
                dwFlags: flags,
                ..Default::default()
            },
        },
    }
}
fn chord(keys: &[VIRTUAL_KEY], extra: &[INPUT]) -> Vec<INPUT> {
    keys.iter()
        .map(|v| key(*v, false))
        .chain(extra.iter().copied())
        .chain(keys.iter().rev().map(|v| key(*v, true)))
        .collect()
}
fn no_modifiers() -> Result<()> {
    for k in [VK_CONTROL, VK_SHIFT, VK_MENU, VK_LWIN, VK_RWIN] {
        ensure!(
            unsafe { GetAsyncKeyState(k.0 as i32) } >= 0,
            "release held modifiers"
        )
    }
    Ok(())
}
impl Windows {
    fn glide(&self, s: &Screen, t: Target) -> Result<()> {
        let (x, y) = point(s, t)?;
        let mut from = POINT::default();
        let desk = unsafe {
            GetCursorPos(&mut from)?;
            Rect(
                GetSystemMetrics(SM_XVIRTUALSCREEN),
                GetSystemMetrics(SM_YVIRTUALSCREEN),
                GetSystemMetrics(SM_CXVIRTUALSCREEN),
                GetSystemMetrics(SM_CYVIRTUALSCREEN),
            )
        };
        for i in 1..=12 {
            let u = i as f64 / 12.;
            let u = u * u * (3. - 2. * u);
            let pos = (
                from.x + ((x - from.x) as f64 * u).round() as i32,
                from.y + ((y - from.y) as f64 * u).round() as i32,
            );
            let (dx, dy) = desk.absolute(pos).context("outside virtual desktop")?;
            foreground(s)?;
            self.check_input()?;
            send(&[mouse(
                MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK,
                dx,
                dy,
                0,
            )])?;
            self.wait(4)?;
        }
        Ok(())
    }
    fn hit(&self, s: &Screen, t: Target) -> Result<()> {
        let (x, y) = point(s, t)?;
        let mut pt = POINT::default();
        unsafe {
            GetCursorPos(&mut pt)?;
            ensure!(
                (pt.x - x).abs() <= 1 && (pt.y - y).abs() <= 1,
                "pointer missed target"
            );
            let expected = element(s, t).context("unknown target")?;
            let el = self
                .reader
                .refs
                .get(&expected.id)
                .context("missing UIA element")?;
            let hit = self.reader.uia.ElementFromPoint(pt)?;
            ensure!(
                self.reader.uia.CompareElements(&hit, el)?.as_bool()
                    && el.CurrentIsEnabled()?.as_bool(),
                "target obscured or disabled"
            );
            if !expected.password {
                ensure!(el.CurrentName()? == expected.label, "target label changed")
            }
        }
        foreground(s)?;
        self.check_input()
    }
    fn verify_focus(&self, s: &Screen, id: u32) -> Result<()> {
        unsafe {
            let f = self.reader.uia.GetFocusedElement()?;
            let intended = self.reader.refs.get(&id).context("missing input")?;
            ensure!(
                self.reader.uia.CompareElements(&f, intended)?.as_bool()
                    && !f.CurrentIsPassword()?.as_bool()
                    && matches!(
                        role(f.CurrentControlType()?),
                        "field" | "combo" | "document"
                    ),
                "focus mismatch or protected field"
            )
        }
        foreground(s)?;
        self.check_input()
    }
    fn write_field(&self, s: &Screen, id: u32, text: &str, replace: bool) -> Result<()> {
        ensure!(
            text.len() <= 8192
                && !text
                    .chars()
                    .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t')),
            "invalid input text"
        );
        let mut inputs = vec![];
        if replace {
            // Classic EDIT controls without a host accelerator ignore Ctrl+A.
            let field = self.reader.refs.get(&id).context("missing edit control")?;
            if unsafe { field.CurrentClassName()? }
                .to_string()
                .eq_ignore_ascii_case("Edit")
            {
                inputs.extend(chord(&[VK_CONTROL, VK_HOME], &[]));
                inputs.extend(chord(&[VK_CONTROL, VK_SHIFT, VK_END], &[]));
            } else {
                inputs.extend(chord(&[VK_CONTROL, VIRTUAL_KEY(65)], &[]));
            }
            if text.is_empty() {
                inputs.extend(chord(&[VK_BACK], &[]))
            }
        }
        for unit in text.encode_utf16() {
            for flags in [KEYEVENTF_UNICODE, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP] {
                inputs.push(INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wScan: unit,
                            dwFlags: flags,
                            ..Default::default()
                        },
                    },
                })
            }
        }
        self.verify_focus(s, id)?;
        no_modifiers()?;
        send(&inputs)
    }
    pub(super) fn act(&mut self, s: &Screen, a: &Action) -> Result<()> {
        use Action::*;
        foreground(s)?;
        self.check_input()?;
        no_modifiers()?;
        let fresh = self.reader.read()?;
        ensure!(s.unchanged(&fresh), "screen changed while planning");
        check(&fresh, a)?;
        self.check_input()?;
        match a {
            Open(v) => {
                let target = app_exe(v).unwrap_or(v);
                let result = unsafe {
                    ShellExecuteW(
                        None,
                        None,
                        &HSTRING::from(target),
                        None,
                        None,
                        SW_SHOWNORMAL,
                    )
                };
                ensure!(result.0 as isize > 32, "launch failed")
            }
            Move(t) => self.glide(s, *t)?,
            Click(t, b, n, mods) => {
                self.glide(s, *t)?;
                self.hit(s, *t)?;
                let (down, up) = match b.as_str() {
                    "right" => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP),
                    "middle" => (MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP),
                    _ => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP),
                };
                let keys = mods.iter().map(|m| vk(m)).collect::<Result<Vec<_>>>()?;
                send(&chord(
                    &keys,
                    &[button(down), button(up)].repeat(*n as usize),
                ))?
            }
            Drag(a, b) => {
                self.glide(s, *a)?;
                self.hit(s, *a)?;
                send(&[button(MOUSEEVENTF_LEFTDOWN)])?;
                let moved = self.glide(s, *b);
                send(&[button(MOUSEEVENTF_LEFTUP)])?;
                moved?
            }
            Scroll(t, x, y) => {
                if let Some(t) = t {
                    self.glide(s, *t)?;
                    self.hit(s, *t)?
                }
                if *x != 0 {
                    send(&[mouse(MOUSEEVENTF_HWHEEL, 0, 0, x * 120)])?
                }
                if *y != 0 {
                    send(&[mouse(MOUSEEVENTF_WHEEL, 0, 0, -y * 120)])?
                }
            }
            Key(keys) => {
                ensure!(keys.len() == 1, "send one chord at a time");
                let keys = keys[0].split('+').map(vk).collect::<Result<Vec<_>>>()?;
                foreground(s)?;
                self.check_input()?;
                send(&chord(&keys, &[]))?
            }
            Type(v) => self.write_field(s, s.focused().context("no focus")?.id, v, false)?,
            Set(t, v) => {
                let id = element(s, *t).context("unknown field")?.id;
                self.glide(s, *t)?;
                self.hit(s, *t)?;
                send(&[button(MOUSEEVENTF_LEFTDOWN), button(MOUSEEVENTF_LEFTUP)])?;
                self.wait(60)?;
                self.write_field(s, id, v, true)?
            }
            _ => bail!("unsupported desktop action"),
        }
        Ok(())
    }
}

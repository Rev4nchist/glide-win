#![cfg(windows)]
use anyhow::{Context, Result, ensure};
use glide_core::{
    action_dsl::{Action, Target},
    agent_loop::Desktop,
};
use windows::{
    Win32::{
        Foundation::*,
        UI::{HiDpi::*, WindowsAndMessaging::*},
    },
    core::w,
};

/// Display a disposable Win32 form. Run only on an idle interactive desktop.
/// Do not proceed unless the foreground HWND belongs to this very test.
#[test]
#[ignore = "moves the mouse and types into a temporary test form"]
fn native_input() -> Result<()> {
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let mut cursor = POINT::default();
        GetCursorPos(&mut cursor)?;
        let form = CreateWindowExW(
            Default::default(),
            w!("STATIC"),
            w!("Glide input test"),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            120,
            120,
            480,
            300,
            None,
            None,
            None,
            None,
        )?;
        let edit = CreateWindowExW(
            Default::default(),
            w!("EDIT"),
            w!("old"),
            WS_CHILD | WS_VISIBLE | WS_BORDER,
            20,
            25,
            360,
            34,
            Some(form),
            None,
            None,
            None,
        )?;
        let _secret = CreateWindowExW(
            Default::default(),
            w!("EDIT"),
            w!("test-secret"),
            WS_CHILD | WS_VISIBLE | WS_BORDER | WINDOW_STYLE(ES_PASSWORD as u32),
            20,
            78,
            360,
            34,
            Some(form),
            None,
            None,
            None,
        )?;
        for (i, label) in [w!("First"), w!("Second"), w!("Third")]
            .into_iter()
            .enumerate()
        {
            CreateWindowExW(
                Default::default(),
                w!("BUTTON"),
                label,
                WS_CHILD | WS_VISIBLE | WS_TABSTOP,
                20 + 140 * i as i32,
                160,
                120,
                38,
                Some(form),
                None,
                None,
                None,
            )?;
        }
        let _ = SetForegroundWindow(form);
        let expected = form.0 as isize;
        let job = std::thread::spawn(move || {
            glide_win::worker(true, 1280, move |d| {
                d.wait(200)?;
                let test = (|| -> Result<()> {
                    let mut s = d.observe()?;
                    ensure!(
                        s.window == expected && s.pid == std::process::id(),
                        "test form not foreground"
                    );
                    ensure!(
                        !s.full().contains("test-secret") && s.elements.iter().any(|e| e.password),
                        "password redaction"
                    );
                    for label in ["First", "Third", "Second", "First", "Second", "Third"] {
                        let e = s
                            .elements
                            .iter()
                            .find(|e| e.label == label)
                            .context("missing button")?;
                        let id = e.id;
                        d.execute(&s, &Action::Click(Target::Id(id), "left".into(), 1, vec![]))?;
                        d.wait(60)?;
                        s = d.observe()?;
                        ensure!(
                            s.window == expected
                                && s.pid == std::process::id()
                                && s.focused().is_some_and(|e| e.label == label),
                            "click did not focus {label}"
                        );
                    }
                    let field = s
                        .elements
                        .iter()
                        .find(|e| e.role == "field" && !e.password)
                        .context("no public edit control")?;
                    d.execute(&s, &Action::Set(Target::Id(field.id), "Glide ✓".into()))?;
                    d.wait(100)?;
                    Ok(())
                })();
                if d.check_input().is_ok() && GetForegroundWindow().0 as isize == expected {
                    let _ = SetCursorPos(cursor.x, cursor.y);
                }
                test
            })
        });
        let mut msg = MSG::default();
        while !job.is_finished() {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        let mut text = [0; 100];
        let n = GetWindowTextW(edit, &mut text);
        let _ = DestroyWindow(form);
        job.join().unwrap()?;
        ensure!(
            String::from_utf16_lossy(&text[..n as usize]) == "Glide ✓",
            "text replacement failed, got {:?}",
            String::from_utf16_lossy(&text[..n as usize])
        );
        Ok(())
    }
}

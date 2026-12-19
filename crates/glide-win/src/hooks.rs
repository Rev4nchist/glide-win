use anyhow::{Result, ensure};
use std::{
    sync::{
        atomic::{AtomicU32, Ordering::SeqCst},
        mpsc,
    },
    thread,
};
use windows::Win32::{
    Foundation::*,
    System::{LibraryLoader::GetModuleHandleW, Threading::GetCurrentThreadId},
    UI::WindowsAndMessaging::*,
};
static STATUS: AtomicU32 = AtomicU32::new(0);
static ESC: AtomicU32 = AtomicU32::new(0);
unsafe extern "system" fn keyboard(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if code == HC_ACTION as i32 && matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN) {
            let k = &*(l.0 as *const KBDLLHOOKSTRUCT);
            if !k.flags.contains(LLKHF_INJECTED) {
                STATUS.fetch_max(1, SeqCst);
                if k.vkCode == 27 {
                    let prev = ESC.swap(k.time, SeqCst);
                    if prev != 0 && k.time.wrapping_sub(prev) <= 1000 {
                        STATUS.store(2, SeqCst)
                    }
                }
            }
        }
        CallNextHookEx(None, code, w, l)
    }
}
unsafe extern "system" fn mouse(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if code == HC_ACTION as i32 && (*(l.0 as *const MSLLHOOKSTRUCT)).flags & LLMHF_INJECTED == 0
        {
            STATUS.fetch_max(1, SeqCst);
        }
        CallNextHookEx(None, code, w, l)
    }
}
pub struct Guard(u32, Option<thread::JoinHandle<Result<()>>>);
impl Guard {
    pub fn start() -> Result<Self> {
        let (tx, rx) = mpsc::channel();
        STATUS.store(0, SeqCst);
        ESC.store(0, SeqCst);
        let h = thread::spawn(move || unsafe {
            let module = GetModuleHandleW(None)?;
            let mut msg = MSG::default();
            let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE);
            let kb = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard), Some(module.into()), 0)?;
            let ms = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), Some(module.into()), 0)?;
            tx.send(GetCurrentThreadId())?;
            while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            STATUS.store(2, SeqCst);
            UnhookWindowsHookEx(kb)?;
            UnhookWindowsHookEx(ms)?;
            Ok(())
        });
        let id = rx
            .recv()
            .map_err(|_| anyhow::anyhow!("cannot install input hooks"))?;
        Ok(Self(id, Some(h)))
    }
    pub fn check(&self) -> Result<()> {
        let value = STATUS.load(SeqCst);
        ensure!(value != 2, "stopped by double Escape");
        ensure!(value == 0, "user took over, task stopped");
        Ok(())
    }
}
impl Drop for Guard {
    fn drop(&mut self) {
        unsafe {
            let _ = PostThreadMessageW(self.0, WM_QUIT, WPARAM(0), LPARAM(0));
        }
        if let Some(h) = self.1.take() {
            let _ = h.join();
        }
    }
}

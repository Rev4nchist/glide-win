#![cfg(windows)]
mod actuation;
mod capture;
mod hooks;
mod perception;
use anyhow::{Context, Result};
use glide_core::{action_dsl::Action, agent_loop::Desktop, observation::Screen};
use perception::Reader;
use windows::Win32::{System::Com::*, UI::HiDpi::*};

pub struct Windows {
    reader: Reader,
    capture: Option<capture::Capture>,
    guard: Option<hooks::Guard>,
}
struct Com;
impl Drop for Com {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}
/// All UIA references are born and dropped on this MTA thread.
pub fn worker<T: Send + 'static>(
    live: bool,
    edge: i32,
    job: impl FnOnce(&mut Windows) -> Result<T> + Send + 'static,
) -> Result<T> {
    std::thread::Builder::new()
        .name("Glide UIA".into())
        .spawn(move || {
            unsafe {
                SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
                CoInitializeEx(None, COINIT_MULTITHREADED).ok()?
            }
            let _com = Com;
            let mut desktop = Windows {
                reader: Reader::new(edge)?,
                capture: None,
                guard: if live {
                    Some(hooks::Guard::start()?)
                } else {
                    None
                },
            };
            job(&mut desktop)
        })?
        .join()
        .ok()
        .context("UIA worker panicked")?
}
impl Desktop for Windows {
    fn observe(&mut self) -> Result<Screen> {
        self.reader.read()
    }
    fn execute(&mut self, s: &Screen, a: &Action) -> Result<()> {
        self.guard.as_ref().context("read-only")?;
        self.act(s, a)
    }
    fn capture(&mut self, s: &Screen) -> Result<Vec<u8>> {
        perception::foreground(s)?;
        let bytes = capture::Capture::jpeg(&mut self.capture, s.canvas)?;
        perception::foreground(s)?;
        Ok(bytes)
    }
    fn check_input(&self) -> Result<()> {
        if let Some(g) = &self.guard {
            g.check()?
        }
        Ok(())
    }
}

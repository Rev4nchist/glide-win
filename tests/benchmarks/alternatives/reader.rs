//! UIA probe for the synthetic window only.
#[path = "shared/exercise.rs"]
mod exercise;
use freefall_client_core::privacy::TargetBinding;
use freefall_windows::win::{self, ax::WinAx, probe};

use windows::Win32::UI::WindowsAndMessaging::*;
fn main() -> Result<(), String> {
    let args = std::env::args().collect::<Vec<_>>();
    let pid: u32 = args[1].parse().unwrap();
    let hwnd = probe::hwnd(args[2].parse().unwrap());
    let token = &args[3];
    assert!(token.len() == 16 && token.chars().all(|c| c.is_ascii_hexdigit()));
    win::init()?;
    let verify = || {
        assert_eq!(probe::pid_of(hwnd), pid);
        let mut buf = [0; 256];
        let n = unsafe { GetWindowTextW(hwnd, &mut buf) };
        assert!(
            String::from_utf16_lossy(&buf[..n as usize])
                .starts_with(&format!("Glide Lab {token} "))
        );
    };
    verify();
    let target = TargetBinding {
        pid,
        start_time: probe::start_time(pid).ok_or("test process ended")?,
    };
    let frame = unsafe {
        [
            GetSystemMetrics(SM_CXSCREEN) as u32,
            GetSystemMetrics(SM_CYSCREEN) as u32,
        ]
    };
    let mut ax = WinAx::new(true)?;
    exercise::exercise(&mut ax, target, token, frame, verify)
}

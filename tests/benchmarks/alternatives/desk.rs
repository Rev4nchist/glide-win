//! Isolated Jump Master browser test. The runner owns a new disposable browser.
#[path = "shared/exercise.rs"]
mod exercise;
use freefall_windows::desk::{self, Browser};
use std::{
    io::{self, Read},
    thread::sleep,
    time::Duration,
};

fn main() -> Result<(), String> {
    let mut raw = String::new();
    io::stdin()
        .read_to_string(&mut raw)
        .map_err(|_| "cannot read test parameters")?;
    let mut lines = raw.lines();
    let endpoint = lines.next().ok_or("missing target")?;
    let pid: u32 = lines
        .next()
        .ok_or("missing PID")?
        .parse()
        .map_err(|_| "invalid PID")?;
    let token = lines.next().ok_or("missing marker")?;
    assert!(token.len() == 16 && token.chars().all(|c| c.is_ascii_hexdigit()));
    let (mut b, owner) = desk::backends(endpoint)?;
    assert_eq!(owner.pid, pid);
    let mut view = Browser::connect(endpoint)?;
    let prefix = format!("Glide Lab {token} ");
    let mut verify = || {
        let doc = view.eval("location.protocol === 'file:' && document.title")?;
        let state = doc
            .as_str()
            .and_then(|t| t.strip_prefix(&prefix))
            .ok_or("not the test document")?;
        if state.len() != 4 || !state.bytes().all(|c| b"Yv-".contains(&c)) {
            return Err(String::from("invalid test state"));
        }
        Ok(state.to_string())
    };
    for _ in 0..30 {
        if verify().is_ok() {
            break;
        }
        sleep(Duration::from_millis(100));
    }
    verify()?;
    exercise::exercise(b.ax.as_mut(), owner, token, desk::VIEW, || {
        verify().expect("test page changed");
    })?;
    sleep(Duration::from_millis(450));
    println!("page_confirmation={}", verify()?);
    Ok(())
}

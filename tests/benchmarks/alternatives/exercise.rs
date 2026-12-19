//! Test fixture only. Exercise the selected client's real WinAx and element_table layers.
use freefall_client_core::{
    backend::{Accessibility, AxAction},
    privacy::{TargetBinding, element_table},
};
use std::{thread::sleep, time::Duration};

pub fn exercise(
    ax: &mut dyn Accessibility,
    target: TargetBinding,
    token: &str,
    frame: [u32; 2],
    mut verify: impl FnMut(),
) -> Result<(), String> {
    let region = [0., 0., frame[0] as f64, frame[1] as f64];
    for key in ["query", "chat", "block", "preview"] {
        verify();
        let mut results = vec![];
        let name = format!("Lab {token} {key}");
        for _ in 0..6 {
            let roots = ax.tree(target, region, frame)?;
            let (items, _) = element_table(&roots, target, frame);
            if items
                .iter()
                .any(|i| i.value.as_deref() == Some("fake-password-marker"))
            {
                return Err("password marker in table".into());
            }
            if key == "query" {
                let page = items.iter().any(|e| {
                    e.role == "link" && e.title.as_deref() == Some(&format!("Lab {token} doc"))
                });
                let send = items
                    .iter()
                    .any(|e| e.title.as_deref() == Some("Send") && e.role == "button");
                if page || send {
                    println!("link={page} send={send}");
                }
            }
            results = items
                .into_iter()
                .filter(|i| i.title.as_deref() == Some(&name) || i.label.as_deref() == Some(&name))
                .collect();
            if !results.is_empty() {
                break;
            }
            sleep(Duration::from_millis(200));
        }
        if results.len() != 1 {
            println!("{key} matches={}", results.len());
            continue;
        }
        let el = &results[0];
        let action = match (key, el.role.as_str()) {
            ("preview", "button") => AxAction::Press,
            ("query" | "chat" | "block", "field" | "combobox") => AxAction::Insert("sample".into()),
            _ => {
                println!("{key} role={} skipped", el.role);
                continue;
            }
        };
        verify();
        let status = ax.act(target, el, &action);
        println!(
            "{} role={} result={}",
            key,
            el.role,
            status.as_deref().unwrap_or("refused")
        );
        sleep(Duration::from_millis(180));
    }
    Ok(())
}

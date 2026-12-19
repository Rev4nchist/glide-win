use super::{Options, metrics};
use anyhow::Result;
use glide_core::{
    coords::{Canvas, Rect},
    observation::{Element, Memory, Screen, message},
    providers::{Model, Session},
};
use image::{Rgb, RgbImage, codecs::jpeg::JpegEncoder, imageops::crop_imm};
use serde_json::Value;

fn mail(data: &Value, step: usize) -> Screen {
    let compose = (3..=5).contains(&step);
    let mut s = Screen {
        app: "Mail".into(),
        title: if compose {
            "Re: Lunch on Friday"
        } else {
            "Inbox – 42 messages"
        }
        .into(),
        pid: 501,
        canvas: Canvas::fit(Rect(0, 0, 1512, 982), 1280),
        time: format!("12:00:{:02}", [0, 4, 8, 12, 16, 19, 23][step]),
        ..Default::default()
    };
    let mut add = |id, role: &str, name: &str, x, y, w, h| {
        s.elements.push(Element {
            id,
            role: role.into(),
            label: name.into(),
            rect: Rect(x, y, w, h),
            ..Default::default()
        })
    };
    let group = |k: &str| {
        data[k]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .enumerate()
            .map(|(i, n)| (i as i32, n))
    };
    for (i, n) in group("names") {
        add(1 + i as u32, "menu", n, 40 + i * 60, 0, 50, 24)
    }
    if compose {
        add(70, "button", "Send", 200, 84, 40, 28);
        for (i, n) in group("tools") {
            add(71 + i as u32, "button", n, 480 + i * 56, 84, 44, 28)
        }
        for (i, n) in ["To:", "Cc:", "Subject:"].iter().enumerate() {
            add(77 + i as u32, "field", n, 240, 130 + i as i32 * 28, 900, 22)
        }
        for (i, n) in group("fonts") {
            add(80 + i as u32, "button", n, 200 + i * 50, 220, 40, 22)
        }
        add(90, "field", "Message body", 200, 260, 1060, 360);
        for i in 0..6 {
            add(
                91 + i as u32,
                "text",
                &format!(
                    "On Mon, Dana Whitfield wrote: quoted line {} {}",
                    i + 1,
                    "lorem ".repeat(4)
                ),
                220,
                650 + i * 22,
                700,
                18,
            )
        }
        for e in &mut s.elements {
            match e.id {
                70 => e.disabled = step == 3,
                77 => e.value = Some("Dana Whitfield".into()),
                79 => e.value = Some("Re: Lunch on Friday?".into()),
                90 if step > 3 => {
                    e.focused = true;
                    e.value = Some("Hi Dana, I'll be there!".into())
                }
                _ => (),
            }
        }
    } else {
        let sel = usize::from(step == 0);
        let scroll = if step >= 2 { 4 } else { 0 };
        for (i, n) in group("toolbar") {
            add(10 + i as u32, "button", n, 440 + i * 52, 84, 40, 28)
        }
        add(19, "field", "Search", 1040, 86, 220, 24);
        for (i, n) in group("mailboxes") {
            add(20 + i as u32, "row", n, 188, 140 + i * 24, 180, 22)
        }
        let name = |k: &str, i: usize| data[k][i].as_str().unwrap();
        for row in 0..24 {
            let i = row + scroll;
            add(
                31 + i as u32,
                "row",
                &format!(
                    "{}, {}, {}:{}",
                    name("senders", i),
                    name("subjects", i),
                    9 + i % 12,
                    10 + i % 50
                ),
                380,
                130 + row as i32 * 28,
                340,
                26,
            )
        }
        add(60, "heading", name("subjects", sel), 740, 140, 500, 26);
        add(
            61,
            "text",
            &format!("From: {}", name("senders", sel)),
            740,
            170,
            300,
            18,
        );
        for i in 0..10 {
            add(
                100 + i as u32,
                "text",
                &format!(
                    "Message {sel} paragraph {}: {}",
                    i + 1,
                    "lorem ipsum ".repeat(3 + i % 3)
                ),
                740,
                210 + i as i32 * 22,
                500,
                18,
            )
        }
        add(110, "link", "View in browser", 740, 450, 120, 18);
        for e in &mut s.elements {
            e.selected = e.id == 20 || e.id == 31 + sel as u32
        }
    }
    s
}
fn synthetic(opt: &Options, s: &Screen) -> Result<()> {
    let c = s.canvas;
    let (x, y) = c.project((180, 70));
    let (r, b) = c.project((1280, 830));
    let mut display = RgbImage::from_fn(c.width as u32, c.height as u32, |i, j| {
        let (i, j) = (i as i32, j as i32);
        Rgb(if i < x || i >= r || j < y || j >= b {
            [25, (50 + j / 6) as u8, (80 + i / 10) as u8]
        } else if j < y + 46 {
            [225, 228, 234]
        } else if i < x + 160 {
            [239, 242, 249]
        } else {
            [255; 3]
        })
    });
    for e in &s.elements {
        let (x, y) = c.project((e.rect.0, e.rect.1));
        let w = (e.rect.2 as usize * 4 / 5).min(e.label.len() * 5);
        for (i, v) in e.label.bytes().cycle().enumerate().take(w) {
            for j in 0..7 {
                if v & (1 << j) != 0 {
                    display.put_pixel(x as u32 + i as u32, y as u32 + 6 + j, Rgb([58, 65, 81]))
                }
            }
        }
    }
    let window = crop_imm(&display, x as u32, y as u32, (r - x) as u32, (b - y) as u32).to_image();
    for q in [45, 55, 65] {
        for (label, img) in [("display", &display), ("window", &window)] {
            let mut bytes = vec![];
            JpegEncoder::new_with_quality(&mut bytes, q).encode_image(img)?;
            println!(
                "synthetic {label} {}x{} quality {q}  {} JPEG bytes  ~{} image tokens",
                img.width(),
                img.height(),
                bytes.len(),
                img.width() * img.height() / 750
            );
            if q == 55 && label == "window" {
                if let Some(p) = &opt.frames_image {
                    std::fs::write(p, bytes)?
                }
            }
        }
    }
    Ok(())
}
fn frames(opt: &Options) -> Result<[Vec<String>; 2]> {
    let data: Value = serde_json::from_str(include_str!("../../../tests/benchmarks/mail.json"))?;
    let mut memory = Memory::default();
    let mut lists = [vec![], vec![]];
    let mut total = [0, 0];
    println!(
        "Glide frame bench | canned Mail task | 7 steps\nstep screen                         elements  full chars  change-list chars"
    );
    for i in 0..7 {
        let s = mail(&data, i);
        let task = (i == 0).then_some("reply to Dana's lunch email and say I'll be there");
        let a = message(&s.full(), task);
        let b = message(&memory.render(&s, false), task);
        let counts = [a.chars().count(), b.chars().count()];
        total[0] += counts[0];
        total[1] += counts[1];
        println!(
            "{:>4} {:30} {:>8} {:>11} {:>18}",
            i + 1,
            data["labels"][i].as_str().unwrap(),
            s.elements.len(),
            counts[0],
            counts[1]
        );
        lists[0].push(a);
        lists[1].push(b)
    }
    println!(
        "total {:>50} {:>18}  {:.1}% saved",
        total[0],
        total[1],
        100. * (1. - total[1] as f64 / total[0] as f64)
    );
    synthetic(opt, &mail(&data, 0))?;
    Ok(lists)
}
pub fn run(opt: &Options, models: &str) -> Result<()> {
    let lists = if opt.frames {
        frames(opt)?.into_iter().collect::<Vec<_>>()
    } else {
        vec![
            [
                "search the web for the weather in Paris",
                "open Wikipedia",
                "open a new tab",
            ]
            .iter()
            .map(|t| {
                message(
                    include_str!("../../../tests/benchmarks/browser.txt"),
                    Some(t),
                )
            })
            .collect(),
        ]
    };
    if opt.offline {
        return Ok(());
    }
    let mut failed = false;
    for id in models.split(',').map(str::trim) {
        for round in 0..opt.rounds {
            for k in 0..lists.len() {
                let i = (k + round as usize) % lists.len();
                println!("{id} round {} {}", round + 1, ["full", "change lists"][i]);
                let mut session = Session::new(id, opt.base_url.as_deref())?;
                for (n, text) in lists[i].iter().enumerate() {
                    match session.turn(text, None, &mut |_| Ok(())) {
                        Ok(m) => {
                            metrics(n + 1, &m);
                            if opt.verbose {
                                println!("{:?}", m.text)
                            }
                        }
                        Err(e) => {
                            eprintln!("{id}: {e:#}");
                            failed = true;
                            break;
                        }
                    }
                }
            }
        }
    }
    anyhow::ensure!(!failed, "benchmark failures");
    Ok(())
}

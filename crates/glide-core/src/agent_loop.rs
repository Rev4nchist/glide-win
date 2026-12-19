use crate::{
    action_dsl::{Action, Target},
    instant,
    observation::{Memory, Screen, message},
    providers::{Metrics, Model},
    risk_gate,
};
use anyhow::{Result, bail, ensure};
use std::time::{Duration, Instant};
pub trait Desktop {
    fn observe(&mut self) -> Result<Screen>;
    fn execute(&mut self, s: &Screen, a: &Action) -> Result<()>;
    fn capture(&mut self, s: &Screen) -> Result<Vec<u8>>;
    fn check_input(&self) -> Result<()> {
        Ok(())
    }
    fn wait(&self, ms: u64) -> Result<()> {
        let mut left = ms;
        while left > 0 {
            self.check_input()?;
            std::thread::sleep(Duration::from_millis(left.min(25)));
            left = left.saturating_sub(25)
        }
        self.check_input()
    }
}
fn settle(d: &mut impl Desktop, before: &Screen, verify: bool, open: bool) -> Result<Screen> {
    let start = Instant::now();
    let limit = if open { 1500 } else { 1000 };
    let mut previous = None;
    let mut delay = 120;
    let mut spent = 0;
    for backoff in [150, 250, 500].into_iter().chain(std::iter::repeat(500)) {
        d.wait(delay)?;
        spent += delay;
        let s = d.observe()?;
        let elapsed = spent.max(start.elapsed().as_millis() as u64);
        if !verify || elapsed >= limit || previous.as_ref().is_some_and(|p| s.unchanged(p)) {
            return Ok(s);
        }
        delay = if s.unchanged(before) { backoff } else { 100 }.min(limit - elapsed);
        if !s.unchanged(before) {
            previous = Some(s)
        } else {
            previous = None
        }
    }
    unreachable!()
}
fn app_matches(name: &str, s: &Screen) -> bool {
    if risk_gate::web(name) {
        return true;
    }
    let got = s.app.to_lowercase();
    instant::app_exe(name).is_some_and(|exe| {
        got.eq_ignore_ascii_case(exe) || exe == "calc.exe" && got.starts_with("calculator")
    })
}
pub fn run(
    d: &mut impl Desktop,
    m: &mut impl Model,
    task: &str,
    limit: usize,
    images: bool,
    report: &mut impl FnMut(usize, &Metrics),
) -> Result<()> {
    use Action::*;
    let mut s = d.observe()?;
    let mut memory = Memory::default();
    let mut feedback = String::new();
    let mut refused = false;
    let mut repeated = 0;
    let mut previous = vec![];
    let mut shot = false;
    for turn in 1..=limit {
        d.check_input()?;
        let instant = instant::command(task, &s.app).filter(|_| turn == 1);
        if instant.is_none() && images && (shot || s.elements.len() < 5) {
            s.jpeg = Some(d.capture(&s)?)
        }
        shot = false;
        let prompt = message(
            &memory.render(&s, !feedback.is_empty() || turn % 9 == 1),
            (turn == 1).then_some(task),
        ) + &feedback;
        feedback.clear();
        let (mut done, mut verify, mut opened, mut stopped) = (false, false, None, false);
        let mut actions = vec![];
        let mut current = s.clone();
        let mut handle = |a: Action| -> Result<()> {
            d.check_input()?;
            if done || stopped {
                return Ok(());
            }
            if opened.is_some() && !matches!(a, Done | Look(_) | Say(_) | Prose(_)) {
                stopped = true;
                return Ok(());
            }
            ensure!(actions.len() < 32, "batch too large");
            actions.push(a.clone());
            match a {
                Done => done = true,
                Say(t) | Prose(t) => println!("{}", crate::observation::clean(&t, 4000)),
                Look(v) => {
                    shot = v;
                    stopped = true
                }
                Wait(ms) => d.wait(ms)?,
                Draw(..) | Clear => bail!("drawing needs the overlay"),
                _ => {
                    let mut batch = vec![a.clone()];
                    if let Key(ks) = a {
                        batch = ks.into_iter().map(|k| Key(vec![k])).collect()
                    }
                    for action in batch {
                        risk_gate::check(&current, &action)?;
                        if matches!(
                            action,
                            Click(..) | Move(..) | Drag(..) | Set(..) | Scroll(Some(_), ..)
                        ) {
                            ensure!(
                                s.same_window(&current),
                                "window changed, refusing stale target"
                            );
                            for t in match &action {
                                Click(t, ..) | Move(t) | Set(t, _) | Scroll(Some(t), ..) => {
                                    vec![*t]
                                }
                                Drag(a, b) => vec![*a, *b],
                                _ => vec![],
                            } {
                                let old = risk_gate::element(&s, t);
                                let now = risk_gate::element(&current, t);
                                ensure!(
                                    old.map(|e| (&e.label, &e.role, e.rect))
                                        == now.map(|e| (&e.label, &e.role, e.rect)),
                                    "element changed"
                                );
                            }
                        }
                        d.execute(&current, &action)?;
                        match action {
                            Open(name) => {
                                verify = true;
                                opened = Some(name)
                            }
                            Click(Target::Id(_), ..) => verify = true,
                            Key(ref ks) if ks[0].ends_with("enter") => verify = true,
                            _ => (),
                        }
                        if opened.is_none() {
                            current = d.observe()?;
                        }
                    }
                }
            }
            Ok(())
        };
        let fast_path = instant.is_some();
        if let Some(a) = instant {
            handle(a)?;
            handle(Done)?;
        } else {
            let stats = m.turn(&prompt, s.jpeg.as_deref(), &mut handle)?;
            report(turn, &stats)
        }
        d.check_input()?;
        if done && !verify {
            return Ok(());
        }
        let next = settle(d, &s, verify, opened.is_some() || done)?;
        let same = s.unchanged(&next);
        if done {
            if (same && s.elements.len() >= 5)
                || opened
                    .as_deref()
                    .is_some_and(|name| !app_matches(name, &next))
            {
                ensure!(
                    !refused && !fast_path,
                    "uncertain whether the last step worked"
                );
                refused = true;
                feedback = "\nCould not verify done. Inspect the screen before continuing.".into()
            } else {
                return Ok(());
            }
        } else if same {
            repeated = if previous == actions { repeated + 1 } else { 1 };
            ensure!(repeated < 3, "three identical batches made no progress");
            feedback = "\nScreen unchanged. Do not repeat an ineffective action.".into()
        } else {
            repeated = 0
        }
        previous = actions;
        s = next;
    }
    bail!("step limit reached")
}

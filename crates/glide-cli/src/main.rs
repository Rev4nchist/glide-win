mod bench;
use anyhow::Result;
use clap::{ArgGroup, Parser};
use glide_core::providers::{Metrics, Session};
#[derive(Parser)]
#[command(version,about="Glide for Windows • headless diagnostics and desktop automation",
group(ArgGroup::new("mode").required(true).args(["bench","dump_screen","dry_run","run_task","list_models"])))]
struct Options {
    /// Benchmark canned screens. Accepts comma-separated models.
    #[arg(long,num_args=0..=1,default_missing_value="")]
    bench: Option<String>,
    #[arg(long, requires = "bench")]
    frames: bool,
    /// Never contacts a provider or reads the desktop.
    #[arg(long, requires = "frames")]
    offline: bool,
    #[arg(long, requires = "frames")]
    frames_image: Option<std::path::PathBuf>,
    #[arg(long,default_value_t=1,value_parser=clap::value_parser!(u32).range(1..=1000))]
    rounds: u32,
    #[arg(long)]
    verbose: bool,
    /// Print foreground UIA text. Can contain private data.
    #[arg(long)]
    dump_screen: bool,
    /// Time to switch to the target window before observation and takeover hooks.
    #[arg(long,default_value_t=0,value_parser=clap::value_parser!(u64).range(0..=60000))]
    delay_ms: u64,
    /// Send a live observation to the model without executing any commands.
    #[arg(long,num_args=0..=1,default_missing_value="What's on my screen?")]
    dry_run: Option<String>,
    /// Control the desktop. All confirmations are declined.
    #[arg(long)]
    run_task: Option<String>,
    #[arg(long,num_args=0..=1,default_missing_value="")]
    list_models: Option<String>,
    #[arg(long)]
    model: Option<String>,
    /// Overrides destination including for the provider's environment key.
    #[arg(long)]
    base_url: Option<String>,
    /// Allow full foreground monitor JPEGs on sparse screens and explicit look requests.
    #[arg(long,conflicts_with_all=["bench","list_models"])]
    images: bool,
    #[arg(long,default_value_t=1280,value_parser=clap::value_parser!(i32).range(320..=4096))]
    edge: i32,
    #[arg(long,default_value_t=20,value_parser=clap::value_parser!(u32).range(1..=100))]
    steps: u32,
}
fn metrics(n: usize, m: &Metrics) {
    let ms = |v: Option<u128>| v.map(|v| format!("{v}ms")).unwrap_or("-".into());
    println!(
        "turn {n}  first token {}  first command {}  total {}ms  input {}  output {}",
        ms(m.first_token),
        ms(m.first_command),
        m.total,
        m.input.map_or("-".into(), |n| n.to_string()),
        m.output.map_or("-".into(), |n| n.to_string())
    )
}
fn main() -> Result<()> {
    let opt = Options::parse();
    let model = opt
        .model
        .clone()
        .or_else(|| std::env::var("GLIDE_MODEL").ok())
        .unwrap_or("ollama".into());
    let selected = |s: &String| {
        if s.is_empty() {
            model.clone()
        } else {
            s.clone()
        }
    };
    if let Some(models) = &opt.bench {
        return bench::run(&opt, &selected(models));
    }
    if let Some(name) = &opt.list_models {
        for id in Session::new(&selected(name), opt.base_url.as_deref())?.list()? {
            println!("{id}")
        }
        return Ok(());
    }
    live(opt, model)
}
#[cfg(not(windows))]
fn live(_: Options, _: String) -> Result<()> {
    anyhow::bail!("live desktop requires Windows")
}
#[cfg(windows)]
fn live(opt: Options, model: String) -> Result<()> {
    use glide_core::{
        agent_loop::{self, Desktop},
        observation::message,
        providers::Model,
    };
    if opt.delay_ms > 0 {
        eprintln!(
            "Switch to the target window. Starting in {} ms.",
            opt.delay_ms
        );
        std::thread::sleep(std::time::Duration::from_millis(opt.delay_ms));
    }
    glide_win::worker(opt.run_task.is_some(), opt.edge, move |d| {
        if opt.dump_screen {
            for i in 0..opt.rounds {
                let now = std::time::Instant::now();
                let s = d.observe()?;
                eprintln!(
                    "UIA {} elements {:.2} ms",
                    s.elements.len(),
                    now.elapsed().as_secs_f64() * 1000.
                );
                if opt.images {
                    let start = std::time::Instant::now();
                    let bytes = d.capture(&s)?;
                    eprintln!(
                        "DXGI {} bytes {:.2} ms",
                        bytes.len(),
                        start.elapsed().as_secs_f64() * 1000.
                    )
                }
                if i + 1 == opt.rounds {
                    println!("{}", s.full())
                }
            }
            return Ok(());
        }
        let mut session = Session::new(&model, opt.base_url.as_deref())?;
        if let Some(task) = opt.dry_run {
            let mut s = d.observe()?;
            if opt.images && s.elements.len() < 5 {
                s.jpeg = Some(d.capture(&s)?)
            }
            let m = session.turn(
                &message(&s.full(), Some(&task)),
                s.jpeg.as_deref(),
                &mut |a| {
                    println!("{a:?}");
                    Ok(())
                },
            )?;
            metrics(1, &m);
            return Ok(());
        }
        let task = opt.run_task.unwrap();
        anyhow::ensure!(!task.trim().is_empty(), "empty instruction");
        agent_loop::run(
            d,
            &mut session,
            &task,
            opt.steps as usize,
            opt.images,
            &mut metrics,
        )
    })
}

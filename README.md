# Glide for Windows

A headless Rust port of [Glide](https://github.com/kendrekaran/glide/tree/c319bca9f0fe7b14d89af9bd7f91d489c60311cf). Open [the interactive guide](site/index.html) in a browser. Its simulated desktop runs locally and has no connection to the CLI.

For the Windows desktop app, see [Jump Master Pilot](https://github.com/Rev4nchist/jump-master-pilot). For reusable end-user tests and model reviews, see [Pilot Testing Kit](https://github.com/Rev4nchist/pilot-testing-kit). This repository is the independent Rust implementation.

This is an experimental Windows build. Use a disposable test window and an unprivileged account for live tasks. A model can make mistakes and a control can change between inspection and input. Keep sensitive content off the screen.

For Slack, Notion, Electron and browser workflows, see the [Windows alternatives review and local editor tests](tests/benchmarks/alternatives/README.md).

## First run

Use Windows x64, Rust 1.86 or newer with the MSVC toolchain, Visual Studio C++ Build Tools and the Windows SDK. In PowerShell from this directory, run

```powershell
cargo build --locked --release
$glide = ".\target\release\glide-cli.exe"
& $glide --bench --frames --offline
```

This seven-step Mail benchmark compares full and compressed prompts and JPEG sizes using synthetic data. Add `--frames-image sample.jpg` to save the synthetic crop. No model or desktop access is needed. The [baseline report](tests/benchmarks/README.md) includes test conditions and gaps.

## Live diagnostics

```powershell
& $glide --dump-screen --delay-ms 3000
& $glide --list-models ollama
& $glide --bench ollama/your-model
& $glide --dry-run "Describe this window" --model ollama/your-model --delay-ms 3000
```

Switch to a test window during the delay. The dump prints window titles, labels and some non-password values locally. The dry run sends a real observation to the selected provider and prints one proposed batch without executing it. Replace `your-model` with a name from the model list. Online benchmarks use canned input and may incur charges. Use `--bench provider/model,provider/model --frames --rounds 3` for alternating full and compressed runs.

Model IDs split at the first slash. Use `--model` or set `GLIDE_MODEL`. The default is local Ollama. Supported backends include

- Ollama native at localhost port 11434, LM Studio at localhost port 1234 under `/v1`, and `custom-openai` with `--base-url`.
- OpenAI-compatible `openai`, `gemini`, `groq` and Anthropic Messages `anthropic`, `minimax`, `deepseek`, `kimi`, `openrouter`, `custom`.
- Claude Code `haiku`, `sonnet` or `opus` via a local stream-json process. Set `GLIDE_CLAUDE_PATH` to override the executable.

HTTP keys come from the environment, e.g. `GLIDE_OPENAI_API_KEY` or `GLIDE_CUSTOM_OPENAI_API_KEY`. **A base URL override also redirects that provider’s environment key and the prompt to the destination.** Use trusted endpoints only. HTTP redirects are disabled. Model use, logging and retention depend on the provider. Screenshots are opt-in via `--images` and cover the entire foreground monitor, including other windows. A live model gets an image for fewer than five elements or after a screenshot request. Dump mode with images prints only size and timing for the JPEG. Use `--edge 1024`, `1280` (default), or `1568` for the canvas long edge.

## Control the desktop

```powershell
& $glide --run-task "Open Calculator"
```

This launches a real app through a local shortcut. Supported shortcuts include a small app allowlist and common browser shortcuts. Other requests can send multiple observations to the model and immediately execute streamed actions. Use `--steps` to cap model turns (default 20). Add per-app hints with a JSON object mapping lowercase executable names to strings at `%APPDATA%\Glide\AppNotes.json`.

The CLI declines confirmations and stops on errors. Physical mouse input or a key press stops further actions. Two Escapes within a second set the stop flag. In-flight provider or UIA calls can take time to return. Do not rely on this as a security boundary. Risk detection uses English labels, incomplete accessibility trees can hide context, and a single input batch can already be in flight. Unrecognized targets, unverified typing, elevated targets from a standard process, arbitrary program names and non-web URIs are refused. Run in a dedicated test environment.

## Development

```powershell
cargo test --workspace --locked
cargo clippy --workspace --all-targets -- -D warnings
cargo build --locked
python tests/providers.py
python scripts/bundle_site.py
```

The Python wire tests launch loopback stubs and [upstream's fake Claude](tests/fixtures/fake-claude.py). Bundling produces `target/Glide.html` with all scripts and styles inline. Interactive Windows tests are opt-in. See the [test report](tests/benchmarks/README.md).

The [core](crates/glide-core/src/lib.rs) owns parsing, screen diffs, risk checks, turns and providers. The [Windows adapter](crates/glide-win/src/lib.rs) owns COM, DXGI, hooks and input. The [CLI](crates/glide-cli/src/main.rs) selects modes. The core has no direct Windows dependencies. The target is Windows x64 MSVC. Other hosts have no live desktop adapter.

### Scope

This foundation implements the main headless modes. Differences from upstream include a smaller command vocabulary and app allowlist, conservative blocking of some benign operations, tree-order IDs, shorter history, session-only effort fallback, no automatic recovery after a failed action, and a different synthetic renderer. Some successful operations may be reported as uncertain. It does not implement OpenCode server sessions, credential storage, overlay rendering, the tray or floating command bar, voice, signed installers or elevated automation. Drawing commands are recognized but cannot be executed. The illustrated landing page demonstrates the intended workflow.

MIT licensed. See [LICENSE](LICENSE) for Glide attribution.

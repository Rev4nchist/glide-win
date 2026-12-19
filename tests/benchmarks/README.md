# Foundation measurements

Local Windows x64 release build on December 18, 2026 with Rust 1.86.0. These are small single-machine samples. Background load and the current accessibility tree affect results.

| Measurement | Result | Method |
| --- | --- | --- |
| Mail task | 17,451 full characters, 13,172 with changes, 24.5% reduction | Seven synthetic screens, no model |
| Explorer UIA | 49.2 ms first read, 42.7 ms warm median | 16 elements |
| Electron UIA (T3 Code Beta) | 137.5 ms first read, 107.2 ms warm median | 206 elements |
| Settings UIA | No controls returned | No meaningful timing |
| DXGI capture and JPEG | 522.09 ms cold, 40.03 ms warm median | 3440×1440 HDR, 1280 long edge, quality 55 |
| Native input | 6 of 6 buttons focused correctly, Unicode replacement passed | Disposable Win32 form, checked after every click |

UIA samples used the first visible non-minimized window per matching executable, then five warm reads without moving focus. DXGI warm observations in milliseconds were 43.63, 40.03, 40.59, 38.95 and 39.50. Duplication stays open across calls. A uniform startup frame is retried once. Unchanged desktops may reuse the previous JPEG after a 16 ms timeout. The 40 ms target is borderline. The capture path uses nearest-neighbor sampling and clips HDR highlights.

The synthetic Mail labels, senders, subjects, steps and browser prompt are adapted from the pinned upstream FrameBench and LatencyBench sources. Prompt lengths and JPEG sizes describe the Rust implementation. No real mail is read or sent. The JSON fixture suite is a selected translation of ActionParserTests, RiskGateTests, ScreenDiffTests and retry/effort tests, with Windows-specific cases. It does not represent every Swift assertion.

## Reproduce

```powershell
cargo run --release -- --bench --frames --offline
cargo test --release -p glide-win --lib app_latency -- --ignored --nocapture
cargo run --release -- --dump-screen --images --rounds 6 --delay-ms 3000 > $null
```

The app latency test reads local UIA trees for matching apps and prints only process names, counts and timings. The last command captures a real monitor in memory. Standard output is discarded to keep screen text out of logs.

The following test **moves the pointer and sends input**. Run it on an idle desktop. It creates a temporary form with three buttons, a plain edit field and a password field, checks its own process and foreground window, verifies focus and redaction, exercises Unicode replacement, and closes the form.

```powershell
cargo test --release -p glide-win --test native -- --ignored --nocapture
```

The [browser and Electron tests](alternatives/README.md) cover local HTML fixtures in Chrome, Edge and Electron. Still needed are direct click tests in real apps, Notepad, VS Code, Slack and Notion samples, Settings accessibility investigation, mixed-DPI hardware checks, physical takeover timing, high-integrity window tests, and live provider latency. The CLI and wire tests used local fixtures only. No production model latency or voice results are claimed.

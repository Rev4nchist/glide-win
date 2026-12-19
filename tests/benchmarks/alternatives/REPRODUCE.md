# Reproduce the editor checks

Use an idle Windows 11 x64 test desktop, standard privileges, English-language Chrome and Edge, Python 3.10+, Node 22, Git, Rust 1.92 with MSVC and the Windows SDK. The UIA checks briefly open visible windows. Glide reads the foreground window, so keep unrelated content off this desktop. The other probes work with the fresh child processes. All input is synthetic and limited to the fixture. No model or account is needed.

## Run just the browser comparison

From the Glide repository root in a fresh PowerShell session, install the test dependencies in a new temporary folder. This step needs the network. The Playwright test uses both installed browsers headlessly, with new offline contexts.

```powershell
$lab = (Resolve-Path tests/benchmarks/alternatives).Path
$work = Join-Path $env:TEMP ("glide-review-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $work | Out-Null
npm.cmd install --prefix $work --no-audit --no-fund playwright-core@1.66.1 electron@41.5.0
$env:NODE_PATH = Join-Path $work 'node_modules'
node "$lab/browser.cjs"
```

## Build the optional Windows probes

These commands download pinned client source into the temporary folder and add only small example programs. Review dependencies before building. They do not install a desktop agent or alter the Glide workspace. Use the same PowerShell session.

```powershell
cargo build --locked --release -p glide-cli
$glide = (Resolve-Path target/release/glide-cli.exe).Path
$env:CARGO_TARGET_DIR = Join-Path $work 'build'
$revisions = (Get-Content -Raw "$lab/results.json" | ConvertFrom-Json).revisions
foreach ($id in 'stable','jump','freefall') {
    $repo, $sha = $revisions.$id.Split('@')
    $dir = Join-Path $work $id
    git init -q $dir
    git -C $dir fetch --depth=1 --filter=blob:none "https://github.com/$repo.git" $sha
    if ($LASTEXITCODE -ne 0) { throw "Cannot fetch $id" }
    git -C $dir restore --source=FETCH_HEAD --worktree -- clients
    if ($LASTEXITCODE -ne 0) { throw "Cannot extract $id" }
    $dest = Join-Path $dir 'clients/windows/examples'
    New-Item -ItemType Directory -Path "$dest/shared" -Force | Out-Null
    Copy-Item "$lab/exercise.rs" "$dest/shared/exercise.rs"
    Copy-Item "$lab/reader.rs" "$dest/probe_$id.rs"
    $examples = @("probe_$id")
    if ($id -eq 'jump') {
        Copy-Item "$lab/desk.rs" "$dest/probe_desk.rs"
        $examples += "probe_desk"
    }
    foreach ($example in $examples) {
        cargo +1.92.0 build --locked --manifest-path "$dir/clients/Cargo.toml" -p freefall-windows --example $example
        if ($LASTEXITCODE -ne 0) { throw "Cannot build $example" }
    }
}
```

The two upstream clients use the same crate name. The different example names keep the test binaries separate. To run a subset, omit the other engines and use `--hosts chrome edge` or `--hosts electron`. The Desks probe starts its own temporary headless browser through the runner. It skips Electron.

```powershell
$bin = Join-Path $env:CARGO_TARGET_DIR 'debug/examples'
python "$lab/check.py" --electron "$env:NODE_PATH/electron/dist/electron.exe" `
  --glide $glide --stable "$bin/probe_stable.exe" --jump "$bin/probe_jump.exe" `
  --freefall "$bin/probe_freefall.exe" --desk "$bin/probe_desk.exe"
```

## Read the output

Each line is one JSON record. A successful probe exit means the measurement ran. The four characters of `page_confirmation` report search, draft, editable block and preview in that order. `Y` means the page saw the expected text and input event, or the preview callback ran. `v` means text without an input event. `-` means no expected change. The main fixture also flags unexpected Send activation with `FAIL`.

- [UI Automation](reader.rs) checks the window handle, process ID and random title. The client binds the PID and process start time. [Desks](desk.rs) verifies the browser PID, local page and test nonce. Both call the [same probe](exercise.rs) with the client's own filtered element table, permitting up to six lookups per control 200 ms apart. It acts only on uniquely named fields and the preview button. The UIA clients use background mode. No keyboard fallback runs.
- [Playwright](browser.cjs) uses named locators and a labelled editable-block selector. It has direct access to the document. Desks and Playwright use separate headless browsers. UIA uses visible windows. The [Electron shell](electron.cjs) only hosts the same test document.
- [Glide](check.py) runs four separate `--dump-screen` invocations with a 250 ms pause after each. It checks foreground identity, discards the full output and records only the expected roles and flags. Process startup and UIA time are additional to the pause.
- In [results.json](results.json), `initial` used a preliminary fixture that looked for the sample substring. `main` tightened that to exact trimmed text, checked the mock Send button and added the release-tag probe. `edge_repeat` repeated the missed Freefall case on the final fixture. Each pass used a fresh profile per engine and host. The two early runs of Desks and Playwright used the same initial page as UIA. Browser names and engine casing are normalized. The [review](README.md) counts all observed runs, including the miss.

Glide is a separate read-only comparison. Do not infer write safety, actual Slack or Notion behavior, or end-to-end agent performance from the fixtures.

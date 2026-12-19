"""Run only on a test desktop. Launch disposable windows on a local synthetic fixture.
Only synthetic input via scoped UIA or an isolated browser. No screenshots.
"""

import argparse
import ctypes as C
import json
import os
import secrets
import subprocess
import tempfile
import time
from ctypes import wintypes as W
from pathlib import Path

HERE = Path(__file__).resolve().parent
u = C.WinDLL("user32", use_last_error=True)
u.GetForegroundWindow.restype = W.HWND
u.GetWindowThreadProcessId.argtypes = [W.HWND, C.POINTER(W.DWORD)]
u.GetWindowTextW.argtypes = [W.HWND, W.LPWSTR, C.c_int]
u.PostMessageW.argtypes = [W.HWND, W.UINT, W.WPARAM, W.LPARAM]
callback = C.WINFUNCTYPE(W.BOOL, W.HWND, W.LPARAM)
u.EnumWindows.argtypes = [callback, W.LPARAM]


def find(pid, token):
    matches = []

    @callback
    def visit(h, _):
        owner = W.DWORD()
        u.GetWindowThreadProcessId(h, C.byref(owner))
        if owner.value == pid:
            name = C.create_unicode_buffer(256)
            u.GetWindowTextW(h, name, 256)
            marker = "Glide Lab " + token + " "
            if name.value.startswith(marker):
                matches.append((h, name.value[len(marker) :][:4]))
        return True

    u.EnumWindows(visit, 0)
    return matches[0] if len(matches) == 1 else (None, None)


def run_desk(p, profile, token, reader, record):
    # Only the new, blank test profile can supply an endpoint. No user browser
    # discovery. The Rust probe verifies the child PID, file URL and nonce.
    port_file = Path(profile) / "DevToolsActivePort"
    for _ in range(120):
        if p.poll() is not None:
            raise RuntimeError("test browser exited")
        if port_file.is_file():
            address = port_file.read_text().splitlines()
            if len(address) >= 2:
                port, path = address[:2]
                break
        time.sleep(0.1)
    else:
        raise RuntimeError("isolated browser did not start")
    request = f"ws://127.0.0.1:{port}{path}\n{p.pid}\n{token}\n"
    r = subprocess.run(
        [reader],
        input=request,
        check=False,
        capture_output=True,
        encoding="utf8",
        timeout=40,
    )
    record["exit"] = r.returncode
    lines = r.stdout.splitlines()
    if r.returncode or not lines or not lines[-1].startswith("page_confirmation="):
        raise RuntimeError("browser probe failed")
    record["page_confirmation"] = lines.pop().split("=")[1]
    record["observed"] = lines


def run_window(p, engine, token, reader, record):
    for _ in range(120):
        h, _ = find(p.pid, token)
        if h or p.poll() is not None:
            break
        time.sleep(0.1)
    if not h:
        raise RuntimeError("isolated window not found")
    time.sleep(0.7)
    if engine == "glide":
        record["reads"] = []
        for _ in range(4):
            if u.GetForegroundWindow() != h or find(p.pid, token)[0] != h:
                raise RuntimeError("test window not foreground")
            r = subprocess.run(
                [reader, "--dump-screen"],
                check=False,
                capture_output=True,
                encoding="utf8",
                timeout=16,
            )
            if r.returncode or token not in r.stdout or u.GetForegroundWindow() != h:
                raise RuntimeError("could not read fixture")
            lines = r.stdout.splitlines()
            roles = {
                key: [
                    l.split(" ")[1]
                    for l in lines
                    if l.startswith("#") and ('"Lab ' + token + " " + key + '"') in l
                ]
                for key in ("doc", "query", "chat", "block", "preview")
            }
            roles["send"] = any('button "Send"' in l for l in lines)
            roles["address"] = any(
                "address" in l.lower() and ('field "' in l or 'combo "' in l)
                for l in lines
            )
            roles["tabs"] = any(' tab "' in l for l in lines)
            roles["password_marker"] = "fake-password-marker" in r.stdout
            record["reads"].append(roles)
            if roles["password_marker"]:
                raise RuntimeError("password marker in dump")
            time.sleep(0.25)
    else:
        r = subprocess.run(
            [reader, str(p.pid), str(h), token],
            check=False,
            capture_output=True,
            encoding="utf8",
            timeout=30,
        )
        record["observed"] = r.stdout.splitlines()
        record["exit"] = r.returncode
        if r.returncode:
            record["error"] = "UIA probe failed"
        time.sleep(0.45)
        record["page_confirmation"] = find(p.pid, token)[1]
        if not record["page_confirmation"]:
            raise RuntimeError("lost test window")


def launch(app, exe, engine, reader):
    token = secrets.token_hex(8)
    with tempfile.TemporaryDirectory(
        prefix="glide-uia-", ignore_cleanup_errors=True
    ) as profile:
        args = [
            str(exe),
            "--user-data-dir=" + profile,
            "--disable-background-networking",
            "--no-first-run",
            "--no-default-browser-check",
            "--disable-sync",
            "--disable-extensions",
            "--window-size=1040,780",
            "--window-position=50,50",
        ]
        if app == "electron":
            args += [str(HERE / "electron.cjs"), token]
        else:
            args += ["--new-window", (HERE / "fixture.html").as_uri() + "#" + token]
        if engine == "desk":
            args[1:1] = ["--headless=new", "--remote-debugging-port=0"]
        p = subprocess.Popen(
            args,
            env={
                k: v
                for k, v in os.environ.items()
                if k not in ("ELECTRON_RUN_AS_NODE", "NODE_OPTIONS")
            },
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        record = {"engine": engine, "host": app}
        try:
            if engine == "desk":
                run_desk(p, profile, token, reader, record)
            else:
                run_window(p, engine, token, reader, record)
        except (OSError, RuntimeError, subprocess.TimeoutExpired, ValueError) as e:
            record["error"] = (
                str(e) if isinstance(e, RuntimeError) else type(e).__name__
            )
        finally:
            if engine == "desk" and p.poll() is None:
                p.terminate()
            h, _ = find(p.pid, token)
            if h:
                u.PostMessageW(h, 0x10, 0, 0)
            try:
                p.wait(timeout=5)
            except subprocess.TimeoutExpired:
                if find(p.pid, token)[0]:
                    record["cleanup"] = "test window still open"
                else:
                    record["cleanup"] = "background process still running"
        print(json.dumps(record), flush=True)
        return not ("error" in record or "cleanup" in record)


if __name__ == "__main__":
    cli = argparse.ArgumentParser()
    cli.add_argument(
        "--chrome",
        type=Path,
        default=Path(os.environ["ProgramFiles"])
        / "Google/Chrome/Application/chrome.exe",
    )
    cli.add_argument(
        "--edge",
        type=Path,
        default=Path(os.environ["ProgramFiles(x86)"])
        / "Microsoft/Edge/Application/msedge.exe",
    )
    cli.add_argument(
        "--electron",
        type=Path,
        default=HERE / "node_modules/electron/dist/electron.exe",
    )
    cli.add_argument("--glide", type=Path)
    cli.add_argument("--stable", type=Path)
    cli.add_argument("--jump", type=Path)
    cli.add_argument("--freefall", type=Path)
    cli.add_argument("--desk", type=Path)
    cli.add_argument(
        "--hosts",
        nargs="+",
        choices=["chrome", "edge", "electron"],
        default=["chrome", "edge", "electron"],
    )
    a = cli.parse_args()
    ok = []
    for app in a.hosts:
        for engine in ("glide", "stable", "jump", "freefall", "desk"):
            exe = getattr(a, engine)
            if exe and (app != "electron" or engine != "desk"):
                ok.append(
                    launch(
                        app,
                        getattr(a, app).resolve(strict=True),
                        engine,
                        exe.resolve(strict=True),
                    )
                )
    if not ok:
        cli.error("select at least one compatible test executable")
    raise SystemExit(0 if all(ok) else 1)

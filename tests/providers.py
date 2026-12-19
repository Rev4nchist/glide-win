"""Local wire regression tests. Invokes the real binary with dummy credentials."""
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Thread
import os
import json
import subprocess
import sys
import unittest

ROOT = Path(__file__).resolve().parents[1]
EXE = ROOT / "target" / "debug" / ("glide-cli.exe" if os.name == "nt" else "glide-cli")


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def respond(self, body, code=200):
        data = body.encode()
        self.send_response(code)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        self.server.requests.append((self.path, self.headers, {}))
        self.respond('{"models":[{"name":"small"}]}' if self.path == '/api/tags'
                     else '{"data":[{"id":"model/test"}]}')

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers['Content-Length'])))
        calls = self.server.requests
        calls.append((self.path, self.headers, body))
        if self.server.case == "retry" and len(calls) == 1:
            return self.respond("overloaded", 503)
        if self.server.case == "effort" and body.get("reasoning_effort") != "low":
            return self.respond("invalid value for reasoning_effort", 400)
        if self.server.case == "cut":
            return self.respond('data: {"choices":[{"delta":{"content":"click #3\\n"}}]}\n\n')
        if self.path == "/api/chat":
            return self.respond('{"message":{"content":"done"},"done":true,"prompt_eval_count":17,"eval_count":2}\n')
        if self.path == "/v1/messages":
            return self.respond('data: {"type":"message_start","message":{"usage":{"input_tokens":17}}}\n\n'
                                'data: {"type":"content_block_delta","delta":{"type":"text_delta","text":"done"}}\n\n'
                                'data: {"type":"message_delta","usage":{"output_tokens":2}}\n\n'
                                'data: {"type":"message_stop"}\n\n')
        self.respond('data: {"choices":[{"delta":{"content":"do"}}]}\n\n'
                     'data: {"choices":[{"delta":{"content":"ne"}}],"usage":{"prompt_tokens":17,"completion_tokens":2}}\n\n'
                     'data: [DONE]\n\n')


class Providers(unittest.TestCase):
    def setUp(self):
        server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        server.case = ""
        server.requests = []
        self.server = server
        self.calls = server.requests
        self.url = "http://127.0.0.1:" + str(server.server_port)
        self.addCleanup(server.server_close)
        self.addCleanup(server.shutdown)
        Thread(target=server.serve_forever, args=(0.02,), daemon=True).start()

    def cli(self, *args, fail=False):
        env = {k: v for k, v in os.environ.items() if not k.startswith("GLIDE_")}
        env.update(GLIDE_CLAUDE_PATH=str(ROOT / "tests/fixtures/fake-claude.py"),
                   GLIDE_ANTHROPIC_API_KEY=" dummy ", GLIDE_OPENAI_API_KEY="dummy",
                   GLIDE_GEMINI_API_KEY="dummy", NO_PROXY="127.0.0.1")
        p = subprocess.run([EXE, *args], env=env, capture_output=True,
                           timeout=20, encoding="utf8", errors="replace")
        self.assertEqual(p.returncode != 0, fail, p.stderr + p.stdout)
        return p.stdout

    def test_list(self):
        for preset, endpoint, expected in [("ollama", "/api/tags", "small"),
                                            ("lmstudio", "/models", "model/test"),
                                            ("anthropic", "/v1/models", "model/test")]:
            self.assertEqual(self.cli("--list-models", preset, "--base-url", self.url).strip(), expected)
            self.assertEqual(self.calls[-1][0], endpoint)

    def test_wires(self):
        for model, path, auth in [("anthropic/x", "/v1/messages", "x-api-key"),
                                  ("openai/y/z", "/chat/completions", "Authorization"),
                                  ("ollama/small", "/api/chat", None)]:
            out = self.cli("--bench", model, "--base-url", self.url)
            self.assertEqual(out.count("input 17  output 2"), 3)
            route, headers, body = self.calls[-1]
            self.assertEqual(route, path)
            self.assertEqual(body["model"], model.split("/", 1)[1])
            self.assertTrue(body["stream"])
            if auth:
                self.assertIn("dummy", headers[auth])
            if auth == "x-api-key":
                self.assertEqual(headers["anthropic-version"], "2023-06-01")
                self.assertEqual(body["thinking"]["type"], "disabled")

    def test_effort_remembered(self):
        self.server.case = "effort"
        self.cli("--bench", "gemini/test", "--base-url", self.url)
        self.assertEqual([x[2]["reasoning_effort"] for x in self.calls],
                         ["none", "minimal", "low", "low", "low"])

    def test_retry(self):
        self.server.case = "retry"
        self.cli("--bench", "custom-openai/test", "--base-url", self.url)
        self.assertEqual(len(self.calls), 4)

    def test_no_retry_after_text(self):
        self.server.case = "cut"
        self.cli("--bench", "custom-openai/test", "--base-url", self.url, fail=True)
        self.assertEqual(len(self.calls), 1)

    def test_claude(self):
        self.assertEqual(self.cli("--bench", "haiku").count("input 10  output 5"), 3)

    def test_offline(self):
        out = self.cli("--bench", "custom-openai/test", "--frames", "--offline", "--base-url", self.url)
        self.assertIn("7 steps", out)
        self.assertIn("JPEG bytes", out)
        self.assertEqual(self.calls, [])

    def test_frames(self):
        self.cli("--bench", "lmstudio/test", "--frames", "--rounds", "2", "--base-url", self.url)
        self.assertEqual(len(self.calls), 28)
        self.assertEqual(["only changes" in self.calls[i][2]["messages"][-1]["content"]
                          for i in (1, 8, 15, 22)], [False, True, True, False])


if __name__ == "__main__":
    unittest.main()

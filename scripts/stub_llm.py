#!/usr/bin/env python3
"""A scripted OpenAI-compatible chat endpoint for Talaria's integration test.

Usage: stub_llm.py PORT [MODE]. With MODE `plain` every turn is answered "Stub turn complete." at once.
With MODE `artifacts` a user message makes the model call
`artifact_create` (a small HTML page with data), and with `set-data:<id>` it calls `artifact_set_data`
on that artifact; a tool result then ends the turn. Without MODE it answers by what the conversation looks like, so a test can drive a real
Hermes gateway through a clarify question, then a dangerous command (which needs approval), then a final answer.
  - last message is the user's            -> call `clarify`
  - last message is the clarify result    -> call `terminal` with a command Hermes treats as dangerous
  - last message is the terminal result   -> plain text "Stub turn complete."
"""
import json, os, sys, time, uuid
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

DANGEROUS = "rm -rf /tmp/talaria-stub-target"


MODE = sys.argv[2] if len(sys.argv) > 2 else ""
PAGE = ("<!doctype html><title>Stub board</title><h1 id=n></h1><script>"
        "function draw(d){document.getElementById('n').textContent=d.n}"
        "draw(window.artifactData);addEventListener('artifactdata',e=>draw(e.detail))</script>")


def decide_artifacts(messages):
    last = messages[-1] if messages else {}
    if last.get("role") == "tool":
        return {"text": "Saved it."}
    if MODE.startswith("set-data:"):
        return {"tool": "artifact_set_data", "args": {"id": MODE.split(":", 1)[1], "data": {"n": int(time.time())}}}
    return {"tool": "artifact_create", "args": {"title": "Stub board", "kind": "html", "content": PAGE,
                                                 "data": {"n": 1}}}


def decide(messages):
    if MODE == "plain":
        return {"text": "Stub turn complete."}
    if MODE:
        return decide_artifacts(messages)
    last = messages[-1] if messages else {}
    if last.get("role") == "tool":
        name = last.get("name") or ""
        content = str(last.get("content", ""))
        # Hermes may omit the tool name on the result: tell the two apart by what they contain.
        if name == "clarify" or "user_response" in content or "Which environment" in content:
            return {"tool": "terminal", "args": {"command": DANGEROUS}}
        return {"text": "Stub turn complete."}
    return {"tool": "clarify", "args": {"questions": [{"question": "Which environment?", "choices": ["dev", "prod"]}]}}


def completion(model, d, stream):
    cid = "chatcmpl-" + uuid.uuid4().hex[:12]
    now = int(time.time())
    if "tool" in d:
        call = {"id": "call_" + uuid.uuid4().hex[:8], "type": "function",
                "function": {"name": d["tool"], "arguments": json.dumps(d["args"])}}
        if not stream:
            return {"id": cid, "object": "chat.completion", "created": now, "model": model,
                    "choices": [{"index": 0, "finish_reason": "tool_calls",
                                 "message": {"role": "assistant", "content": None, "tool_calls": [call]}}],
                    "usage": {"prompt_tokens": 10, "completion_tokens": 10, "total_tokens": 20}}
        return [
            {"id": cid, "object": "chat.completion.chunk", "created": now, "model": model,
             "choices": [{"index": 0, "delta": {"role": "assistant", "content": None,
                                                 "tool_calls": [{"index": 0, **call}]}, "finish_reason": None}]},
            {"id": cid, "object": "chat.completion.chunk", "created": now, "model": model,
             "choices": [{"index": 0, "delta": {}, "finish_reason": "tool_calls"}]},
        ]
    if not stream:
        return {"id": cid, "object": "chat.completion", "created": now, "model": model,
                "choices": [{"index": 0, "finish_reason": "stop",
                             "message": {"role": "assistant", "content": d["text"]}}],
                "usage": {"prompt_tokens": 10, "completion_tokens": 5, "total_tokens": 15}}
    return [
        {"id": cid, "object": "chat.completion.chunk", "created": now, "model": model,
         "choices": [{"index": 0, "delta": {"role": "assistant", "content": d["text"]}, "finish_reason": None}]},
        {"id": cid, "object": "chat.completion.chunk", "created": now, "model": model,
         "choices": [{"index": 0, "delta": {}, "finish_reason": "stop"}]},
    ]


class H(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def _json(self, code, obj):
        b = json.dumps(obj).encode()
        self.send_response(code)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b)))
        self.end_headers()
        self.wfile.write(b)

    def do_GET(self):
        if self.path.rstrip("/").endswith("/models"):
            return self._json(200, {"object": "list", "data": [{"id": "stub-model", "object": "model"}]})
        self._json(404, {"error": "not found"})

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers.get("content-length", 0))) or b"{}")
        model = body.get("model", "stub-model")
        # STUB_SYSTEM_OUT=<file>: keep the system prompt and tool names a turn got (for a test to read).
        if os.environ.get("STUB_SYSTEM_OUT") and body.get("tools"):  # the agent's turn, not a title call
            system = "\n".join(str(m.get("content", "")) for m in body.get("messages", []) if m.get("role") == "system")
            tools = [t.get("function", {}).get("name", "") for t in body.get("tools", []) or []]
            with open(os.environ["STUB_SYSTEM_OUT"], "w") as f:
                json.dump({"system": system, "tools": tools}, f)
        # STUB_REQUEST_OUT=<file>: keep the user messages a turn got, as sent (for a test to read).
        if os.environ.get("STUB_REQUEST_OUT") and body.get("tools"):
            users = [m.get("content") for m in body.get("messages", []) if m.get("role") == "user"]
            with open(os.environ["STUB_REQUEST_OUT"], "w") as f:
                json.dump(users, f)
        d = decide(body.get("messages", []))
        stream = bool(body.get("stream"))
        out = completion(model, d, stream)
        if not stream:
            return self._json(200, out)
        self.send_response(200)
        self.send_header("content-type", "text/event-stream")
        self.end_headers()
        for chunk in out:
            self.wfile.write(b"data: " + json.dumps(chunk).encode() + b"\n\n")
            self.wfile.flush()
        self.wfile.write(b"data: [DONE]\n\n")
        self.wfile.flush()


if __name__ == "__main__":
    ThreadingHTTPServer(("127.0.0.1", int(sys.argv[1])), H).serve_forever()

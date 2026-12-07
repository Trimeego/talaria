#!/usr/bin/env python3
"""The phone's side of a real Talaria and a real Hermes, over the phone socket. Started by live-test.sh."""
import base64, json, os, socket, sys, time, uuid

sock, code = sys.argv[1], json.load(open(sys.argv[2]))


class Phone:
    def __init__(self, **hello):
        self.s = socket.socket(socket.AF_UNIX)
        self.s.connect(sock)
        self.f = self.s.makefile("rb")
        self.home = self.session = None
        self.rows = {}
        self.s.settimeout(90)
        self.put(v=1, **hello)
        self.hi = self.get()

    def put(self, **v):
        self.s.sendall(json.dumps(v).encode() + b"\n")

    def get(self):
        l = self.f.readline()
        v = json.loads(l) if l else {}
        if v.get("push") == "home":
            self.home = v["home"]
        if v.get("push") == "session":
            self.session = v["session"]
            self.rows.update({r["k"]: r for r in self.session["rows"]})
        return v

    def ask(self, op, n=None, **v):
        n = n or str(uuid.uuid4())
        self.put(op=op, n=n, **v)
        while True:
            r = self.get()
            if r.get("re") == n:
                return r
            assert r, "cut off"

    def until(self, what, f, secs=90):
        end = time.time() + secs
        while not f():
            assert time.time() < end, "timed out: " + what
            assert self.get(), "cut off: " + what
        print("ok ", what)


def ok(what, good):
    print("ok " if good else "BAD", what)
    if not good:
        sys.exit(1)


ok("a wrong code is refused", Phone(pair="x" * 64, name="nope").hi.get("ok") is False)
p = Phone(pair=code["s"], name="Test phone")
ok("pairs", p.hi["ok"] and len(p.hi["token"]) == 64)
ok("the code works once", Phone(pair=code["s"], name="again").hi.get("ok") is False)
ok("no token, no entry", Phone(token="").hi.get("ok") is False)
p.until("Hermes is connected", lambda: p.home and any(x["on"] for x in p.home["profiles"]))
prof = next(x["p"] for x in p.home["profiles"] if x["on"])
# The exact types Data.swift reads (Model, Task1): one wrong one would drop the whole list.
is_a = lambda v, **t: all(type(v.get(k)) is x for k, x in t.items())
m = p.ask("models", p=prof)["models"]
ok("models", m and all(is_a(x, **{"provider": str, "from": str, "model": str, "default": bool}) for x in m))
t = p.ask("tasks", p=prof)["tasks"]
ok("scheduled tasks", t and all(is_a(x, id=str, name=str, schedule=str, state=str, enabled=bool, running=bool, next=str) for x in t))
ok("what is not on the list is refused", p.ask("delete_everything")["ok"] is False)

n = str(uuid.uuid4())
a, b = p.ask("new", n=n, p=prof, text="Start the check"), p.ask("new", n=n, p=prof, text="Start the check")
ok("a new session, and the same request again starts no second one", a["ok"] and a["id"] == b["id"])
at = {"p": prof, "id": a["id"]}
p.put(op="watch", at=at)
p.until("it asks its question", lambda: p.session and p.session["prompts"])
said = [r for r in p.rows.values() if r["t"] == "user"]
ok("the message is there once", len(said) == 1 and said[0]["text"] == "Start the check")
q = p.session["prompts"][0]
ok("a question with its choices", q["kind"] == "question" and len(q["choices"]) == 2)
ok("an answer to another turn's question is refused", p.ask("answer", at=at, prompt=q["id"], gen=q["gen"] + 1, answer=q["choices"][0])["ok"] is False)
ok("answered", p.ask("answer", at=at, prompt=q["id"], gen=q["gen"], answer=q["choices"][0])["ok"])
p.until("it wants to run a command", lambda: p.session["prompts"] and p.session["prompts"][0]["kind"] == "approval")
q = p.session["prompts"][0]
ok("the command is shown whole", "rm -rf" in q["command"])
item = next(s for s in p.home["sessions"] if s["id"] == at["id"])
ok("the list says why, not what", item["state"] == "needs" and "rm -rf" not in json.dumps(item))
ok("a made-up choice is refused", p.ask("answer", at=at, prompt=q["id"], gen=q["gen"], answer="sure")["ok"] is False)
ok("denied", p.ask("answer", at=at, prompt=q["id"], gen=q["gen"], answer="deny")["ok"])
p.until("the turn ends", lambda: not p.session["running"] and not p.session["prompts"])
ok("the same answer again is refused", p.ask("answer", at=at, prompt=q["id"], gen=q["gen"], answer="deny")["ok"] is False)
ok("its reply arrived", any(r["t"] == "say" for r in p.rows.values()))

png = base64.b64encode(base64.b64decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==")).decode()
ok("a photo", p.ask("file", at=at, name="photo.png", data=png).get("photo"))
p.until("joins the next message", lambda: p.session["photos"] == 1, 20)
# Sent straight after, as the phone does: the photo goes with this message, to the model.
ok("sent with the photo", p.ask("send", at=at, text="What is in the photo?")["ok"])
p.until("the photo is spent", lambda: p.session["photos"] == 0, 20)
def model_got_photo():
    try:
        return "What is in the photo?" in open(sys.argv[3]).read() and ".png" in open(sys.argv[3]).read()
    except OSError:
        return False
p.until("the model got the photo", model_got_photo, 60)
f = p.ask("file", at=at, name="../../notes.txt", data=base64.b64encode(b"hi").decode())
ok("a file, kept in its own folder, only the user's", "/from-phone/" in f["path"] and os.stat(f["path"]).st_mode & 0o77 == 0)

t = p.ask("terminal", cwd="/tmp")
ok("a terminal", t["ok"])
v = Phone(token=p.hi["token"], terminal=t["pane"], cols=49, rows=36)
ok("opens at the phone's size", v.hi["ok"])
v.s.sendall(b"\x00" + (10).to_bytes(4, "big") + b"tput cols\r")
seen, end = b"", time.time() + 15
while b"49" not in seen.split(b"tput cols")[-1] and time.time() < end:
    h = v.f.read(5)
    seen += v.f.read(int.from_bytes(h[1:], "big"))
ok("and a program there sees that size", b"49" in seen)
ok("its text shows in a tile", "tput" in p.ask("peek", panes=[t["pane"]])["text"].get(t["pane"], ""))
ok("a terminal that does not exist", Phone(token=p.hi["token"], terminal="nope", cols=49, rows=36).hi["ok"] is False)
print("all good")

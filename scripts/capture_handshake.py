"""Capture read-only handshake frames from a local Hermes gateway into redacted fixtures.

Reads attach JSON from argv[1]. Never prints the ticket. Calls only read methods:
client.capabilities, runtime.describe, session.list.
"""
import asyncio, json, os, re, sys
import websockets

att = json.load(open(sys.argv[1]))
out = sys.argv[2]
ticket = att["ticket"]
home = os.path.expanduser("~")

def redact(text):
    text = text.replace(ticket, "<TICKET>")
    return text.replace(home, "/Users/<USER>")

async def main():
    frames = []
    async with websockets.connect(att["url"], subprotocols=att["protocols"]) as ws:
        async def rx(timeout=5):
            return json.loads(await asyncio.wait_for(ws.recv(), timeout))
        async def call(i, method, params):
            await ws.send(json.dumps({"jsonrpc": "2.0", "id": i, "method": method, "params": params}))
            frames.append({"dir": "out", "frame": {"jsonrpc": "2.0", "id": i, "method": method, "params": params}})
            while True:
                f = await rx(10)
                frames.append({"dir": "in", "frame": f})
                if f.get("id") == i:
                    return f
        first = await rx()
        frames.append({"dir": "in", "frame": first})
        await call(1, "client.capabilities", {"server_requests": True})
        await call(2, "runtime.describe", {})
        await call(3, "session.list", {})
        print("subprotocol:", ws.subprotocol.split(".")[0] if ws.subprotocol else None)
    open(out, "w").write(redact(json.dumps(frames, indent=1)))
    print("frames:", len(frames))

asyncio.run(main())

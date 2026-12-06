#!/usr/bin/env python3
"""A stand-in for /usr/bin/ssh in Talaria's SSH tests: the "remote" is this Mac.

It understands what Talaria's SshAttacher sends:
  fake_ssh.py -o K=V ... -- ALIAS COMMAND        runs COMMAND with sh -c, here
  fake_ssh.py -o K=V ... -O forward -L L:H:P -- ALIAS   starts a TCP forwarder 127.0.0.1:L -> H:P
  fake_ssh.py -o K=V ... -O forward -L /L:/R -- ALIAS  starts a Unix socket forwarder /L -> /R
  fake_ssh.py -o K=V ... -O cancel  -L L:H:P -- ALIAS   stops that forwarder (or /L:/R)
  fake_ssh.py -o K=V ... -O exit -- ALIAS               stops every forwarder of that control path

Forwarders run detached and are recorded beside the ControlPath, so a test can kill one to
simulate a dropped tunnel. FAKE_SSH_FAIL=auth|unreachable|hostkey makes it fail like ssh does.
"""
import asyncio
import glob
import os
import signal
import socket
import subprocess
import sys
import time


def forwarder(lport: int, rhost: str, rport: int) -> None:
    async def pipe(r, w):
        try:
            while data := await r.read(65536):
                w.write(data)
                await w.drain()
        except Exception:
            pass
        finally:
            w.close()

    async def handle(cr, cw):
        try:
            ur, uw = await asyncio.open_connection(rhost, rport)
        except Exception:
            cw.close()
            return
        await asyncio.gather(pipe(cr, uw), pipe(ur, cw))

    async def main():
        server = await asyncio.start_server(handle, "127.0.0.1", lport)
        async with server:
            await server.serve_forever()

    asyncio.run(main())


def unix_forwarder(local: str, remote: str) -> None:
    async def pipe(r, w):
        try:
            while data := await r.read(65536):
                w.write(data)
                await w.drain()
        except Exception:
            pass
        finally:
            w.close()

    async def handle(cr, cw):
        try:
            ur, uw = await asyncio.open_unix_connection(remote)
        except Exception:
            cw.close()
            return
        await asyncio.gather(pipe(cr, uw), pipe(ur, cw))

    async def main():
        server = await asyncio.start_unix_server(handle, local)
        os.chmod(local, 0o600)
        async with server:
            await server.serve_forever()

    asyncio.run(main())


def tag(fwd: str) -> str:
    """The forward's name beside the ControlPath: its local port, or a hash of its local socket."""
    first = fwd.split(":")[0]
    if first.startswith("/"):
        import hashlib
        return "u" + hashlib.sha1(first.encode()).hexdigest()[:12]
    return fwd.split(":")[1]


def main() -> int:
    args = sys.argv[1:]
    if args and args[0] == "--forwarder":
        forwarder(int(args[1]), args[2], int(args[3]))
        return 0
    if args and args[0] == "--unix-forwarder":
        unix_forwarder(args[1], args[2])
        return 0
    opts, op, fwd, rest = {}, None, None, []
    i = 0
    while i < len(args):
        a = args[i]
        if a == "-o":
            k, _, v = args[i + 1].partition("=")
            # ssh drops the quotes around a quoted value (Talaria quotes ControlPath).
            opts[k] = v[1:-1] if len(v) >= 2 and v[0] == v[-1] == '"' else v
            i += 2
        elif a == "-O":
            op = args[i + 1]
            i += 2
        elif a == "-L":
            fwd = args[i + 1]
            i += 2
        elif a == "--":
            rest = args[i + 1:]
            break
        else:
            rest = args[i:]
            break
    fail = os.environ.get("FAKE_SSH_FAIL")
    if fail:
        sys.stderr.write({
            "auth": "me@lab: Permission denied (publickey).\n",
            "hostkey": "Host key verification failed.\n",
            "unreachable": "ssh: connect to host lab port 22: Operation timed out\n",
        }[fail])
        return 255
    control = opts.get("ControlPath", "/tmp/fake-ssh-cm")
    if op == "forward" and fwd.startswith("/"):
        local, remote = fwd.split(":", 1)
        p = subprocess.Popen([sys.executable, __file__, "--unix-forwarder", local, remote],
                             start_new_session=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        with open(f"{control}.fwd.{tag(fwd)}", "w") as f:
            f.write(str(p.pid))
        for _ in range(100):
            if os.path.exists(local):
                return 0
            time.sleep(0.05)
        return 1
    if op == "forward":
        lport, rhost, rport = fwd.split(":")[1:4] if fwd.count(":") == 3 else fwd.split(":")
        p = subprocess.Popen([sys.executable, __file__, "--forwarder", lport, rhost, rport],
                             start_new_session=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        with open(f"{control}.fwd.{lport}", "w") as f:
            f.write(str(p.pid))
        for _ in range(100):
            with socket.socket() as s:
                if s.connect_ex(("127.0.0.1", int(lport))) == 0:
                    return 0
            time.sleep(0.05)
        return 1
    if op in ("cancel", "exit"):
        pattern = f"{control}.fwd.{tag(fwd)}" if op == "cancel" and fwd else f"{control}.fwd.*"
        for path in glob.glob(pattern):
            try:
                os.kill(int(open(path).read()), signal.SIGTERM)
            except (OSError, ValueError):
                pass
            os.unlink(path)
        return 0
    if op:
        return 0
    if len(rest) < 2:
        sys.stderr.write("fake_ssh: no command\n")
        return 255
    # stdin passes through, as with ssh (the REST ticket process reads its requests from it).
    return subprocess.call(["/bin/sh", "-c", " ".join(rest[1:])])


if __name__ == "__main__":
    sys.exit(main())

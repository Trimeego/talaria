"""``hermes artifacts``: the command line for scripts, Claude Code and other tools outside a Hermes session.

  hermes [-p PROFILE] artifacts create --title T --file page.html [--data data.json]
  hermes artifacts update ID --file page.html [--base-version N]
  hermes artifacts set-data ID --file data.json     (or --file - for standard input)
  hermes artifacts cat ID [--data]                  (print the current page, or its data)
  hermes artifacts list | show ID | pin ID | unpin ID | rm ID
  hermes artifacts guide                            (how to make one: the sandbox, dashboards, limits)
"""

from __future__ import annotations

import json
import os
import sys
from pathlib import Path

from .store import StoreError, kind_for


def setup(parser):
    subs = parser.add_subparsers(dest="artifacts_command")
    c = subs.add_parser("create", help="Save a file as a new artifact")
    c.add_argument("--title", required=True)
    c.add_argument("--file", required=True, help=".html, .md or .pdf")
    c.add_argument("--data", help="JSON file the page reads as window.artifactData")
    u = subs.add_parser("update", help="Save a new version of an artifact's page or document")
    u.add_argument("id")
    u.add_argument("--file", required=True)
    u.add_argument("--base-version", type=int)
    d = subs.add_parser("set-data", help="Replace an artifact's data")
    d.add_argument("id")
    d.add_argument("--file", required=True, help="JSON file, or - for standard input")
    k = subs.add_parser("cat", help="Print an artifact's current page or document (or its data)")
    k.add_argument("id")
    k.add_argument("--data", action="store_true", help="Print the data as JSON instead")
    subs.add_parser("guide", help="How to make an artifact: the sandbox, dashboards and limits")
    subs.add_parser("list", help="List artifacts")
    s = subs.add_parser("show", help="Print an artifact's details")
    s.add_argument("id")
    for name in ("pin", "unpin", "rm"):
        p = subs.add_parser(name)
        p.add_argument("id")
    for p in (c, u, d, s):
        p.add_argument("--json", action="store_true", help="Print JSON")


def _read_json(path: str):
    text = sys.stdin.read() if path == "-" else Path(path).read_text(encoding="utf-8")
    return json.loads(text)


def _print(row: dict, as_json: bool) -> None:
    if as_json:
        print(json.dumps(row))
    else:
        print(f"{row['id']}  v{row['version']}  {row['kind']}  {row['title']}")


def run(args, store_factory) -> int:
    cmd = getattr(args, "artifacts_command", None)
    store = store_factory()
    try:
        if cmd == "create":
            kind = kind_for(args.file)
            if kind is None:
                raise StoreError("the file must be .html, .md or .pdf")
            content = Path(args.file).read_bytes()
            data = _read_json(args.data) if args.data else None
            row = store.create(title=args.title, kind=kind, content=content, data=data,
                               cwd=os.getcwd(), source="cli")
            _print(row, args.json)
        elif cmd == "update":
            row = store.update(args.id, base_version=args.base_version, content=Path(args.file).read_bytes())
            _print(row, args.json)
        elif cmd == "set-data":
            row = store.set_data(args.id, _read_json(args.file))
            _print(row, args.json)
        elif cmd == "list":
            for row in store.changes(0)["artifacts"]:
                pin = "  pinned" if row["pinned"] else ""
                print(f"{row['id']}  v{row['version']}  {row['kind']}  {row['title']}{pin}")
        elif cmd == "show":
            got = store.get(args.id)
            row = dict(got["artifact"], versions=got["versions"])
            print(json.dumps(row, indent=None if args.json else 2))
        elif cmd == "cat":
            got = store.get(args.id)
            if args.data:
                print(json.dumps(got["data"], indent=2))
            elif got["artifact"]["kind"] == "pdf":
                raise StoreError("a PDF cannot be printed as text")
            else:
                sys.stdout.write(got["content"].decode("utf-8"))
        elif cmd == "guide":
            from .guide import GUIDE
            print(GUIDE)
        elif cmd in ("pin", "unpin"):
            _print(store.set_pinned(args.id, cmd == "pin"), False)
        elif cmd == "rm":
            store.delete(args.id)
            print("deleted")
        else:
            print(__doc__.strip())
            return 2
        return 0
    except (StoreError, OSError, ValueError) as e:
        print(f"error: {e}", file=sys.stderr)
        return 1

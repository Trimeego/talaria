"""``hermes artifacts``: the command line for scripts, Claude Code and other tools outside a Hermes session.

  hermes [-p PROFILE] artifacts create --title T --file page.html [--data data.json]
  hermes artifacts update ID --file page.html [--base-version N]
  hermes artifacts set-data ID --file data.json [--base-data-version N]   (or --file - for standard input)
  hermes artifacts patch-data ID --file changes.json   (small changes that keep what the user changed)
  hermes artifacts user-changes ID [--since N]   (what the user changed from the page)
  hermes artifacts cat ID [--data]                  (print the current page, or its data)
  hermes artifacts list | show ID | pin ID | unpin ID | rm ID
  hermes artifacts guide                            (how to make one: the sandbox, dashboards, limits)
"""

from __future__ import annotations

import json
import os
import sys
from pathlib import Path

from .store import StoreError, UserChanged, kind_for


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
    d.add_argument("--base-data-version", type=int, help="The data version this data is based on")
    pd = subs.add_parser("patch-data", help="Change part of an artifact's data")
    pd.add_argument("id")
    pd.add_argument("--file", required=True, help="JSON list of changes, or - for standard input")
    uc = subs.add_parser("user-changes", help="What the user changed from the page")
    uc.add_argument("id")
    uc.add_argument("--since", type=int, default=0, help="Only changes after this data version")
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
    for p in (c, u, d, pd, s):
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
                               cwd=os.getcwd(), source="cli", actor="cli")
            _print(row, args.json)
        elif cmd == "update":
            row = store.update(args.id, base_version=args.base_version, content=Path(args.file).read_bytes())
            _print(row, args.json)
        elif cmd == "set-data":
            row = store.set_data(args.id, _read_json(args.file), base_data_version=args.base_data_version,
                                 actor="cli")
            _print(row, args.json)
        elif cmd == "patch-data":
            row, _data = store.patch_data(args.id, _read_json(args.file), actor="cli")
            _print(row, args.json)
        elif cmd == "user-changes":
            print(json.dumps(store.user_changes(args.id, args.since), indent=2))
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
    except UserChanged as e:
        print(f"error: {e}", file=sys.stderr)
        print(json.dumps({"user_changes": e.changes}, indent=2), file=sys.stderr)
        return 1
    except (StoreError, OSError, ValueError) as e:
        print(f"error: {e}", file=sys.stderr)
        return 1

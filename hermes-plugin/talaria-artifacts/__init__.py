"""talaria-artifacts: versioned artifacts any model, scheduled task or script can make, for Talaria to show.

Model tools (``artifact_*``), plugin RPC methods for Talaria (``plugin.talaria-artifacts.*``) and a
``hermes artifacts`` command line, all over one per-profile store (``store.py``). Never logs titles,
content or data.
"""

from __future__ import annotations

import base64
import json
import logging
import os
from pathlib import Path
from typing import Any

from .store import KINDS, Store, StoreError, kind_for

logger = logging.getLogger(__name__)

PLUGIN = "talaria-artifacts"
TOOLSET = "talaria_artifacts"

HTML_GUIDE = (
    "HTML artifacts open in Talaria in a sandbox with NO network: write one self-contained file (inline CSS "
    "and JS; no CDN links, fetch or external images). For charts add <script src=\"talaria:chart.js\"></script> "
    "(Chart.js 4, bundled by Talaria). For a dashboard that will be refreshed, keep the numbers out of the page: "
    "pass them as `data` and draw from `window.artifactData`, redrawing on "
    "`window.addEventListener('artifactdata', e => draw(e.detail))`, so a refresh only calls artifact_set_data. "
    "Honour prefers-color-scheme for light and dark."
)

CREATE = {
    "name": "artifact_create",
    "description": (
        "Save a document, report or dashboard as a Talaria artifact the user can open beside the chat, pin, "
        "and come back to. Use it when the user asks for a dashboard, report, page, chart, tracker or "
        "document to keep, or says 'make this an artifact'; do not use it for short answers. Kinds: html "
        "(interactive page), markdown, or pdf (pdf only from `path`). Give `content`, or `path` to a file "
        "in the working folder. " + HTML_GUIDE + " Returns the artifact's id and version; tell the user "
        "its title, not the id."
    ),
    "parameters": {
        "type": "object",
        "properties": {
            "title": {"type": "string", "description": "Short title shown in Talaria"},
            "kind": {"type": "string", "enum": list(KINDS),
                     "description": "html, markdown or pdf; taken from the file name when `path` is given"},
            "content": {"type": "string", "description": "The whole page or document (html or markdown)"},
            "path": {"type": "string", "description": "A file in the working folder to save instead of content"},
            "data": {"description": "Optional JSON object or array the page reads as window.artifactData"},
        },
        "required": ["title"],
    },
}

UPDATE = {
    "name": "artifact_update",
    "description": (
        "Change an existing artifact's page or document, making a new version. Prefer `edits` (each "
        "old_text must occur exactly once in the current version) over resending everything; `content` "
        "replaces it whole. `base_version` must be the version you last read or made. To refresh a "
        "dashboard's numbers use artifact_set_data instead."
    ),
    "parameters": {
        "type": "object",
        "properties": {
            "id": {"type": "string"},
            "base_version": {"type": "integer"},
            "edits": {"type": "array", "items": {"type": "object", "properties": {
                "old_text": {"type": "string"}, "new_text": {"type": "string"}},
                "required": ["old_text", "new_text"]}},
            "content": {"type": "string"},
            "title": {"type": "string"},
        },
        "required": ["id", "base_version"],
    },
}

SET_DATA = {
    "name": "artifact_set_data",
    "description": (
        "Replace an artifact's data (the JSON its page reads as window.artifactData) without changing the "
        "page. This is how a scheduled task keeps a dashboard current: gather the latest numbers, then call "
        "this with the same shape the page already draws."
    ),
    "parameters": {
        "type": "object",
        "properties": {"id": {"type": "string"}, "data": {"description": "JSON object or array"}},
        "required": ["id", "data"],
    },
}

LIST = {
    "name": "artifact_list",
    "description": "List this profile's Talaria artifacts: id, title, kind, version and when each changed.",
    "parameters": {"type": "object", "properties": {}},
}

READ = {
    "name": "artifact_read",
    "description": "Read an artifact's current page or document (html or markdown) and its data, before editing it.",
    "parameters": {"type": "object", "properties": {"id": {"type": "string"}}, "required": ["id"]},
}


def _store() -> Store:
    from plugins.plugin_storage import plugin_db
    return Store(lambda: plugin_db(PLUGIN))


def _ok(**kw) -> str:
    return json.dumps({"ok": True, **kw})


def _err(msg: str) -> str:
    return json.dumps({"ok": False, "error": msg})


def _summary(row: dict) -> dict:
    return {k: row[k] for k in ("id", "title", "kind", "version", "data_version", "updated", "pinned")}


def _session_cwd() -> str:
    try:
        from agent.runtime_cwd import resolve_agent_cwd
        return str(resolve_agent_cwd())
    except Exception:  # no session bound (a command-line call)
        return ""


def _read_file(path: str, cwd: str) -> tuple[bytes, str]:
    """A file the model named, confined to the session folder and to what Hermes's file tools may read."""
    from agent.file_safety import get_read_block_error
    base = Path(cwd).resolve() if cwd else None
    p = Path(os.path.expanduser(path))
    if not p.is_absolute():
        if base is None:
            raise StoreError("a relative path needs a working folder")
        p = base / p
    p = p.resolve()
    if base is not None and base != p and base not in p.parents:
        raise StoreError("the file must be inside the working folder")
    if err := get_read_block_error(str(p)):
        raise StoreError(err)
    if not p.is_file():
        raise StoreError("no such file")
    kind = kind_for(p.name)
    if kind is None:
        raise StoreError("the file must be .html, .md or .pdf")
    return p.read_bytes(), kind


def _source(ctx) -> str:
    try:
        run = ctx.current_cron_execution()
    except Exception:
        run = None
    if run is not None:
        return f"task:{run.job_name or run.job_id}"
    return "session"


def register(ctx):
    store = _store

    def t_create(args: dict, session_id: str = "", **_kw) -> str:
        try:
            cwd = _session_cwd()
            kind = args.get("kind")
            content: Any = args.get("content")
            if args.get("path"):
                content, file_kind = _read_file(str(args["path"]), cwd)
                kind = kind or file_kind
            if kind == "pdf" and not args.get("path"):
                raise StoreError("a PDF artifact comes from `path`")
            row = store().create(title=args.get("title"), kind=kind or "html", content=content,
                                 data=args.get("data"), cwd=cwd, session_id=session_id or "", source=_source(ctx))
            return _ok(**_summary(row))
        except StoreError as e:
            return _err(str(e))

    def t_update(args: dict, **_kw) -> str:
        try:
            row = store().update(args.get("id", ""), base_version=args.get("base_version"),
                                 content=args.get("content"), edits=args.get("edits"), title=args.get("title"))
            return _ok(**_summary(row))
        except (StoreError, ValueError) as e:
            return _err(str(e))

    def t_set_data(args: dict, **_kw) -> str:
        try:
            row = store().set_data(args.get("id", ""), args.get("data"))
            return _ok(**_summary(row))
        except StoreError as e:
            return _err(str(e))

    def t_list(args: dict, **_kw) -> str:
        return _ok(artifacts=[_summary(r) for r in store().changes(0)["artifacts"]])

    def t_read(args: dict, **_kw) -> str:
        try:
            got = store().get(args.get("id", ""))
            if got["artifact"]["kind"] == "pdf":
                return _ok(**_summary(got["artifact"]), note="a PDF cannot be read as text")
            return _ok(**_summary(got["artifact"]), content=got["content"].decode("utf-8"), data=got["data"])
        except StoreError as e:
            return _err(str(e))

    for schema, handler in ((CREATE, t_create), (UPDATE, t_update), (SET_DATA, t_set_data),
                            (LIST, t_list), (READ, t_read)):
        ctx.register_tool(name=schema["name"], toolset=TOOLSET, schema=schema, handler=handler)

    # --- RPC methods for Talaria (plugin.talaria-artifacts.<name>) ---------------------------------

    def _wrap(fn):
        def handler(params, *, session_id=None, **_kw):
            try:
                return fn(params if isinstance(params, dict) else {})
            except StoreError as e:
                return {"ok": False, "error": str(e)}
        return handler

    def r_list(p):
        return {"ok": True, **store().changes(int(p.get("since") or 0))}

    def r_get(p):
        got = store().get(str(p.get("id", "")), p.get("version"), p.get("data_version"))
        raw = got.pop("content")
        if got["artifact"]["kind"] == "pdf":
            got["content_b64"] = base64.b64encode(raw).decode("ascii")
        else:
            got["content"] = raw.decode("utf-8")
        return {"ok": True, **got}

    def r_pin(p):
        return {"ok": True, "artifact": store().set_pinned(str(p.get("id", "")), bool(p.get("pinned")))}

    def r_delete(p):
        store().delete(str(p.get("id", "")))
        return {"ok": True}

    def r_rename(p):
        return {"ok": True, "artifact": store().update(str(p.get("id", "")), title=p.get("title"))}

    for name, fn in (("list", r_list), ("get", r_get), ("pin", r_pin), ("delete", r_delete),
                     ("rename", r_rename)):
        ctx.register_rpc(name, _wrap(fn))

    from . import cli
    ctx.register_cli_command(name="artifacts", help="Make and manage Talaria artifacts",
                             setup_fn=cli.setup, handler_fn=lambda a: cli.run(a, store))

"""The artifact store: one SQLite database per profile (``plugin_db``), shared by the gateway's tools and
RPC methods, the ``hermes artifacts`` command line and scheduled runs, which may be separate processes.

Every change takes the next store revision, so a reader asks for "everything after revision N" and gets
changed artifacts and deletions (tombstones) alike. Content versions and data versions are kept apart:
a dashboard's page rarely changes, its data often. Nothing here logs titles, content or data.

Data is shared by the page and agents (ADR 0016 amendment, interactive artifacts): a person's changes
come from the page through Talaria as small changes (``patch_data``, actor ``user``), agents make the
same kind of change, and every data change is logged with who made it, so an agent learns what the
person changed and a whole replacement cannot silently undo it. An artifact may also declare actions:
fixed prompts its page can ask Talaria to run in a background session, after the person allows it.
"""

from __future__ import annotations

import json
import re
import secrets
import sqlite3
import time
from typing import Any, Callable, Optional

KINDS = ("html", "markdown", "pdf")
MAX_CONTENT = 8 * 1024 * 1024
MAX_DATA = 2 * 1024 * 1024
MAX_TITLE = 200
KEEP_VERSIONS = 50
KEEP_CHANGES = 200
KEEP_RUNS = 200
ID_RE = re.compile(r"^a_[0-9a-f]{12}$")
ACTORS = ("user", "agent", "task", "cli")
MAX_OPS = 200
MAX_OPS_BYTES = 256 * 1024
MAX_DEPTH = 32
MAX_ACTIONS = 8
MAX_PROMPT = 4000
ACTION_NAME_RE = re.compile(r"^[a-z][a-z0-9-]{0,39}$")
PARAM_NAME_RE = re.compile(r"^[a-z][a-z0-9_]{0,39}$")
PARAM_TYPES = ("string", "number", "integer", "boolean")

_SCHEMA = """
CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS artifacts (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    kind TEXT NOT NULL,
    version INTEGER NOT NULL,
    data_version INTEGER NOT NULL DEFAULT 0,
    created REAL NOT NULL,
    updated REAL NOT NULL,
    data_updated REAL,
    cwd TEXT NOT NULL DEFAULT '',
    session_id TEXT NOT NULL DEFAULT '',
    source TEXT NOT NULL DEFAULT '',
    pinned INTEGER NOT NULL DEFAULT 0,
    deleted INTEGER NOT NULL DEFAULT 0,
    revision INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS versions (
    id TEXT NOT NULL,
    version INTEGER NOT NULL,
    content BLOB NOT NULL,
    created REAL NOT NULL,
    PRIMARY KEY (id, version)
);
CREATE TABLE IF NOT EXISTS data (
    id TEXT NOT NULL,
    version INTEGER NOT NULL,
    json TEXT NOT NULL,
    created REAL NOT NULL,
    PRIMARY KEY (id, version)
);
CREATE TABLE IF NOT EXISTS data_changes (
    id TEXT NOT NULL,
    data_version INTEGER NOT NULL,
    actor TEXT NOT NULL,
    ops TEXT,
    created REAL NOT NULL,
    page_version INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (id, data_version)
);
CREATE TABLE IF NOT EXISTS runs (
    id TEXT NOT NULL,
    page_version INTEGER NOT NULL,
    action TEXT NOT NULL,
    session_id TEXT NOT NULL DEFAULT '',
    created REAL NOT NULL
);
CREATE INDEX IF NOT EXISTS runs_id ON runs (id, created);
CREATE TABLE IF NOT EXISTS last_changes (
    id TEXT NOT NULL,
    actor TEXT NOT NULL,
    at REAL NOT NULL,
    PRIMARY KEY (id, actor)
);
CREATE INDEX IF NOT EXISTS artifacts_revision ON artifacts (revision);
"""

_COLUMNS = ("id", "title", "kind", "version", "data_version", "created", "updated", "data_updated",
            "cwd", "session_id", "source", "pinned", "deleted", "revision")


class StoreError(Exception):
    """A refusal the caller shows as is (no content in the message)."""


class UserChanged(StoreError):
    """A whole replacement of the data would undo what the person changed since: ``changes`` lists it."""

    def __init__(self, msg: str, changes: list):
        super().__init__(msg)
        self.changes = changes


# --- data changes ------------------------------------------------------------------------------
#
# A change is {"op": "set" | "remove" | "append" | "merge", "path": [...], "value": ...}. A path step is
# an object key (string), an array index (integer) or a selector {"<key>": <value>} picking the one array
# item whose <key> equals <value> (so "the item with id t3", not "the third item", which moves).


def _is_selector(step: Any) -> bool:
    return (isinstance(step, dict) and len(step) == 1
            and isinstance(next(iter(step.values())), (str, int, float, bool))
            and isinstance(next(iter(step)), str))


def _step(node: Any, step: Any, where: str) -> Any:
    """The child of ``node`` at ``step`` (its key or index in ``node`` comes from ``_locate``)."""
    return node[_locate(node, step, where)]


def _locate(node: Any, step: Any, where: str):
    if isinstance(step, str):
        if not isinstance(node, dict):
            raise StoreError(f"{where}: {step!r} names a key, but this is not an object")
        if step not in node:
            raise StoreError(f"{where}: no key {step!r}")
        return step
    if isinstance(step, bool):
        raise StoreError(f"{where}: a path step cannot be true or false")
    if isinstance(step, int):
        if not isinstance(node, list):
            raise StoreError(f"{where}: an index needs an array")
        if not -len(node) <= step < len(node):
            raise StoreError(f"{where}: index {step} is past the end")
        return step % len(node)
    if _is_selector(step):
        if not isinstance(node, list):
            raise StoreError(f"{where}: a selector needs an array")
        (key, value), = step.items()
        hits = [i for i, item in enumerate(node) if isinstance(item, dict) and item.get(key) == value
                and type(item.get(key)) is type(value)]
        if len(hits) != 1:
            raise StoreError(f"{where}: {len(hits)} items have {key} = {value!r}; it must be one")
        return hits[0]
    raise StoreError(f"{where}: a path step is a key, an index or {{\"key\": value}}")


def check_ops(ops: Any) -> list:
    """The changes as a list, or a refusal naming what is wrong (never the values)."""
    if isinstance(ops, str):
        try:
            ops = json.loads(ops)
        except ValueError as exc:
            raise StoreError("changes are not valid JSON") from exc
    if isinstance(ops, dict):
        ops = [ops]
    if not isinstance(ops, list) or not ops:
        raise StoreError("changes must be a non-empty list")
    if len(ops) > MAX_OPS:
        raise StoreError(f"at most {MAX_OPS} changes at once")
    if len(json.dumps(ops, ensure_ascii=False).encode("utf-8")) > MAX_OPS_BYTES:
        raise StoreError(f"changes are over {MAX_OPS_BYTES // 1024} KiB")
    for i, op in enumerate(ops):
        where = f"change {i + 1}"
        if not isinstance(op, dict) or op.get("op") not in ("set", "remove", "append", "merge"):
            raise StoreError(f"{where}: op must be set, remove, append or merge")
        path = op.get("path", [])
        if not isinstance(path, list) or len(path) > MAX_DEPTH:
            raise StoreError(f"{where}: path must be a list of at most {MAX_DEPTH} steps")
        if op["op"] in ("set", "remove") and not path:
            raise StoreError(f"{where}: {op['op']} needs a path (to replace everything, set the data)")
        if op["op"] != "remove" and "value" not in op:
            raise StoreError(f"{where}: {op['op']} needs a value")
        if op["op"] == "merge" and not isinstance(op.get("value"), dict):
            raise StoreError(f"{where}: merge needs an object value")
    return ops


def apply_ops(data: Any, ops: list) -> Any:
    """``data`` with ``ops`` applied, all or nothing (a copy; ``data`` is left alone)."""
    doc = json.loads(json.dumps(data if data is not None else {}))
    for i, op in enumerate(ops):
        where = f"change {i + 1}"
        path = op.get("path", [])
        kind = op["op"]
        if kind in ("append", "merge"):
            node = doc
            for step in path:
                node = _step(node, step, where)
            if kind == "append":
                if not isinstance(node, list):
                    raise StoreError(f"{where}: append needs an array")
                node.append(op["value"])
            else:
                if not isinstance(node, dict):
                    raise StoreError(f"{where}: merge needs an object")
                node.update(op["value"])
            continue
        parent = doc
        for step in path[:-1]:
            parent = _step(parent, step, where)
        last = path[-1]
        if kind == "set" and isinstance(last, str) and isinstance(parent, dict):
            parent[last] = op["value"]
            continue
        at = _locate(parent, last, where)
        if kind == "set":
            parent[at] = op["value"]
        else:
            del parent[at]
    return doc


def check_actions(actions: Any) -> list:
    """Declared actions, checked: [{name, title, prompt, params?: {name: {type, enum?, max_length?}}}]."""
    if isinstance(actions, str):
        try:
            actions = json.loads(actions)
        except ValueError as exc:
            raise StoreError("actions are not valid JSON") from exc
    if not isinstance(actions, list):
        raise StoreError("actions must be a list")
    if len(actions) > MAX_ACTIONS:
        raise StoreError(f"at most {MAX_ACTIONS} actions")
    out, names = [], set()
    for i, a in enumerate(actions):
        where = f"action {i + 1}"
        if not isinstance(a, dict):
            raise StoreError(f"{where} must be an object")
        name, title, prompt = a.get("name"), a.get("title"), a.get("prompt")
        if not isinstance(name, str) or not ACTION_NAME_RE.fullmatch(name):
            raise StoreError(f"{where}: name must be lowercase letters, digits and dashes")
        if name in names:
            raise StoreError(f"{where}: the name {name} is used twice")
        names.add(name)
        if not isinstance(title, str) or not title.strip() or len(title) > 80:
            raise StoreError(f"{where}: a title of at most 80 characters is required")
        if not isinstance(prompt, str) or not prompt.strip() or len(prompt) > MAX_PROMPT:
            raise StoreError(f"{where}: a prompt of at most {MAX_PROMPT} characters is required")
        params = a.get("params") or {}
        if not isinstance(params, dict) or len(params) > 10:
            raise StoreError(f"{where}: params must be an object of at most 10")
        clean = {}
        for pname, spec in params.items():
            if not PARAM_NAME_RE.fullmatch(pname) or not isinstance(spec, dict):
                raise StoreError(f"{where}: param {pname!r} needs a plain name and an object")
            ptype = spec.get("type", "string")
            if ptype not in PARAM_TYPES:
                raise StoreError(f"{where}: param {pname} type must be one of {', '.join(PARAM_TYPES)}")
            c = {"type": ptype}
            if "enum" in spec:
                enum = spec["enum"]
                if (not isinstance(enum, list) or not enum or len(enum) > 50
                        or not all(isinstance(v, (str, int, float)) and not isinstance(v, bool) for v in enum)):
                    raise StoreError(f"{where}: param {pname} enum must be up to 50 strings or numbers")
                c["enum"] = enum
            if ptype == "string":
                m = spec.get("max_length", 500)
                if not isinstance(m, int) or isinstance(m, bool) or not 1 <= m <= 2000:
                    raise StoreError(f"{where}: param {pname} max_length must be 1 to 2000")
                c["max_length"] = m
            if spec.get("required"):
                c["required"] = True
            clean[pname] = c
        out.append({"name": name, "title": " ".join(title.split()), "prompt": prompt, "params": clean})
    return out


def kind_for(name: str) -> Optional[str]:
    lower = name.lower()
    if lower.endswith((".html", ".htm")):
        return "html"
    if lower.endswith((".md", ".markdown")):
        return "markdown"
    if lower.endswith(".pdf"):
        return "pdf"
    return None


def _clean_title(title: Any) -> str:
    if not isinstance(title, str) or not title.strip():
        raise StoreError("a title is required")
    t = " ".join(title.split())
    return t[:MAX_TITLE]


def _encode(kind: str, content: Any) -> bytes:
    if kind == "pdf":
        if not isinstance(content, (bytes, bytearray)) or not bytes(content[:5]) == b"%PDF-":
            raise StoreError("a PDF artifact needs PDF bytes")
        raw = bytes(content)
    else:
        if isinstance(content, (bytes, bytearray)):
            try:
                content = bytes(content).decode("utf-8")
            except UnicodeDecodeError as exc:
                raise StoreError("content is not UTF-8 text") from exc
        if not isinstance(content, str) or not content.strip():
            raise StoreError("content is empty")
        raw = content.encode("utf-8")
    if len(raw) > MAX_CONTENT:
        raise StoreError(f"content is over {MAX_CONTENT // (1024 * 1024)} MiB")
    return raw


def _encode_data(data: Any) -> str:
    if isinstance(data, str):
        try:
            data = json.loads(data)
        except ValueError as exc:
            raise StoreError("data is not valid JSON") from exc
    if not isinstance(data, (dict, list)):
        raise StoreError("data must be a JSON object or array")
    text = json.dumps(data, separators=(",", ":"), ensure_ascii=False)
    if len(text.encode("utf-8")) > MAX_DATA:
        raise StoreError(f"data is over {MAX_DATA // (1024 * 1024)} MiB")
    return text


class Store:
    """Open per call: ``Store(connect)`` where ``connect()`` returns a fresh sqlite3 connection."""

    def __init__(self, connect: Callable[[], sqlite3.Connection]):
        self._connect = connect

    def _db(self) -> sqlite3.Connection:
        conn = self._connect()
        conn.executescript(_SCHEMA)
        cols = {r[1] for r in conn.execute("PRAGMA table_info(artifacts)")}
        if "actions" not in cols:
            conn.execute("ALTER TABLE artifacts ADD COLUMN actions TEXT NOT NULL DEFAULT ''")
            conn.commit()
        if conn.execute("SELECT 1 FROM meta WHERE key='last_changes_seeded'").fetchone() is None:
            # Stores from before 0.4.4: start from the change log they kept.
            with conn:
                conn.execute("INSERT OR IGNORE INTO last_changes(id, actor, at) "
                             "SELECT id, actor, MAX(created) FROM data_changes GROUP BY id, actor")
                conn.execute("INSERT OR IGNORE INTO meta(key, value) VALUES('last_changes_seeded', '1')")
        return conn

    @staticmethod
    def _log(conn, artifact_id: str, data_version: int, actor: str, ops: Optional[list], now: float,
             page_version: int = 1) -> None:
        conn.execute("INSERT OR REPLACE INTO data_changes(id, data_version, actor, ops, created, page_version) "
                     "VALUES(?,?,?,?,?,?)",
                     (artifact_id, data_version, actor if actor in ACTORS else "agent",
                      json.dumps(ops, ensure_ascii=False) if ops is not None else None, now, page_version))
        conn.execute("DELETE FROM data_changes WHERE id=? AND data_version<=?",
                     (artifact_id, data_version - KEEP_CHANGES))
        # Kept apart from the log, which a busy schedule would soon push the person's last change out of.
        conn.execute("INSERT INTO last_changes(id, actor, at) VALUES(?,?,?) "
                     "ON CONFLICT(id, actor) DO UPDATE SET at=excluded.at",
                     (artifact_id, actor if actor in ACTORS else "agent", now))

    @staticmethod
    def _last_changes(conn, artifact_id: str) -> dict:
        """When each kind of author (user, agent, task, cli) last changed the data."""
        return {a: t for a, t in conn.execute("SELECT actor, at FROM last_changes WHERE id=?", (artifact_id,))}

    @staticmethod
    def _actions(conn, artifact_id: str) -> list:
        r = conn.execute("SELECT actions FROM artifacts WHERE id=?", (artifact_id,)).fetchone()
        return json.loads(r[0]) if r and r[0] else []

    @staticmethod
    def _next_revision(conn: sqlite3.Connection) -> int:
        row = conn.execute("SELECT value FROM meta WHERE key='revision'").fetchone()
        rev = (int(row[0]) if row else 0) + 1
        conn.execute("INSERT INTO meta(key, value) VALUES('revision', ?) "
                     "ON CONFLICT(key) DO UPDATE SET value=excluded.value", (str(rev),))
        return rev

    @staticmethod
    def _row(r) -> dict:
        d = dict(zip(_COLUMNS, r))
        d["pinned"] = bool(d["pinned"])
        d["deleted"] = bool(d["deleted"])
        return d

    def _get_row(self, conn, artifact_id: str) -> dict:
        if not isinstance(artifact_id, str) or not ID_RE.fullmatch(artifact_id):
            raise StoreError("no such artifact")
        r = conn.execute(f"SELECT {', '.join(_COLUMNS)} FROM artifacts WHERE id=?", (artifact_id,)).fetchone()
        if r is None or r[_COLUMNS.index("deleted")]:
            raise StoreError("no such artifact")
        d = self._row(r)
        d["last_changes"] = self._last_changes(conn, artifact_id)
        return d

    @staticmethod
    def _prune(conn, table: str, artifact_id: str, keep_from: int) -> None:
        conn.execute(f"DELETE FROM {table} WHERE id=? AND version<?", (artifact_id, keep_from))

    # --- writes -------------------------------------------------------------------------------

    def create(self, *, title: Any, kind: str, content: Any, data: Any = None, cwd: str = "",
               session_id: str = "", source: str = "", actions: Any = None, actor: str = "agent") -> dict:
        if kind not in KINDS:
            raise StoreError(f"kind must be one of {', '.join(KINDS)}")
        title = _clean_title(title)
        actions_text = json.dumps(check_actions(actions), ensure_ascii=False) if actions else ""
        if actions_text and kind != "html":
            raise StoreError("only an html artifact can have actions")
        raw = _encode(kind, content)
        data_text = _encode_data(data) if data is not None else None
        now = time.time()
        conn = self._db()
        try:
            with conn:
                artifact_id = "a_" + secrets.token_hex(6)
                rev = self._next_revision(conn)
                conn.execute(
                    "INSERT INTO artifacts(id, title, kind, version, data_version, created, updated, data_updated,"
                    " cwd, session_id, source, revision, actions) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?)",
                    (artifact_id, title, kind, 1, 1 if data_text else 0, now, now, now if data_text else None,
                     cwd or "", session_id or "", source or "", rev, actions_text))
                conn.execute("INSERT INTO versions(id, version, content, created) VALUES(?,?,?,?)",
                             (artifact_id, 1, raw, now))
                if data_text:
                    conn.execute("INSERT INTO data(id, version, json, created) VALUES(?,?,?,?)",
                                 (artifact_id, 1, data_text, now))
                    self._log(conn, artifact_id, 1, actor, None, now)
                return self._get_row(conn, artifact_id)
        finally:
            conn.close()

    def update(self, artifact_id: str, *, base_version: Any = None, content: Any = None,
               edits: Any = None, title: Any = None, actions: Any = None) -> dict:
        """A new content version: whole ``content``, or ``edits`` ([{old_text, new_text}], each old_text
        found exactly once) against the current text. ``base_version`` must name the current version.
        New ``actions`` ([] removes them) make a new version too, so the person allows them again."""
        conn = self._db()
        try:
            with conn:
                row = self._get_row(conn, artifact_id)
                if base_version is not None and int(base_version) != row["version"]:
                    raise StoreError(f"version {base_version} is not current; the current version is "
                                     f"{row['version']}: read the artifact again")
                if content is None and edits is None and title is None and actions is None:
                    raise StoreError("nothing to change")
                new_actions = None
                if actions is not None:
                    new_actions = json.dumps(check_actions(actions), ensure_ascii=False) if actions else ""
                    if new_actions and row["kind"] != "html":
                        raise StoreError("only an html artifact can have actions")
                    if new_actions == conn.execute("SELECT actions FROM artifacts WHERE id=?",
                                                   (artifact_id,)).fetchone()[0]:
                        new_actions = None
                new_raw = None
                if edits is not None:
                    if row["kind"] == "pdf":
                        raise StoreError("a PDF cannot be edited as text")
                    current = conn.execute("SELECT content FROM versions WHERE id=? AND version=?",
                                           (artifact_id, row["version"])).fetchone()[0].decode("utf-8")
                    if not isinstance(edits, list) or not edits:
                        raise StoreError("edits must be a non-empty list")
                    for i, e in enumerate(edits):
                        old = e.get("old_text") if isinstance(e, dict) else None
                        new = e.get("new_text", "") if isinstance(e, dict) else None
                        if not isinstance(old, str) or not old or not isinstance(new, str):
                            raise StoreError(f"edit {i + 1} needs old_text and new_text")
                        n = current.count(old)
                        if n != 1:
                            raise StoreError(f"edit {i + 1}: old_text occurs {n} times; it must occur once")
                        current = current.replace(old, new, 1)
                    new_raw = _encode(row["kind"], current)
                elif content is not None:
                    new_raw = _encode(row["kind"], content)
                if new_raw is None and new_actions is not None:
                    new_raw = bytes(conn.execute("SELECT content FROM versions WHERE id=? AND version=?",
                                                 (artifact_id, row["version"])).fetchone()[0])
                now = time.time()
                rev = self._next_revision(conn)
                version = row["version"]
                if new_raw is not None:
                    version += 1
                    conn.execute("INSERT INTO versions(id, version, content, created) VALUES(?,?,?,?)",
                                 (artifact_id, version, new_raw, now))
                    self._prune(conn, "versions", artifact_id, version - KEEP_VERSIONS + 1)
                new_title = _clean_title(title) if title is not None else row["title"]
                conn.execute("UPDATE artifacts SET title=?, version=?, updated=?, revision=? WHERE id=?",
                             (new_title, version, now, rev, artifact_id))
                if new_actions is not None:
                    conn.execute("UPDATE artifacts SET actions=? WHERE id=?", (new_actions, artifact_id))
                return self._get_row(conn, artifact_id)
        finally:
            conn.close()

    def _user_changes(self, conn, artifact_id: str, after: int, limit: int = 20) -> list:
        rows = conn.execute(
            "SELECT data_version, ops, created FROM data_changes WHERE id=? AND actor='user' AND data_version>? "
            "ORDER BY data_version DESC LIMIT ?", (artifact_id, after, limit)).fetchall()
        return [{"data_version": v, "at": c, "changes": json.loads(o) if o else None} for v, o, c in reversed(rows)]

    def set_data(self, artifact_id: str, data: Any, *, base_data_version: Any = None, actor: str = "agent") -> dict:
        """Replaces the data. Refused (``UserChanged``) when the person changed it since ``base_data_version``,
        or, with no base, since an agent last wrote it: read it and change it instead, so their changes stay."""
        text = _encode_data(data)
        conn = self._db()
        try:
            with conn:
                row = self._get_row(conn, artifact_id)
                if base_data_version is not None:
                    try:
                        after = int(base_data_version)
                    except (TypeError, ValueError) as exc:
                        raise StoreError("base_data_version must be a number") from exc
                else:
                    r = conn.execute("SELECT MAX(data_version) FROM data_changes WHERE id=? AND actor!='user'",
                                     (artifact_id,)).fetchone()
                    after = r[0] or 0
                if actor != "user":
                    theirs = self._user_changes(conn, artifact_id, after)
                    if theirs:
                        raise UserChanged(
                            "the user changed this artifact's data since you last read it (see user_changes); "
                            "read it again and make your change with artifact_patch_data, or pass the current "
                            "data_version as base_data_version after merging their changes", theirs)
                return self._write_data(conn, row, text, actor, None)
        finally:
            conn.close()

    def _write_data(self, conn, row: dict, text: str, actor: str, ops: Optional[list]) -> dict:
        artifact_id = row["id"]
        now = time.time()
        version = row["data_version"] + 1
        rev = self._next_revision(conn)
        conn.execute("INSERT INTO data(id, version, json, created) VALUES(?,?,?,?)",
                     (artifact_id, version, text, now))
        self._prune(conn, "data", artifact_id, version - KEEP_VERSIONS + 1)
        self._log(conn, artifact_id, version, actor, ops, now, row["version"])
        conn.execute("UPDATE artifacts SET data_version=?, data_updated=?, revision=? WHERE id=?",
                     (version, now, rev, artifact_id))
        return self._get_row(conn, artifact_id)

    def patch_data(self, artifact_id: str, ops: Any, *, actor: str = "agent") -> tuple:
        """Applies small changes to the current data (all or nothing); returns (row, new data)."""
        ops = check_ops(ops)
        conn = self._db()
        try:
            with conn:
                row = self._get_row(conn, artifact_id)
                cur = conn.execute("SELECT json FROM data WHERE id=? AND version=?",
                                   (artifact_id, row["data_version"])).fetchone() if row["data_version"] else None
                data = apply_ops(json.loads(cur[0]) if cur else {}, ops)
                text = _encode_data(data)
                return self._write_data(conn, row, text, actor, ops), data
        finally:
            conn.close()

    def user_changes(self, artifact_id: str, since: Any = 0, limit: int = 20) -> list:
        """The person's latest data changes after data version ``since``, oldest first."""
        conn = self._db()
        try:
            self._get_row(conn, artifact_id)
            return self._user_changes(conn, artifact_id, int(since or 0), limit)
        finally:
            conn.close()

    def set_pinned(self, artifact_id: str, pinned: bool) -> dict:
        conn = self._db()
        try:
            with conn:
                row = self._get_row(conn, artifact_id)
                if row["pinned"] == bool(pinned):
                    return row
                rev = self._next_revision(conn)
                conn.execute("UPDATE artifacts SET pinned=?, revision=? WHERE id=?",
                             (1 if pinned else 0, rev, artifact_id))
                return self._get_row(conn, artifact_id)
        finally:
            conn.close()

    def delete(self, artifact_id: str) -> None:
        """Leaves a tombstone row (so readers learn of it) and drops every version."""
        conn = self._db()
        try:
            with conn:
                self._get_row(conn, artifact_id)
                rev = self._next_revision(conn)
                conn.execute("UPDATE artifacts SET deleted=1, pinned=0, revision=? WHERE id=?", (rev, artifact_id))
                conn.execute("DELETE FROM versions WHERE id=?", (artifact_id,))
                conn.execute("DELETE FROM data WHERE id=?", (artifact_id,))
                conn.execute("DELETE FROM data_changes WHERE id=?", (artifact_id,))
                conn.execute("DELETE FROM runs WHERE id=?", (artifact_id,))
                conn.execute("DELETE FROM last_changes WHERE id=?", (artifact_id,))
        finally:
            conn.close()

    def record_run(self, artifact_id: str, *, page_version: Any, action: str, session_id: str = "") -> None:
        """Notes a background session Talaria started for one of the page's actions (for its activity log)."""
        if not isinstance(action, str) or not ACTION_NAME_RE.fullmatch(action):
            raise StoreError("no such action")
        conn = self._db()
        try:
            with conn:
                self._get_row(conn, artifact_id)
                conn.execute("INSERT INTO runs(id, page_version, action, session_id, created) VALUES(?,?,?,?,?)",
                             (artifact_id, int(page_version or 0), action, str(session_id or "")[:100],
                              time.time()))
                conn.execute("DELETE FROM runs WHERE id=? AND rowid NOT IN (SELECT rowid FROM runs WHERE id=? "
                             "ORDER BY created DESC LIMIT ?)", (artifact_id, artifact_id, KEEP_RUNS))
        finally:
            conn.close()

    def activity(self, artifact_id: str, page_version: Any = None) -> dict:
        """What happened while one version of the page (default current) was live: every data change, with
        who made it and the paths it touched (no values), and every session started for an action."""
        conn = self._db()
        try:
            row = self._get_row(conn, artifact_id)
            v = int(page_version) if page_version is not None else row["version"]
            changes = []
            for dv, actor, ops, at in conn.execute(
                    "SELECT data_version, actor, ops, created FROM data_changes WHERE id=? AND page_version=? "
                    "ORDER BY data_version DESC LIMIT 200", (artifact_id, v)):
                parsed = json.loads(ops) if ops else None
                changes.append({"data_version": dv, "actor": actor, "at": at,
                                "replaced": parsed is None,
                                "ops": [{"op": o.get("op"), "path": o.get("path", [])} for o in parsed or []]})
            runs = [{"action": a, "session_id": s, "at": c} for a, s, c in conn.execute(
                "SELECT action, session_id, created FROM runs WHERE id=? AND page_version=? "
                "ORDER BY created DESC LIMIT 200", (artifact_id, v))]
            return {"page_version": v, "changes": changes, "runs": runs}
        finally:
            conn.close()

    # --- reads --------------------------------------------------------------------------------

    def revision(self) -> int:
        conn = self._db()
        try:
            row = conn.execute("SELECT value FROM meta WHERE key='revision'").fetchone()
            return int(row[0]) if row else 0
        finally:
            conn.close()

    def changes(self, since: int = 0) -> dict:
        """``{revision, artifacts}``: every artifact changed after ``since``, deleted ones as tombstones
        (``deleted: true``); with ``since`` 0, the live ones only."""
        conn = self._db()
        try:
            row = conn.execute("SELECT value FROM meta WHERE key='revision'").fetchone()
            rev = int(row[0]) if row else 0
            since = max(0, int(since or 0))
            q = f"SELECT {', '.join(_COLUMNS)} FROM artifacts WHERE revision>?"
            if since == 0:
                q += " AND deleted=0"
            rows = [self._row(r) for r in conn.execute(q + " ORDER BY updated DESC", (since,))]
            for d in rows:
                if not d["deleted"]:
                    d["last_changes"] = self._last_changes(conn, d["id"])
            return {"revision": rev, "artifacts": rows}
        finally:
            conn.close()

    def get(self, artifact_id: str, version: Any = None, data_version: Any = None) -> dict:
        """The artifact with one content version (default current) and one data version (default current)."""
        conn = self._db()
        try:
            row = self._get_row(conn, artifact_id)
            v = int(version) if version is not None else row["version"]
            c = conn.execute("SELECT content FROM versions WHERE id=? AND version=?", (artifact_id, v)).fetchone()
            if c is None:
                raise StoreError(f"version {v} is not kept")
            dv = int(data_version) if data_version is not None else row["data_version"]
            d = conn.execute("SELECT json FROM data WHERE id=? AND version=?", (artifact_id, dv)).fetchone() \
                if dv else None
            versions = [r[0] for r in conn.execute(
                "SELECT version FROM versions WHERE id=? ORDER BY version", (artifact_id,))]
            return {"artifact": row, "version": v, "content": bytes(c[0]), "data_version": dv if d else 0,
                    "data": json.loads(d[0]) if d else None, "versions": versions,
                    "actions": self._actions(conn, artifact_id)}
        finally:
            conn.close()

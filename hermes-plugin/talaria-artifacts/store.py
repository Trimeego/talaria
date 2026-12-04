"""The artifact store: one SQLite database per profile (``plugin_db``), shared by the gateway's tools and
RPC methods, the ``hermes artifacts`` command line and scheduled runs, which may be separate processes.

Every change takes the next store revision, so a reader asks for "everything after revision N" and gets
changed artifacts and deletions (tombstones) alike. Content versions and data versions are kept apart:
a dashboard's page rarely changes, its data often. Nothing here logs titles, content or data.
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
ID_RE = re.compile(r"^a_[0-9a-f]{12}$")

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
CREATE INDEX IF NOT EXISTS artifacts_revision ON artifacts (revision);
"""

_COLUMNS = ("id", "title", "kind", "version", "data_version", "created", "updated", "data_updated",
            "cwd", "session_id", "source", "pinned", "deleted", "revision")


class StoreError(Exception):
    """A refusal the caller shows as is (no content in the message)."""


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
        return conn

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
        return self._row(r)

    @staticmethod
    def _prune(conn, table: str, artifact_id: str, keep_from: int) -> None:
        conn.execute(f"DELETE FROM {table} WHERE id=? AND version<?", (artifact_id, keep_from))

    # --- writes -------------------------------------------------------------------------------

    def create(self, *, title: Any, kind: str, content: Any, data: Any = None, cwd: str = "",
               session_id: str = "", source: str = "") -> dict:
        if kind not in KINDS:
            raise StoreError(f"kind must be one of {', '.join(KINDS)}")
        title = _clean_title(title)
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
                    " cwd, session_id, source, revision) VALUES(?,?,?,?,?,?,?,?,?,?,?,?)",
                    (artifact_id, title, kind, 1, 1 if data_text else 0, now, now, now if data_text else None,
                     cwd or "", session_id or "", source or "", rev))
                conn.execute("INSERT INTO versions(id, version, content, created) VALUES(?,?,?,?)",
                             (artifact_id, 1, raw, now))
                if data_text:
                    conn.execute("INSERT INTO data(id, version, json, created) VALUES(?,?,?,?)",
                                 (artifact_id, 1, data_text, now))
                return self._get_row(conn, artifact_id)
        finally:
            conn.close()

    def update(self, artifact_id: str, *, base_version: Any = None, content: Any = None,
               edits: Any = None, title: Any = None) -> dict:
        """A new content version: whole ``content``, or ``edits`` ([{old_text, new_text}], each old_text
        found exactly once) against the current text. ``base_version`` must name the current version."""
        conn = self._db()
        try:
            with conn:
                row = self._get_row(conn, artifact_id)
                if base_version is not None and int(base_version) != row["version"]:
                    raise StoreError(f"version {base_version} is not current; the current version is "
                                     f"{row['version']}: read the artifact again")
                if content is None and edits is None and title is None:
                    raise StoreError("nothing to change")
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
                return self._get_row(conn, artifact_id)
        finally:
            conn.close()

    def set_data(self, artifact_id: str, data: Any) -> dict:
        text = _encode_data(data)
        conn = self._db()
        try:
            with conn:
                row = self._get_row(conn, artifact_id)
                now = time.time()
                version = row["data_version"] + 1
                rev = self._next_revision(conn)
                conn.execute("INSERT INTO data(id, version, json, created) VALUES(?,?,?,?)",
                             (artifact_id, version, text, now))
                self._prune(conn, "data", artifact_id, version - KEEP_VERSIONS + 1)
                conn.execute("UPDATE artifacts SET data_version=?, data_updated=?, revision=? WHERE id=?",
                             (version, now, rev, artifact_id))
                return self._get_row(conn, artifact_id)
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
                    "data": json.loads(d[0]) if d else None, "versions": versions}
        finally:
            conn.close()

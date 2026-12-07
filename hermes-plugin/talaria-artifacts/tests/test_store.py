"""Store tests, no Hermes needed: python3 -m unittest discover -s hermes-plugin/talaria-artifacts/tests"""

import importlib.util
import sqlite3
import tempfile
import unittest
from pathlib import Path

_spec = importlib.util.spec_from_file_location("artifact_store", Path(__file__).parents[1] / "store.py")
store_mod = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(store_mod)
Store, StoreError = store_mod.Store, store_mod.StoreError


class StoreTest(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        path = Path(self.dir.name) / "data.db"
        self.store = Store(lambda: sqlite3.connect(path))

    def tearDown(self):
        self.dir.cleanup()

    def test_versions_and_data_move_separately_and_every_change_takes_a_revision(self):
        a = self.store.create(title="  Ops   board ", kind="html", content="<p>v1</p>", data={"n": 1})
        self.assertEqual((a["title"], a["version"], a["data_version"]), ("Ops board", 1, 1))
        r1 = self.store.revision()
        b = self.store.set_data(a["id"], {"n": 2})
        self.assertEqual((b["version"], b["data_version"]), (1, 2))
        c = self.store.update(a["id"], base_version=1, edits=[{"old_text": "v1", "new_text": "v2"}])
        self.assertEqual(c["version"], 2)
        got = self.store.get(a["id"])
        self.assertEqual((got["content"], got["data"], got["versions"]), (b"<p>v2</p>", {"n": 2}, [1, 2]))
        self.assertEqual(self.store.get(a["id"], version=1)["content"], b"<p>v1</p>")
        ch = self.store.changes(r1)
        self.assertEqual([x["id"] for x in ch["artifacts"]], [a["id"]])
        self.assertEqual(self.store.changes(ch["revision"])["artifacts"], [])

    def test_a_stale_base_version_or_an_ambiguous_edit_is_refused(self):
        a = self.store.create(title="t", kind="markdown", content="a a b")
        self.store.update(a["id"], base_version=1, content="a a c")
        with self.assertRaises(StoreError):
            self.store.update(a["id"], base_version=1, content="x")
        with self.assertRaises(StoreError):
            self.store.update(a["id"], base_version=2, edits=[{"old_text": "a", "new_text": "z"}])
        self.assertEqual(self.store.get(a["id"])["content"], b"a a c")

    def test_last_changes_name_each_author_and_outlast_a_busy_schedule(self):
        a = self.store.create(title="t", kind="html", content="<p/>", data={"n": 0})
        self.store.patch_data(a["id"], [{"op": "set", "path": ["n"], "value": 1}], actor="user")
        mine = self.store.get(a["id"])["artifact"]["last_changes"]["user"]
        for i in range(store_mod.KEEP_CHANGES + 5):
            self.store.patch_data(a["id"], [{"op": "set", "path": ["n"], "value": i}], actor="task")
        last = self.store.get(a["id"])["artifact"]["last_changes"]
        self.assertEqual(last["user"], mine)
        self.assertGreaterEqual(last["task"], mine)
        self.assertIn("agent", last)  # the create
        listed = self.store.changes(0)["artifacts"][0]["last_changes"]
        self.assertEqual(listed, last)
        self.store.delete(a["id"])
        conn = self.store._db()
        self.assertEqual(conn.execute("SELECT COUNT(*) FROM last_changes").fetchone()[0], 0)
        conn.close()

    def test_a_store_from_before_last_changes_starts_from_its_log(self):
        a = self.store.create(title="t", kind="html", content="<p/>", data={"n": 0})
        self.store.patch_data(a["id"], [{"op": "set", "path": ["n"], "value": 1}], actor="user")
        conn = self.store._db()
        with conn:
            conn.execute("DROP TABLE last_changes")
            conn.execute("DELETE FROM meta WHERE key='last_changes_seeded'")
        conn.close()
        self.assertIn("user", self.store.get(a["id"])["artifact"]["last_changes"])

    def test_deleting_leaves_a_tombstone_for_readers_who_saw_it(self):
        a = self.store.create(title="t", kind="html", content="<p>x</p>")
        seen = self.store.revision()
        self.store.delete(a["id"])
        gone = self.store.changes(seen)["artifacts"]
        self.assertTrue(gone[0]["deleted"])
        self.assertEqual(self.store.changes(0)["artifacts"], [])
        with self.assertRaises(StoreError):
            self.store.get(a["id"])

    def test_bad_input_is_refused(self):
        with self.assertRaises(StoreError):
            self.store.create(title="", kind="html", content="x")
        with self.assertRaises(StoreError):
            self.store.create(title="t", kind="pdf", content=b"not a pdf")
        with self.assertRaises(StoreError):
            self.store.create(title="t", kind="exe", content="x")
        a = self.store.create(title="t", kind="html", content="x")
        with self.assertRaises(StoreError):
            self.store.set_data(a["id"], 42)
        with self.assertRaises(StoreError):
            self.store.get("../etc")

    def test_old_versions_are_pruned(self):
        a = self.store.create(title="t", kind="html", content="v0")
        for i in range(store_mod.KEEP_VERSIONS + 5):
            self.store.update(a["id"], content=f"v{i + 1}")
        got = self.store.get(a["id"])
        self.assertEqual(len(got["versions"]), store_mod.KEEP_VERSIONS)
        self.assertEqual(got["versions"][-1], got["artifact"]["version"])

    def test_pinning(self):
        a = self.store.create(title="t", kind="html", content="x")
        self.assertTrue(self.store.set_pinned(a["id"], True)["pinned"])
        self.assertTrue(self.store.changes(0)["artifacts"][0]["pinned"])


if __name__ == "__main__":
    unittest.main()


class SharedDataTest(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        path = Path(self.dir.name) / "data.db"
        self.store = Store(lambda: sqlite3.connect(path))
        self.a = self.store.create(title="Todo", kind="html", content="<p>x</p>",
                                   data={"items": [{"id": "t1", "done": False}, {"id": "t2", "done": False}]})

    def tearDown(self):
        self.dir.cleanup()

    def test_changes_address_items_by_id_and_apply_all_or_nothing(self):
        row, data = self.store.patch_data(self.a["id"], [
            {"op": "set", "path": ["items", {"id": "t2"}, "done"], "value": True},
            {"op": "append", "path": ["items"], "value": {"id": "t3", "done": False}},
            {"op": "merge", "path": ["items", {"id": "t1"}], "value": {"note": "later"}},
            {"op": "set", "path": ["title"], "value": "Today"},
        ], actor="user")
        self.assertEqual(row["data_version"], 2)
        self.assertEqual(data["items"][1]["done"], True)
        self.assertEqual(data["items"][0]["note"], "later")
        self.assertEqual(data["title"], "Today")
        _, data = self.store.patch_data(self.a["id"], [{"op": "remove", "path": ["items", {"id": "t3"}]}])
        self.assertEqual(len(data["items"]), 2)
        for bad in ([{"op": "set", "path": ["items", {"id": "nope"}, "done"], "value": 1}],
                    [{"op": "set", "path": ["items", {"id": "t1"}, "done"], "value": 1},
                     {"op": "append", "path": ["title"], "value": 1}],
                    [{"op": "set", "path": [], "value": 1}], [{"op": "drop", "path": ["x"]}], [],
                    [{"op": "remove", "path": ["items", 9]}]):
            with self.assertRaises(StoreError):
                self.store.patch_data(self.a["id"], bad)
        self.assertEqual(self.store.get(self.a["id"])["data"]["items"][0]["done"], False, "nothing half-applied")

    def test_a_whole_replacement_cannot_undo_what_the_user_changed(self):
        self.store.patch_data(self.a["id"], [{"op": "set", "path": ["items", 0, "done"], "value": True}], actor="user")
        with self.assertRaises(store_mod.UserChanged) as e:
            self.store.set_data(self.a["id"], {"items": []})
        self.assertEqual(e.exception.changes[0]["changes"][0]["value"], True)
        with self.assertRaises(store_mod.UserChanged):
            self.store.set_data(self.a["id"], {"items": []}, base_data_version=1)
        # Merged, naming the version that holds the user's change: allowed.
        self.store.set_data(self.a["id"], {"items": [{"id": "t1", "done": True}]}, base_data_version=2)
        self.store.set_data(self.a["id"], {"items": []})  # no user change since an agent wrote it
        self.assertEqual(len(self.store.user_changes(self.a["id"])), 1)
        self.assertEqual(self.store.user_changes(self.a["id"], since=2), [])

    def test_actions_are_checked_and_new_actions_make_a_new_version(self):
        acts = [{"name": "draft-reply", "title": "Draft a reply", "prompt": "Draft it.",
                 "params": {"item": {"type": "string", "max_length": 40, "required": True}}}]
        row = self.store.update(self.a["id"], actions=acts)
        self.assertEqual(row["version"], 2)
        got = self.store.get(self.a["id"])
        self.assertEqual(got["actions"][0]["params"]["item"]["max_length"], 40)
        self.assertEqual(got["content"], b"<p>x</p>")
        self.assertEqual(self.store.update(self.a["id"], actions=acts)["version"], 2, "unchanged: no version")
        for bad in ([{"name": "Bad Name", "title": "t", "prompt": "p"}],
                    [{"name": "a", "title": "t", "prompt": ""}],
                    [{"name": "a", "title": "t", "prompt": "p", "params": {"x": {"type": "object"}}}],
                    [{"name": "a", "title": "t", "prompt": "p"}] * 2):
            with self.assertRaises(StoreError):
                self.store.update(self.a["id"], actions=bad)
        with self.assertRaises(StoreError):
            self.store.create(title="m", kind="markdown", content="x", actions=acts)

    def test_activity_lists_changes_and_runs_of_one_page_version(self):
        self.store.patch_data(self.a["id"], [{"op": "set", "path": ["items", 0, "done"], "value": True}], actor="user")
        self.store.record_run(self.a["id"], page_version=1, action="draft-reply", session_id="s1")
        act = self.store.activity(self.a["id"])
        self.assertEqual([c["actor"] for c in act["changes"]], ["user", "agent"])
        self.assertEqual(act["changes"][0]["ops"], [{"op": "set", "path": ["items", 0, "done"]}])
        self.assertNotIn("value", act["changes"][0]["ops"][0])
        self.assertEqual(act["runs"][0]["action"], "draft-reply")
        self.store.update(self.a["id"], content="<p>y</p>")
        self.assertEqual(self.store.activity(self.a["id"])["changes"], [])
        self.assertEqual(len(self.store.activity(self.a["id"], 1)["runs"]), 1)

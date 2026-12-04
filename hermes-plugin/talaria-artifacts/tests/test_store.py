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

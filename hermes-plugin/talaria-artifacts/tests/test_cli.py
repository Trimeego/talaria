"""The command line, the guide and the Claude Code skill agree, no Hermes needed:
python3 -m unittest discover -s hermes-plugin/talaria-artifacts/tests"""

import argparse
import contextlib
import importlib
import importlib.util
import io
import json
import re
import sqlite3
import sys
import tempfile
import unittest
from pathlib import Path

PKG = Path(__file__).parents[1]
SKILL = Path(__file__).parents[3] / "claude-skill" / "talaria-artifacts" / "SKILL.md"

_spec = importlib.util.spec_from_file_location("talaria_artifacts_pkg", PKG / "__init__.py",
                                               submodule_search_locations=[str(PKG)])
pkg = importlib.util.module_from_spec(_spec)
sys.modules["talaria_artifacts_pkg"] = pkg
_spec.loader.exec_module(pkg)
cli = importlib.import_module("talaria_artifacts_pkg.cli")
guide = importlib.import_module("talaria_artifacts_pkg.guide")
manual = importlib.import_module("talaria_artifacts_pkg.talaria_manual")
Store = importlib.import_module("talaria_artifacts_pkg.store").Store


def parser():
    p = argparse.ArgumentParser(prog="hermes artifacts")
    cli.setup(p)
    return p


def commands(p):
    sub = next(a for a in p._actions if isinstance(a, argparse._SubParsersAction))
    return set(sub.choices)


class CliTest(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        db = Path(self.dir.name) / "data.db"
        self.store = Store(lambda: sqlite3.connect(db))

    def tearDown(self):
        self.dir.cleanup()

    def run_cli(self, *argv):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = cli.run(parser().parse_args(list(argv)), lambda: self.store)
        return code, out.getvalue()

    def test_every_command_the_guide_and_skill_name_exists(self):
        known = commands(parser())
        for name, text in (("guide", guide.GUIDE), ("skill", SKILL.read_text(encoding="utf-8")),
                           ("cli doc", cli.__doc__)):
            named = set(re.findall(r"hermes (?:-p \S+ )?artifacts ([a-z][a-z-]*)", text))
            self.assertTrue(named, name)
            self.assertLessEqual(named, known, f"{name} names commands the CLI lacks")
            for flag in re.findall(r"artifacts [a-z-]+[^\n`]*?(--[a-z-]+)", text):
                self.assertIn(flag, ("--title", "--file", "--data", "--json", "--base-version", "--base-data-version", "--since"), name)

    def test_the_plugin_reports_its_manifest_version(self):
        self.assertRegex(pkg.VERSION, r"^\d+\.\d+\.\d+$")
        self.assertIn(f"version: {pkg.VERSION}\n", (PKG / "plugin.yaml").read_text(encoding="utf-8"))

    def test_the_skill_has_its_front_matter_and_sends_agents_to_the_guide(self):
        text = SKILL.read_text(encoding="utf-8")
        self.assertTrue(text.startswith("---\nname: talaria-artifacts\ndescription: "))
        self.assertIn("hermes artifacts guide", text)

    def test_guide_prints_and_cat_gives_back_what_was_saved(self):
        code, out = self.run_cli("guide")
        self.assertEqual(code, 0)
        self.assertIn("talaria:chart.js", out)
        self.assertIn("window.artifactData", guide.HTML_RULES)
        a = self.store.create(title="Board", kind="html", content="<p>hi</p>", data={"n": 3}, cwd="/w", source="cli")
        self.assertEqual(self.run_cli("cat", a["id"]), (0, "<p>hi</p>"))
        code, out = self.run_cli("cat", a["id"], "--data")
        self.assertEqual((code, out.strip().replace(" ", "").replace("\n", "")), (0, '{"n":3}'))


if __name__ == "__main__":
    unittest.main()


class SessionNoteTest(unittest.TestCase):
    def test_every_session_gets_a_short_note_naming_real_tools(self):
        note = guide.SESSION_NOTE
        self.assertLess(len(note), 2000)
        tools = set(re.findall(r"\bartifact_[a-z_]+", note))
        manifest = (PKG / "plugin.yaml").read_text(encoding="utf-8")
        for t in tools:
            self.assertIn(f"  - {t}\n", manifest, t)
        self.assertIn("artifact_guide", tools)

    def test_register_adds_the_note_and_the_guide_tool(self):
        class Ctx:
            def __init__(self):
                self.tools, self.sections = [], []
            def register_tool(self, name, **kw): self.tools.append(name)
            def register_rpc(self, *a, **kw): pass
            def register_cli_command(self, **kw): pass
            def register_system_prompt_section(self, id, content, **kw): self.sections.append((id, content))
        ctx = Ctx()
        pkg.register(ctx)
        self.assertIn("artifact_guide", ctx.tools)
        self.assertIn("artifact_patch_data", ctx.tools)
        self.assertIn("talaria_guide", ctx.tools)
        self.assertEqual(ctx.sections, [("talaria-artifacts", guide.SESSION_NOTE),
                                        ("talaria-manual", manual.SESSION_NOTE)])


class TalariaManualTest(unittest.TestCase):
    def test_every_session_is_told_what_talaria_is_and_where_the_manual_is(self):
        note = manual.SESSION_NOTE
        self.assertLess(len(note), 1200)
        self.assertIn("talaria_guide", note)
        self.assertIn("  - talaria_guide\n", (PKG / "plugin.yaml").read_text(encoding="utf-8"))

    def test_the_manual_answers_with_a_list_a_topic_or_everything(self):
        found, index = manual.answer()
        self.assertTrue(found)
        self.assertIn("Hermes Agent", index)
        self.assertIn("- shortcuts: Keyboard shortcuts", index)
        found, text = manual.answer("editor")
        self.assertTrue(found and text.startswith("## Choosing the editor (editor)\n"))
        self.assertIn("## Keyboard shortcuts (shortcuts)", manual.answer("all")[1])
        self.assertFalse(manual.answer("nope")[0])

    def test_the_tool_hands_back_the_manual(self):
        class Ctx:
            def __init__(self):
                self.handlers = {}
            def register_tool(self, name, handler, **kw): self.handlers[name] = handler
            def register_rpc(self, *a, **kw): pass
            def register_cli_command(self, **kw): pass
            def register_system_prompt_section(self, *a, **kw): pass
        ctx = Ctx()
        pkg.register(ctx)
        got = json.loads(ctx.handlers["talaria_guide"]({"topic": "terminals"}))
        self.assertTrue(got["ok"])
        self.assertIn("Claude Code", got["manual"])
        self.assertFalse(json.loads(ctx.handlers["talaria_guide"]({"topic": "nope"}))["ok"])

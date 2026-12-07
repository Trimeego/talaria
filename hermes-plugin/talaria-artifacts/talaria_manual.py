"""Talaria's manual for agents: what the app is, its features, settings, shortcuts and the command line.

The text lives in Talaria (``talaria_core::guide``); ``talaria_manual.json`` is its copy, written and
checked by a test there, so a Hermes session can read it with no Talaria on the machine. ``answer``
replies as ``talaria help`` and Talaria's helper do.
"""

from __future__ import annotations

import json
from pathlib import Path

MANUAL = Path(__file__).with_name("talaria_manual.json")

# In every new Hermes session's system prompt beside the artifacts note (every turn pays for it, so it
# says what Talaria is and where the manual is, nothing more).
SESSION_NOTE = (
    "Talaria: the user runs Hermes with Talaria, a native Mac app that shows their sessions grouped by "
    "project, with terminals and Claude Code beside them, artifacts, scheduled tasks, alerts when a session "
    "needs them, other machines over SSH and an iPhone app. When they ask how to do something in Talaria, or "
    "about its settings, shortcuts, projects, terminals, providers, models or the talaria command, call "
    "talaria_guide first (no topic lists the topics; topic \"all\" gives the whole manual) and answer from it, "
    "naming the screen and the exact steps; if it does not cover something, say so rather than guess. The user "
    "changes settings on Talaria's screens and types API keys and passwords there: never ask for one."
)


def _topics() -> list[dict]:
    try:
        return json.loads(MANUAL.read_text(encoding="utf-8"))["topics"]
    except (OSError, ValueError, KeyError):
        return []


def _section(t: dict) -> str:
    return f"## {t['title']} ({t['id']})\n{t['body']}"


def answer(topic: str | None = None) -> tuple[bool, str]:
    """(found, text): no topic gives what Talaria is and the list of topics, ``all`` everything."""
    topics = _topics()
    if not topics:
        return False, "Talaria's manual is missing from this copy of the plugin."
    topic = (topic or "").strip()
    if not topic:
        about = next((t["body"] for t in topics if t["id"] == "about"), "")
        listed = "\n".join(f"- {t['id']}: {t['title']}" for t in topics)
        return True, f"# Talaria\n{about}\n\nTopics (ask for one by id, or all):\n{listed}"
    if topic == "all":
        return True, "# Talaria manual\n\n" + "\n\n".join(_section(t) for t in topics)
    for t in topics:
        if t["id"] == topic:
            return True, _section(t)
    return False, f"No topic {topic}. Ask without a topic for the list."

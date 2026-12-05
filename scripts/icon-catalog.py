#!/usr/bin/env python3
"""Builds crates/talaria-ui/assets/icons/catalog.tsv, the icons a project can wear.

Usage: python3 -I scripts/icon-catalog.py <lucide-static package dir> <fontawesome-free package dir> <out>

Inputs are the unpacked npm packages `lucide-static` (ISC) and `@fortawesome/fontawesome-free`
(icons CC BY 4.0; only the brand logos are taken). Each output line is
`name<TAB>search words<TAB>svg`; brand logos are named `fa-<name>`. Aliases Lucide keeps for
old names are left out (its icon-nodes.json lists the canonical ones).
"""

import json
import os
import re
import sys
from xml.sax.saxutils import quoteattr

SAFE = re.compile(r"^[a-z0-9-]+$")


def words(*parts):
    out = []
    for p in parts:
        for w in re.split(r"[\s,/]+", p.lower()):
            w = w.strip()
            if w and w not in out:
                out.append(w)
    return " ".join(out)


def lucide(pkg):
    nodes = json.load(open(os.path.join(pkg, "icon-nodes.json")))
    tags = json.load(open(os.path.join(pkg, "tags.json")))
    for name in sorted(nodes):
        if not SAFE.match(name):
            continue
        body = "".join(
            "<%s %s/>" % (tag, " ".join("%s=%s" % (k, quoteattr(str(v))) for k, v in attrs.items()))
            for tag, attrs in nodes[name]
        )
        svg = (
            '<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" '
            'fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" '
            'stroke-linejoin="round">%s</svg>' % body
        )
        yield name, words(name.replace("-", " "), " ".join(tags.get(name, []))), svg


def brands(pkg):
    meta = json.load(open(os.path.join(pkg, "metadata", "icon-families.json")))
    folder = os.path.join(pkg, "svgs", "brands")
    for name in sorted(meta):
        m = meta[name]
        free = m.get("familyStylesByLicense", {}).get("free", [])
        path = os.path.join(folder, name + ".svg")
        if not SAFE.match(name) or not any(s.get("style") == "brands" for s in free):
            continue
        if not os.path.exists(path):
            continue
        # Font Awesome asks that the attribution comment in each file stays.
        svg = re.sub(r"\s*\n\s*", " ", open(path).read()).strip()
        terms = " ".join(m.get("search", {}).get("terms", []))
        yield "fa-" + name, words(name.replace("-", " "), m.get("label", ""), terms, "brand logo"), svg


def version(pkg):
    return json.load(open(os.path.join(pkg, "package.json")))["version"]


def main():
    lucide_pkg, fa_pkg, out = sys.argv[1:4]
    lines = [
        "# Lucide %s (ISC, LICENSE-lucide) and Font Awesome Free %s brand logos "
        "(CC BY 4.0, LICENSE-fontawesome). Made by scripts/icon-catalog.py; do not edit."
        % (version(lucide_pkg), version(fa_pkg))
    ]
    seen = set()
    for name, kw, svg in list(lucide(lucide_pkg)) + list(brands(fa_pkg)):
        if name in seen or "\t" in svg or "\n" in svg:
            continue
        seen.add(name)
        lines.append("%s\t%s\t%s" % (name, kw, svg.replace("\n", " ")))
    with open(out, "w") as f:
        f.write("\n".join(lines) + "\n")
    print("%d icons" % (len(lines) - 1))


if __name__ == "__main__":
    main()

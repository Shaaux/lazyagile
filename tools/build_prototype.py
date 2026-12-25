#!/usr/bin/env python3
"""Writes docs/design/prototype.html, the prototype as one file that works when downloaded alone.

Usage: tools/build_prototype.py     (needs Python 3.11, nothing else)
"""
import base64
import re
from pathlib import Path

DESIGN = Path(__file__).resolve().parent.parent / "docs/design"
PROTOTYPE = DESIGN / "prototype.html"
NOTICE = "<!-- Made by tools/build_prototype.py from page.html, app.js and fonts/. Change those instead. -->"


def replace_once(page, old, new):
    if page.count(old) != 1:
        raise ValueError(f"page.html must have {old} exactly once")
    return page.replace(old, new)


def build_prototype():
    app = (DESIGN / "app.js").read_text(encoding="utf-8")
    if re.search(r"</script|<!--", app, re.I):
        raise ValueError("app.js must not have </script or <!--, because a browser would cut the page off there")
    page = (DESIGN / "page.html").read_text(encoding="utf-8")
    page = replace_once(page, "<!doctype html>\n", f"<!doctype html>\n{NOTICE}\n")
    page = replace_once(page, '<script src="app.js"></script>', f"<script>\n{app}</script>")
    for font in ("fonts/font-Regular.woff2", "fonts/font-Bold.woff2"):
        content = base64.b64encode((DESIGN / font).read_bytes()).decode()
        page = replace_once(page, font, f"data:font/woff2;base64,{content}")
    return page


if __name__ == "__main__":
    PROTOTYPE.write_text(build_prototype(), encoding="utf-8", newline="\n")

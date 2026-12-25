#!/usr/bin/env python3
"""Checks the rules of the project that no ready-made tool knows.

Usage: tools/check_project.py [--commits <range>]     (needs Python 3.11, nothing else)
"""
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path

from build_prototype import PROTOTYPE, build_prototype

ROOT = Path(__file__).resolve().parent.parent
OWNER = "Shaaux <142783397+Shaaux@users.noreply.github.com>"
LOG = ROOT / "docs/dependencies"
ADRS = ROOT / "docs/ADR"
DESIGNS = ROOT / "docs/design"
ADR_STATUS = {"proposed", "accepted", "superseded", "deprecated"}
DESIGN_STATUS = {"draft", "approved"}
MAX_ADR_WORDS = 250

GITHUB = "GitHub <noreply@github.com>"  # commits merges made on its website
DEPENDABOT = "dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>"
CREDIT = re.compile(r"co-authored-by:.*claude|generated with.*claude|claude-session:|claude\.ai/code", re.I)
SKIP = {"target", "node_modules", ".git"}


def files(pattern):
    return sorted(p for p in ROOT.rglob(pattern) if not SKIP & set(p.relative_to(ROOT).parts))


def fields(text):
    match = re.match(r"---\n(.*?)\n---\n(.*)", text, re.S)
    if not match:
        return {}, text
    pairs = (line.split(":", 1) for line in match[1].splitlines() if ":" in line)
    return {key.strip(): value.strip().strip("\"'") for key, value in pairs}, match[2]


def cargo_dependencies(table):
    for kind in ("dependencies", "dev-dependencies", "build-dependencies"):
        for name, value in table.get(kind, {}).items():
            details = value if isinstance(value, dict) else {}
            if "path" not in details and not details.get("workspace"):
                yield details.get("package", name)
    for target in table.get("target", {}).values():
        yield from cargo_dependencies(target)
    if "workspace" in table:
        yield from cargo_dependencies(table["workspace"])


def check_dependencies():
    used = {}
    for manifest in files("Cargo.toml"):
        for name in cargo_dependencies(tomllib.loads(manifest.read_text())):
            used.setdefault(name, manifest)
    for manifest in files("package.json"):
        package = json.loads(manifest.read_text())
        for name in {**package.get("dependencies", {}), **package.get("devDependencies", {})}:
            used.setdefault(name, manifest)
    for workflow in files(".github/workflows/*.y*ml"):
        for action, version in re.findall(r"uses:\s*([^\s@./][^\s@]*)@(\S+)", workflow.read_text()):
            used.setdefault("/".join(action.split("/")[:2]), workflow)
            if not re.fullmatch(r"[0-9a-f]{40}", version):
                yield f"{workflow.relative_to(ROOT)}: pin {action} to a full commit hash"
        for tool in re.findall(r"cargo install (\S+)", workflow.read_text()):
            used.setdefault(tool, workflow)
    for requirements in files("requirements.txt"):
        for tool in re.findall(r"^([\w.-]+)==", requirements.read_text(), re.M):
            used.setdefault(tool, requirements)
    logged = {fields(note.read_text())[0].get("name") for note in LOG.glob("*.md")}
    for name, where in sorted(used.items()):
        if name not in logged:
            yield f"{where.relative_to(ROOT)}: {name} has no note in {LOG.relative_to(ROOT)}. Was it approved?"


def check_documents():
    for page in sorted(ADRS.glob("*.md")):
        if not re.match(r"\d{4}-", page.name):
            continue
        meta, body = fields(page.read_text())
        where = page.relative_to(ROOT)
        if meta.get("id") != f"ADR-{page.name[:4]}":
            yield f"{where}: id must be ADR-{page.name[:4]}"
        if meta.get("status") not in ADR_STATUS:
            yield f"{where}: status must be one of {', '.join(sorted(ADR_STATUS))}"
        if meta.get("status") == "superseded" and not meta.get("superseded_by"):
            yield f"{where}: superseded_by is missing"
        if len(body.split()) > MAX_ADR_WORDS:
            yield f"{where}: over {MAX_ADR_WORDS} words"
    for page in sorted(DESIGNS.glob("**/*.md")):
        if page.name == "README.md":  # explains a folder, isn't a design
            continue
        if fields(page.read_text())[0].get("status") not in DESIGN_STATUS:
            yield f"{page.relative_to(ROOT)}: status must be one of {', '.join(sorted(DESIGN_STATUS))}"


def check_prototype():
    where = PROTOTYPE.relative_to(ROOT)
    try:
        if PROTOTYPE.read_text(encoding="utf-8") != build_prototype():
            yield f"{where}: out of date, run tools/build_prototype.py"
    except (OSError, ValueError) as error:
        yield f"{where}: {error}"


def check_commits(commits):
    log = subprocess.run(
        ["git", "log", "-z", "--format=%h%n%an <%ae>%n%cn <%ce>%n%B", commits],
        cwd=ROOT, capture_output=True, text=True, check=True,
    ).stdout
    for entry in filter(None, log.split("\0")):
        commit, author, committer, message = entry.split("\n", 3)
        if author not in (OWNER, DEPENDABOT) or committer not in (OWNER, GITHUB):
            yield f"commit {commit}: made by {author}, committed by {committer}"
        if CREDIT.search(message):
            yield f"commit {commit}: the message gives credit to Claude"


def main(args):
    problems = [*check_dependencies(), *check_documents(), *check_prototype()]
    if args[:1] == ["--commits"]:
        problems += check_commits(args[1])
    print("\n".join(problems) or "No problems found.")
    return bool(problems)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

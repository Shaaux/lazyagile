#!/usr/bin/env python3
"""Prints the Homebrew formula for a release.

Usage: tools/homebrew_formula.py <tag> <folder with the archives>
"""
import hashlib
import sys
from pathlib import Path

FORMULA = """\
# Made by the release workflow of Lazyagile. Changes here are overwritten.
class Lazyagile < Formula
  desc "Manage your team's sprints, epics and stories from the terminal"
  homepage "https://github.com/Shaaux/lazyagile"
  version "{version}"
  license "AGPL-3.0-only"

  on_macos do
    on_arm do
{aarch64-apple-darwin}
    end
    on_intel do
{x86_64-apple-darwin}
    end
  end

  on_linux do
    on_arm do
{aarch64-unknown-linux-musl}
    end
    on_intel do
{x86_64-unknown-linux-musl}
    end
  end

  def install
    bin.install "lazyagile"
  end

  test do
    assert_match version.to_s, shell_output("#{{bin}}/lazyagile --version")
  end
end
"""
TARGETS = ("aarch64-apple-darwin", "x86_64-apple-darwin", "aarch64-unknown-linux-musl", "x86_64-unknown-linux-musl")


def download(tag, folder, target):
    archive = Path(folder) / f"lazyagile-{tag}-{target}.tar.gz"
    checksum = hashlib.sha256(archive.read_bytes()).hexdigest()
    url = f"https://github.com/Shaaux/lazyagile/releases/download/{tag}/{archive.name}"
    return f'      url "{url}"\n      sha256 "{checksum}"'


def main(tag, folder):
    downloads = {target: download(tag, folder, target) for target in TARGETS}
    print(FORMULA.format(version=tag.removeprefix("v"), **downloads), end="")


if __name__ == "__main__":
    main(*sys.argv[1:])

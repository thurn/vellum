"""`source:new-findings`: what a file-local check finds in a landing that it did not find in
the commit the change started from.

A landing is excused, by check name, for a check that also fails at the tip it was rebased
onto. A file-local check reads the whole tree there and only the changed files in a landing, so
once `source:function-length` was red on staging, every landing that made another function too
long passed. This check fails only on findings the change adds. The tip has no change of its
own, so it passes there and the landing cannot excuse it."""

from __future__ import annotations

import os
import re
import tempfile
from collections import Counter
from collections.abc import Callable, Sequence
from pathlib import Path

from .. import git_changes
from .rule_files import Incomplete, RuleFiles, git

# A line number after a file name: edits above a finding move it without changing it.
LINE_NUMBER: re.Pattern[str] = re.compile(r"(\.\w+):\d+")

# `file_length.grown` adds notes about files that pass. They are not findings.
NOTE = ": it passes, but is over "

Found = Callable[[RuleFiles], list[str]]


class BaseFiles(RuleFiles):
    """A checkout of the base commit, read at the same paths as the change."""

    def __init__(self, root: Path, change: RuleFiles) -> None:
        super().__init__(root)
        self.change = change

    def landing(self, *shared: str) -> list[str] | None:
        return self.change.landing(*shared)


def digest(root: Path) -> str:
    """The base the findings are compared with, which no input of the check holds."""
    return os.environ.get("IGNITE_BASE") or f"unknown:{os.urandom(16).hex()}"


def fork(root: Path) -> str | None:
    """Where the tree's own changes start, or None when it has none."""
    base = os.environ.get("IGNITE_BASE")
    if not base:
        raise Incomplete("IGNITE_BASE names no commit to compare with")
    try:
        return git_changes.fork_point(root, base)
    except git_changes.GitFailed as error:
        raise Incomplete(str(error)) from error


def key(finding: str) -> str:
    return LINE_NUMBER.sub(r"\1", finding)


def check(files: RuleFiles, checks: Sequence[tuple[str, Found]]) -> list[str]:
    """The findings of `checks`, given as (name, run), that the base commit does not have.
    Only a check that finds something is run again on the base."""
    start = fork(files.root)
    if start is None:
        return []
    failing = [(name, run, found) for name, run in checks if (found := run(files))]
    if not failing:
        return []
    added = []
    with tempfile.TemporaryDirectory(prefix="new-findings-") as scratch:
        base = Path(scratch) / "base"
        git(files.root, "clone", "-q", "--shared", "--no-checkout", ".", str(base))
        git(base, "checkout", "-q", "--detach", start)
        base_files = BaseFiles(base, files)
        for name, run, found in failing:
            try:
                old = Counter(map(key, run(base_files)))
            except OSError:
                # The change adds a file the check reads, so the base had no verdict.
                old = Counter()
            for finding in found:
                if NOTE in finding:
                    continue
                if old[key(finding)]:
                    old[key(finding)] -= 1
                else:
                    added.append(f"{finding} [source:{name}]")
    return added

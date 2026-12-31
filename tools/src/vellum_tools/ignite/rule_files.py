"""Git paths shared by the rules adapter's listing or one batch of checks."""

from __future__ import annotations

import os
import re
import subprocess
from collections.abc import Sequence
from functools import cached_property
from glob import translate
from pathlib import Path, PurePosixPath

from .. import git_changes

SELF = "tools/src/vellum_tools/ignite/rules.py"
SOURCE_MANIFEST = "ignite/checks/rules.toml"
SHARED: frozenset[str] = frozenset(
    {
        SELF,
        SOURCE_MANIFEST,
        "tools/src/vellum_tools/ignite/rule_checks.py",
        "tools/src/vellum_tools/ignite/rule_files.py",
    }
)


class Incomplete(Exception):
    """The check could not run, so it has no verdict."""


def git(root: Path, *args: str) -> str:
    try:
        out = subprocess.run(
            ["git", "-C", str(root), *args], capture_output=True, text=True
        )
    except OSError as error:
        raise Incomplete(f"git did not run: {error}") from error
    if out.returncode != 0:
        raise Incomplete(f"git {' '.join(args)}: {out.stderr.strip()}")
    return out.stdout


class RuleFiles:
    """Share the diff, tracked inventory and path lookups in one adapter invocation."""

    def __init__(self, root: Path) -> None:
        self.root = root
        self._present: dict[str, bool] = {}
        self._matches: dict[tuple[str, str], bool] = {}
        self._is_file: dict[str, bool] = {}
        # What each check that has run found, by name.
        self.found: dict[str, list[str]] = {}

    @cached_property
    def tracked(self) -> list[str]:
        """Every file git knows or would add, relative to the root."""
        paths = git(self.root, "ls-files", "-co", "--exclude-standard", "-z")
        return paths.removesuffix("\0").split("\0") if paths else []

    @cached_property
    def changed(self) -> list[str] | None:
        """The paths changed since the branch left staging, including both ends of a move.

        None asks for whole-tree discovery at the tip or when Git cannot establish the diff.
        """
        base = os.environ.get("IGNITE_BASE")
        if not base:
            return None
        try:
            fork = git_changes.fork_point(self.root, base)
            if fork is None:
                return None
            return list(git_changes.changed_paths(self.root, fork))
        except git_changes.GitFailed:
            return None

    def landing(self, *shared: str) -> list[str] | None:
        """Paths for a file-local check, or every file when it must read the whole tree.

        A check reads only the changed files when Ignite listed its inputs as only those, so
        that a pass is never recorded for files the check did not read. Ignite says so with
        `IGNITE_GATE_PATHS` to `list` and `IGNITE_NARROWED` to `run`. Without them, as in
        `ignite test`, a tree whose diff from staging is empty or small is still read whole.
        """
        if not {"IGNITE_GATE_PATHS", "IGNITE_NARROWED"}.intersection(os.environ):
            return None
        changed = self.changed
        if changed is None or SHARED.union(shared).intersection(changed):
            return None
        # The family also hashes adapter dependencies shared across checks.
        if any(path.startswith("tools/src/vellum_tools/") for path in changed):
            return None
        return changed

    def touched(self, changed: Sequence[str], patterns: Sequence[str]) -> list[str]:
        """Changed paths that match any input, including paths that were deleted."""
        return [
            path
            for path in changed
            if any(self._matches_input(path, pattern) for pattern in patterns)
        ]

    def _matches_input(self, path: str, pattern: str) -> bool:
        key = (path, pattern)
        if key not in self._matches:
            self._matches[key] = PurePosixPath(path).full_match(pattern)
        return self._matches[key]

    def is_file(self, path: str) -> bool:
        if path not in self._is_file:
            self._is_file[path] = (self.root / path).is_file()
        return self._is_file[path]

    def matching(self, patterns: Sequence[str]) -> list[str]:
        """Keep literal inputs and globs that name a tracked or addable path.

        Ignite refuses unmatched globs. Read the inventory once for all of them, and
        test each distinct glob once even when several checks print it. A literal
        subtree is left for Ignite to resolve as a directory.
        """
        return [
            pattern
            for pattern in patterns
            if "*" not in pattern
            or (pattern.endswith("/**") and "*" not in pattern[:-3])
            or self._has_match(pattern)
        ]

    def _has_match(self, pattern: str) -> bool:
        if pattern not in self._present:
            match = re.compile(
                translate(pattern, recursive=True, include_hidden=True, seps="/")
            ).match
            self._present[pattern] = any(
                match(path) and (self.root / path).exists() for path in self.tracked
            )
        return self._present[pattern]

"""The file-length check: write source files under 800 lines; a landing is refused above 860.

The 60 lines between are slack, so that a few lines do not force a split that conflicts with
every other ticket editing the file: do not split a file someone else is editing in passing.
A file that was refused is split so that it ends under 700 lines, not trimmed to the limit,
because the next landing that adds a line to a trimmed file is refused again.
A refusal also names the changed files of 801 to 860 lines that the change grew.
`--due` prints the files of 801 to 860 lines, to be split together at a quiet time.

A file over 860 lines is on `data/file-length-allowlist.json` with its length, the burn-down
list of splits: a listed file may not grow, and the check fails when one is shorter than its
entry (lower the number) or at most 800 lines (remove the entry). Tests, generated code and
frozen code are exempt.
"""

from __future__ import annotations

import json
import sys
from collections.abc import Iterable, Sequence
from pathlib import Path

from . import git_changes, paths

LIMIT = 800  # The length a file should have.
REFUSED = 860  # A file longer than this fails unless it is listed.
ROOM = 700  # A file split because it was refused should end up shorter than this.
ALLOWLIST: Path = paths.REPO / "data" / "file-length-allowlist.json"

SCOPE = (
    "engine/crates",
    "engine/cards",
    "client/crates",
    "tools/src",
)
SUFFIXES = {".rs", ".py"}
# Paths from the repository root: a directory (its whole subtree) or a file.
EXEMPT = ("engine/crates/vellum_search_frozen/src",)
# Tests live in `tests` directories (Rust's `tests/` and `src/tests`, tools/tests) or in
# files named tests.rs.
SKIPPED_DIRECTORIES = {"tests", "target"}


def exempt(rel: str) -> bool:
    parts = rel.split("/")
    return (
        parts[-1] == "tests.rs"
        or bool(SKIPPED_DIRECTORIES.intersection(parts[:-1]))
        or any(rel == e or rel.startswith(e + "/") for e in EXEMPT)
    )


def _in_scope(rel: str) -> bool:
    return (
        any(rel.startswith(f"{d}/") for d in SCOPE)
        and Path(rel).suffix in SUFFIXES
        and not exempt(rel)
    )


def _line_count(path: Path) -> int:
    data = path.read_bytes()
    return data.count(b"\n") + (1 if data and not data.endswith(b"\n") else 0)


def lengths(root: Path) -> dict[str, int]:
    """The lines of each in-scope source file under `root` over the limit, by path."""
    found: dict[str, int] = {}
    for directory in SCOPE:
        base = root / directory
        for path in sorted(base.rglob("*")) if base.is_dir() else []:
            rel = path.relative_to(root).as_posix()
            if path.suffix in SUFFIXES and path.is_file() and not exempt(rel):
                count = _line_count(path)
                if count > LIMIT:
                    found[rel] = count
    return found


def _to_move(count: int) -> str:
    """How far a file of `count` lines is from ending under `ROOM`."""
    return f"move at least {count - ROOM + 1} lines out to end under {ROOM} lines"


def grown(root: Path, over: dict[str, int], base: str) -> list[str]:
    """A note for each file of `over` that the check passes and that has more lines than where
    the tree left `base`; none when git cannot say."""
    try:
        fork = git_changes.fork_point(root, base)
        if fork is None:
            return []
        changed = git_changes.changed_paths(root, fork)
        near = [
            (path, over[path], blob)
            for path, blob in changed.items()
            if LIMIT < over.get(path, 0) <= REFUSED
        ]
        before = git_changes.blobs(root, [blob for _, _, blob in near if blob])
    except git_changes.GitFailed:
        return []
    found = []
    for path, count, blob in near:
        had = len(before[blob].encode().splitlines()) if blob else 0
        if count > had:
            found.append(
                f"{path}: {count} lines, grown from {had} by this change: it passes, "
                f"but is over {LIMIT}"
            )
    return found


def problems(over: dict[str, int], allowed: dict[str, int]) -> list[str]:
    """Why the files and the allowlist disagree, one line each; none when they agree."""
    list_file = ALLOWLIST.relative_to(paths.REPO)
    found = []
    for path, count in sorted(over.items()):
        if path not in allowed:
            if count > REFUSED:
                found.append(
                    f"{path}: {count} lines, over {REFUSED} and not on the allowlist: "
                    f"{_to_move(count)}, to another file. Do not trim it to {REFUSED}: "
                    "other landings add lines to the same file, and the next rebase would "
                    "refuse yours again"
                )
        elif count > allowed[path]:
            found.append(
                f"{path}: {count} lines, up from {allowed[path]} on the allowlist: "
                f"a file over the limit may not grow, so {_to_move(count)}"
            )
    for path, count in sorted(allowed.items()):
        have = over.get(path)
        if have is None:
            found.append(
                f"{path}: no longer over {LIMIT} lines (or gone): remove the entry "
                f"from {list_file}"
            )
        elif have < count:
            found.append(
                f"{path}: {have} lines, below the allowlist's {count}: lower it in {list_file}"
            )
    return found


def check(
    root: Path,
    allowlist: Path,
    shrink: bool = False,
    only: Sequence[str] | None = None,
    base: str | None = None,
) -> list[str]:
    """What is wrong with the files under `root` against the `allowlist` file. With `shrink`
    the file is first lowered to what the code has: only down. When `only` is given, only
    those repository-relative paths are checked against the allowlist. With `base`, a refusal
    ends with the notes of `grown`."""
    allowed: dict[str, int] = json.loads(allowlist.read_text())
    if only is not None and not shrink:
        selected: Iterable[str] = sorted(set(only))
        over: dict[str, int] = {}
        subset: dict[str, int] = {}
        for rel in selected:
            if not _in_scope(rel):
                continue
            if rel in allowed:
                subset[rel] = allowed[rel]
            path = root / rel
            if path.is_file():
                count = _line_count(path)
                if count > LIMIT:
                    over[rel] = count
        allowed = subset
    else:
        over = lengths(root)
    if shrink:
        allowed = {p: min(c, over[p]) for p, c in sorted(allowed.items()) if p in over}
        allowlist.write_text(json.dumps(allowed, indent=2) + "\n")
    found = problems(over, allowed)
    if found and base:
        listed = {p: c for p, c in over.items() if p not in allowed}
        found += grown(root, listed, base)
    return found


def due(root: Path) -> list[tuple[str, int]]:
    """The files over the limit that the check still passes, longest first."""
    found = [(p, c) for p, c in lengths(root).items() if c <= REFUSED]
    return sorted(found, key=lambda entry: (-entry[1], entry[0]))


def step(*args: str) -> int:
    """The `file-length` check; `--shrink` also lowers the allowlist to the files' lengths,
    and `--due` only lists the files due a split."""
    if "--due" in args:
        for path, count in due(paths.REPO):
            print(f"{count} {path}")
        return 0
    found = check(paths.REPO, ALLOWLIST, "--shrink" in args)
    for line in found:
        print(f"file-length: {line}")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(step(*sys.argv[1:]))

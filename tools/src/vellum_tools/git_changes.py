"""What Git says changed: the few helpers that both the draft checks and the module checks use.

They live apart from `draft_scope`, which imports the card translator. A check family declares
every module its adapter imports, so the `module` family would otherwise rerun on a replay after
an edit to any card tool."""

from __future__ import annotations

import subprocess
from collections.abc import Iterable
from pathlib import Path


class GitFailed(Exception):
    """Git could not say what changed."""


def git(root: Path, *args: str, stdin: str | None = None) -> bytes:
    try:
        out = subprocess.run(
            ["git", "-C", str(root), *args],
            capture_output=True,
            input=None if stdin is None else stdin.encode(),
        )
    except OSError as error:
        raise GitFailed(str(error)) from error
    if out.returncode != 0:
        said = out.stderr.decode(errors="replace").strip()
        raise GitFailed(f"git {args[0]}: {said}")
    return out.stdout


def fork_point(root: Path, base: str) -> str | None:
    """The commit the tree's own changes start from: where it left `base`. None when the tree
    has no change of its own, because `HEAD` is `base` or an older commit of its branch and no
    file is edited. That is the tree of a tip verification, which checks every draft."""
    fork = git(root, "merge-base", base, "HEAD").decode().strip()
    head = git(root, "rev-parse", "HEAD").decode().strip()
    if fork == head and not git(root, "status", "--porcelain"):
        return None
    return fork


def changed_paths(root: Path, fork: str) -> dict[str, str | None]:
    """Every path that differs between `fork` and the working tree, new files included, with
    the id of the file's blob at `fork`, or None when it was not there."""
    tracked = git(
        root, "diff", "--raw", "--no-abbrev", "--no-renames", "-z", fork, "--"
    ).split(b"\0")
    found: dict[str, str | None] = {}
    # Records are `:<old mode> <new mode> <old id> <new id> <status>`, each then its path.
    for record, path in zip(tracked[::2], tracked[1::2]):
        _, _, old, _, status = record.decode().split()
        if status == "U":
            raise GitFailed(f"{path.decode()} is unmerged")
        found[path.decode()] = None if status == "A" else old
    for path in git(root, "ls-files", "--others", "--exclude-standard", "-z").split(
        b"\0"
    ):
        if path:
            found.setdefault(path.decode(), None)
    return dict(sorted(found.items()))


def blobs(
    root: Path, objects: Iterable[str], *, allow_missing: bool = False
) -> dict[str, str]:
    """Read blobs by object ID or revision and path, in one Git process.
    Missing objects raise an error unless `allow_missing` is set.
    """
    wanted = sorted(set(objects))
    if not wanted:
        return {}
    out = git(root, "cat-file", "--batch", stdin="".join(f"{i}\n" for i in wanted))
    found: dict[str, str] = {}
    at = 0
    # Each answer is `<id> blob <size>`, the content and a newline, or `<id> missing`.
    for blob in wanted:
        end = out.find(b"\n", at)
        head = out[at:end].split()
        if end >= 0 and allow_missing and out[at:end] == f"{blob} missing".encode():
            at = end + 1
            continue
        if end < 0 or len(head) != 3 or head[1] != b"blob":
            raise GitFailed(f"git cat-file: cannot read {blob}")
        start, size = end + 1, int(head[2])
        if len(out) <= start + size:
            raise GitFailed(f"git cat-file: {blob} is cut short")
        found[blob] = out[start : start + size].decode()
        at = start + size + 1
    return found

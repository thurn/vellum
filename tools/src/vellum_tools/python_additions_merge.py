"""The git merge driver for the Python lists of card wording: `card_words.py` and the tests that
add wordings (.gitattributes names them).

Two changes that each add a wording or a test at the same place of one of these files conflict
in git's text merge. Keeping both sides' lines is not safe in Python by itself: an indented line
appended to the last function, beside a new function, becomes part of the new one, and a second
function or dict key of one name silently replaces the first.

The driver starts from git's text merge. Where both sides only added lines at one place, the
file holds ours' lines and then theirs' when each side's lines are whole definitions of the
module or of a class, or whole entries of one list, set or dict, and they are that in the merged
file and in the file with that side's lines alone, inside the same class, function or literal.

The driver refuses a result that `ast` can't parse, and one where both sides added a definition
of one name, a dict key or an equal list or set entry to one place, even when git's text merge
is clean. Everything else is a conflict.

Ours, the call from git and the exit status are as in `additions_merge`. Standard library only:
git runs this file without `vl`'s environment.
"""

from __future__ import annotations

import ast
import io
import sys
import tokenize
from collections import Counter
from dataclasses import dataclass
from pathlib import Path

# git runs this file alone, so the package's folder may not be on the path.
sys.path.append(str(Path(__file__).resolve().parents[1]))

from vellum_tools.additions_merge import MARKER, SLIDE, Conflict, text_merge

# The driver's name in .gitattributes and the repository's config.
NAME: str = "python-additions"
# This file, from the worktree's top folder, where git runs merge drivers.
SCRIPT: str = "tools/src/vellum_tools/python_additions_merge.py"

Position = tuple[int, int]
Container = tuple[str, ...]


@dataclass(frozen=True)
class Item:
    """A definition, or an entry of a list, set or dict."""

    # The class, function or literal that holds it.
    container: Container
    # What a second one in the same container would repeat or replace.
    key: str
    # Lines count from 1 and columns are in characters, as `tokenize` counts them.
    start: Position
    end: Position


@dataclass(frozen=True)
class Hunk:
    """The lines both sides added at one place, which begins after `at` lines of the text that
    holds neither."""

    at: int
    ours: list[str]
    theirs: list[str]


def items(text: str) -> list[Item]:
    """Every definition of the module and its classes, and every entry of a list, set or dict
    that is not inside an entry of another list or set."""
    lines: list[str] = text.splitlines()
    found: list[Item] = []

    def place(line: int, byte: int) -> Position:
        return line, len(lines[line - 1].encode()[:byte].decode(errors="ignore"))

    def add(path: Container, key: str, first: ast.expr, last: ast.expr) -> None:
        assert last.end_lineno is not None and last.end_col_offset is not None
        start = place(first.lineno, first.col_offset)
        end = place(last.end_lineno, last.end_col_offset)
        found.append(Item(path, key, start, end))

    def body(path: Container, statements: list[ast.stmt]) -> None:
        for index, node in enumerate(statements):
            name = None
            if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
                name = node.name
                first = min(n.lineno for n in [node, *node.decorator_list])
            elif isinstance(node, (ast.Assign, ast.AnnAssign)):
                targets = (
                    node.targets if isinstance(node, ast.Assign) else [node.target]
                )
                name = ", ".join(ast.unparse(target) for target in targets)
                first = node.lineno
            if name is None:
                walk((*path, str(index)), node)
                continue
            assert node.end_lineno is not None and node.end_col_offset is not None
            end = place(node.end_lineno, node.end_col_offset)
            found.append(Item(path, name, (first, 0), end))
            walk((*path, name), node)

    def walk(path: Container, node: ast.AST) -> None:
        if isinstance(node, (ast.List, ast.Set)):
            for element in node.elts:
                add(path, ast.dump(element), element, element)
        elif isinstance(node, ast.Dict):
            for key, value in zip(node.keys, node.values):
                if key is None:
                    walk((*path, "**"), value)
                    continue
                add(path, ast.dump(key), key, value)
                walk((*path, ast.dump(key)), value)
        elif isinstance(node, (ast.Module, ast.ClassDef)):
            if isinstance(node, ast.ClassDef):
                for index, decorator in enumerate(node.decorator_list):
                    walk((*path, f"@{index}"), decorator)
            body(path, node.body)
        else:
            for field, value in ast.iter_fields(node):
                for index, child in enumerate(
                    value if isinstance(value, list) else [value]
                ):
                    if isinstance(child, ast.AST):
                        walk((*path, f"{field}{index}"), child)

    walk((), ast.parse(text))
    return found


class Version:
    """One parsed version of the file, in which blocks of added lines are looked up."""

    def __init__(self, text: str) -> None:
        try:
            self.items: list[Item] = items(text)
            self.tokens: list[tokenize.TokenInfo] = list(
                tokenize.generate_tokens(io.StringIO(text).readline)
            )
        except (SyntaxError, ValueError, tokenize.TokenError) as error:
            raise Conflict(f"the additions do not parse: {error}") from error

    def container(self, first: int, count: int) -> Container:
        """What holds the `count` lines from line `first`, when they are whole definitions or
        entries of one container. Raises `Conflict` when they are anything else."""
        last = first + count - 1
        inside: list[Item] = []
        for item in self.items:
            start, end = item.start[0], item.end[0]
            if first <= start and end <= last:
                inside.append(item)
            elif start <= last and end >= first and not (start <= first <= last <= end):
                raise Conflict("an addition ends inside an entry")
        outer: list[Item] = []
        for item in sorted(inside, key=lambda i: (i.start, (-i.end[0], -i.end[1]))):
            if not outer or item.start >= outer[-1].end:
                outer.append(item)
        if len({item.container for item in outer}) != 1:
            raise Conflict(
                "an addition is not whole entries of one list or definitions"
            )
        depth = 0
        for token in self.tokens:
            if not first <= token.start[0] <= last:
                continue
            if token.type == tokenize.OP:
                depth += (token.string in ("(", "[", "{")) - (
                    token.string in (")", "]", "}")
                )
                if depth < 0:
                    raise Conflict("an addition begins inside an entry")
                if token.string in ("(", ")", ","):
                    continue
            elif token.type in (
                tokenize.COMMENT,
                tokenize.NL,
                tokenize.NEWLINE,
                tokenize.INDENT,
                tokenize.DEDENT,
                tokenize.ENDMARKER,
            ):
                continue
            if not any(i.start <= token.start and token.end <= i.end for i in outer):
                raise Conflict("an addition holds more than whole entries")
        if depth:
            raise Conflict("an addition ends inside an entry")
        return outer[0].container


def split(marked: str) -> tuple[list[str], list[Hunk]]:
    """A text merge that shows the base version too, as the lines both sides hold and the places
    where each added some."""
    kept: list[str] = []
    hunks: list[Hunk] = []
    parts: list[list[str]] = []
    for line in marked.splitlines(keepends=True):
        mark = line[0] if line[:MARKER] == line[0] * MARKER else ""
        if mark in ("<", "|", "="):
            parts.append([])
        elif mark == ">":
            ours, base, theirs = parts
            if base:
                raise Conflict("both sides changed the same lines")
            hunks.append(Hunk(len(kept), ours, theirs))
            parts = []
        else:
            (parts[-1] if parts else kept).append(line)
    return kept, hunks


def assembled(
    kept: list[str], hunks: list[Hunk], ours: bool, theirs: bool
) -> tuple[Version, list[int]]:
    """The file with those sides' added lines, and the line each hunk begins at."""
    lines: list[str] = []
    starts: list[int] = []
    done = 0
    for hunk in hunks:
        lines += kept[done : hunk.at]
        done = hunk.at
        starts.append(len(lines) + 1)
        lines += (hunk.ours if ours else []) + (hunk.theirs if theirs else [])
    return Version("".join(lines + kept[done:])), starts


def check_hunks(kept: list[str], hunks: list[Hunk]) -> None:
    """Checks each hunk, and raises `Conflict` for one that is no whole entries.

    Git may show an addition as starting a few lines down, such as below the `(` that the entry
    under it begins with too. The same change is those lines and the rest, added further up.
    """
    both, at_both = assembled(kept, hunks, True, True)
    alone = (
        assembled(kept, hunks, True, False),
        assembled(kept, hunks, False, True),
    )
    floor = 0
    for index, hunk in enumerate(hunks):
        room = min(SLIDE, hunk.at - floor, len(hunk.ours) - 1, len(hunk.theirs) - 1)
        why = Conflict("nothing was added")
        for up in range(room + 1):
            above = kept[hunk.at - up : hunk.at]
            if up and not (hunk.ours[-up:] == above == hunk.theirs[-up:]):
                continue
            try:
                paths: set[Container] = set()
                skipped = 0
                for side, (version, starts) in zip((hunk.ours, hunk.theirs), alone):
                    path = version.container(starts[index] - up, len(side))
                    merged = both.container(at_both[index] - up + skipped, len(side))
                    paths |= {path, merged}
                    skipped += len(side)
                if len(paths) != 1:
                    raise Conflict("an addition would move into another definition")
                break
            except Conflict as conflict:
                why = conflict if up == 0 else why
        else:
            raise why
        floor = hunk.at


def check_names(base: str, ours: str, theirs: str, merged: str) -> None:
    """Raises `Conflict` when the merged file holds what each side added to one container under
    one name, key or value, or does not parse."""
    old, mine, other, new = (
        Counter((item.container, item.key) for item in Version(text).items)
        for text in (base, ours, theirs, merged)
    )
    for found, count in new.items():
        added = mine[found] - old[found], other[found] - old[found]
        if count > 1 and min(added) > 0 and count > old[found] + max(added):
            raise Conflict(f"both sides add `{found[1][:80]}`")


def merge(base: Path, ours: Path, theirs: Path) -> str:
    """The merged text of the file from its three versions. Raises `Conflict`."""
    merged, clean = text_merge(base, ours, theirs)
    if not clean:
        options = ("--diff3", f"--marker-size={MARKER}")
        kept, hunks = split(text_merge(base, ours, theirs, options)[0])
        check_hunks(kept, hunks)
        lines: list[str] = []
        done = 0
        for hunk in hunks:
            lines += kept[done : hunk.at] + hunk.ours + hunk.theirs
            done = hunk.at
        merged = "".join(lines + kept[done:])
    old, mine, other = (p.read_text(encoding="utf-8") for p in (base, ours, theirs))
    check_names(old, mine, other, merged)
    return merged


def main(argv: list[str]) -> int:
    """Git's call: `%O %A %B [%P]`. Writes the merge into the `%A` file and returns 0, or on a
    conflict leaves git's text merge there, with any conflict markers, and returns 1."""
    base, ours, theirs = [Path(a) for a in argv[:3]]
    shown = argv[3] if len(argv) > 3 else "a Python file"
    try:
        merged = merge(base, ours, theirs)
        status = 0
    except (Conflict, UnicodeDecodeError) as conflict:
        print(f"{NAME}: {shown}: {conflict}", file=sys.stderr)
        labels = [
            part
            for side in ("ours", "base", "theirs")
            for part in ("-L", f"{shown} ({side})")
        ]
        merged, _ = text_merge(base, ours, theirs, labels)
        status = 1
    ours.write_text(merged, encoding="utf-8", newline="\n")
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

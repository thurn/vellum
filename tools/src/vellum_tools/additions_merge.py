"""The git merge driver for the Rust files under `engine/crates/`, `client/crates/` and
`ignite/crates/`.

Two changes in flight that each add a variant, a match arm, a function or a test at the same
place of one file conflict in git's text merge, although neither touches what the other wrote.
The landing that comes second is then refused, its worker rebases by hand and keeps both
additions, and every product below the cards is built again on the new base. On December 24, 2026
that was the cause of most of the moved bases in the four landings that were read for it.

The driver starts from git's text merge and leaves a merge that is clean as it is. When the text
merge conflicts, it does these things:

- An import list (`use path::{...};`) that both sides changed holds what either side added and
  not what either removed.
- Where both sides only added lines at one place, and each side's lines are whole entries of a
  list or whole items (see `entries`), the file holds ours' lines and then theirs'.
- Where both sides changed a count that names the last variant of an enum
  (`const COUNT: usize = Self::Last as usize + 1;`) to name their own, it names theirs', which
  is the last one in the merged enum.
- Where such entries continue one count (`(Memo::Last, 59),`), theirs' go on after ours'.
- `rustfmt` formats the result, which also shows that it is still Rust.

Everything else is a conflict, with git's conflict markers left in the file: lines that either
side changed or removed (but for such a count), statements (their order matters), an entry that both sides add, and a
number that both sides changed alike, such as the length of the list that both added to.

Ours is the commit that is already on the branch being rebased onto, in `git rebase` and in
`git merge-tree <onto> <commit>` alike, so what has landed keeps its place and number.

A merged file is not known to compile. A landing judges it as it judges any file that both
sides changed: it compiles the replayed commit before it pushes it.

Git runs the driver from the worktree's top folder as `python3 <this file> %O %A %B %P`
(`vellum_tools.merge_drivers` sets that up). It writes the result into the `%A` file and exits
0, or 1 on a conflict. Standard library only: git runs this file alone, not through `vl`'s
environment.
"""

from __future__ import annotations

import difflib
import re
import subprocess
import sys
from collections.abc import Sequence
from pathlib import Path

# The driver's name in .gitattributes and the repository's config.
NAME: str = "rust-additions"
# This file, from the worktree's top folder, where git runs merge drivers.
SCRIPT: str = "tools/src/vellum_tools/additions_merge.py"

# Longer than git's own markers, so that no line of a source file is taken for one.
MARKER: int = 40
# How far an added block is moved up to find where its entries begin (see `aligned`).
SLIDE: int = 60

# What a line's brackets are counted without: comments, strings and character literals.
NOT_CODE: re.Pattern[str] = re.compile(
    r"""//.*|r(\#*)".*?"\1|"(?:\\.|[^"\\])*"|'(?:\\.[^']*|[^'\\])'"""
)
VISIBILITY: str = r"(?:pub(?:\([^)]*\))? )?"
ITEM: re.Pattern[str] = re.compile(
    VISIBILITY
    + r"(?:(?:const |async |unsafe )*fn|const|static|struct|enum|type|trait|impl|mod|use)\b"
)
STATEMENT: re.Pattern[str] = re.compile(
    r"(?:let|if|else|for|while|loop|match|return|break|continue|unsafe)\b"
)
# A function, or a variant or field with nothing before its name.
NAMED: re.Pattern[str] = re.compile(
    VISIBILITY
    + r"(?:(?:const |async |unsafe )*fn )?(\w+)(?=[(<{,:]| \{| =)(?!::)(?!.*=>)"
)
# One more pattern of a match arm, `| Memo::Cast`, on a line or lines of its own.
ALTERNATIVE: re.Pattern[str] = re.compile(r"\| [A-Z&(]")
# An entry that ends with its number in a count: `Name = 7,` or `(Name, 7),`.
NUMBERED: re.Pattern[str] = re.compile(r"((?:[^=!<>]=|,) )(\d+)(\)?,)$")
# A count that names the last variant of an enum.
LAST: re.Pattern[str] = re.compile(
    rf"( *{VISIBILITY}const \w+: usize = Self::)(\w+)( as usize \+ 1;\n)"
)
IMPORTS: re.Pattern[str] = re.compile(
    rf"^(?P<head> *{VISIBILITY}use [\w:]+::\{{)(?P<names>[^{{}};/]*)\}};\n",
    re.MULTILINE,
)


class Conflict(Exception):
    """The two sides' changes need a person or an agent to merge them."""


def code(line: str) -> str:
    """A line without its comment, strings and surrounding spaces."""
    return NOT_CODE.sub(lambda m: "" if m[0].startswith("//") else "''", line).strip()


def entries(lines: list[str]) -> list[list[str]]:
    """The whole list entries or items that `lines` hold, each with the comments and attributes
    above it. Raises `Conflict` when they hold anything else, such as a statement or a part of
    an entry."""
    found: list[list[str]] = []
    entry: list[str] = []
    first = ""
    depth = 0
    for line in lines:
        entry.append(line)
        text = code(line)
        if not text or (not first and text.startswith("#[") and text.endswith("]")):
            continue
        first = first or text
        for char in text:
            depth += (char in "([{") - (char in ")]}")
            if depth < 0:
                raise Conflict("an addition begins inside an entry")
        if depth == 0 and ALTERNATIVE.match(first) and "=>" not in text:
            found.append(entry)
            entry, first = [], ""
        elif depth == 0 and text[-1] in ",;}":
            item = ITEM.match(first) is not None
            if STATEMENT.match(first) or (text[-1] == ";" and not item):
                raise Conflict("both sides add statements")
            if text[-1] == "}" and not item and "=>" not in "".join(entry):
                raise Conflict("both sides add blocks")
            if text[-1] == "," and item:
                continue
            found.append(entry)
            entry, first = [], ""
    if first or any(line.strip() for line in entry):
        raise Conflict("an addition ends inside an entry")
    if not found:
        raise Conflict("an addition holds no entry")
    found[-1].extend(entry)
    return found


def name(entry: list[str]) -> str:
    """What an entry adds: the function's or the variant's name, or else its first line of code
    up to its value or body."""
    line = next(
        line for line in entry if code(line) and not code(line).startswith("#[")
    )
    first = code(line)
    if first.startswith("''"):
        # A string names the entry, so it is read with what it says.
        said = NOT_CODE.sub(lambda m: "" if m[0].startswith("//") else m[0], line)
        return said.split("=>")[0].strip(" |,\n")
    if named := NAMED.match(first):
        return named[1]
    return re.split(r"=>| = |\{|, \d+\)", first)[0].strip(" |,;")


def number(entry: list[str]) -> int | None:
    """The number an entry ends with, if it is in a count."""
    last = next((t for t in map(code, reversed(entry)) if t), "")
    found = NUMBERED.search(last)
    return int(found[2]) if found else None


def renumbered(
    before: list[str], ours: list[list[str]], theirs: list[list[str]]
) -> list[list[str]]:
    """Theirs' entries, numbered after ours' when both go on with the count of the entry above
    them. Raises `Conflict` when one number is in both sides and they are no such count.
    """
    mine, other = [number(e) for e in ours], [number(e) for e in theirs]
    if not {n for n in mine if n is not None} & {n for n in other if n is not None}:
        return theirs
    last = number([line for line in before if code(line)][-1:])
    if last is None or any(
        numbers != list(range(last + 1, last + 1 + len(numbers)))
        for numbers in (mine, other)
    ):
        raise Conflict("both sides add one number")
    moved: list[list[str]] = []
    for entry, new in zip(theirs, range(last + 1 + len(ours), sys.maxsize)):
        at = max(i for i, line in enumerate(entry) if code(line))
        line, count = re.subn(r"\b\d+(\)?,)$", rf"{new}\1", entry[at].rstrip("\n"))
        if count != 1:
            raise Conflict("a numbered entry ends with a comment")
        moved.append([*entry[:at], line + "\n", *entry[at + 1 :]])
    return moved


def aligned(
    before: list[str], ours: list[str], theirs: list[str]
) -> tuple[int, list[list[str]], list[list[str]]]:
    """The entries of both additions, and how many lines further up they begin.

    Git shows an added function as `fn new() {}`, a blank line and `#[test]` when the function
    below has that attribute too. The same change is the attribute, the function and the blank
    line, added one line further up."""
    why = Conflict("nothing was added")
    for up in range(min(SLIDE, len(before), len(ours) - 1, len(theirs) - 1) + 1):
        above = before[len(before) - up :]
        if up and not (ours[-up:] == above == theirs[-up:]):
            continue
        try:
            sides = [entries(above + side[: len(side) - up]) for side in (ours, theirs)]
        except Conflict as conflict:
            why = conflict if up == 0 else why
            continue
        return up, sides[0], sides[1]
    raise why


def both(before: list[str], ours: list[str], theirs: list[str]) -> list[str]:
    """`before`, the lines above a place where both sides added lines, and then both additions."""
    up, mine, other = aligned(before, ours, theirs)
    if twice := {name(e) for e in mine} & {name(e) for e in other}:
        raise Conflict(f"both sides add `{sorted(twice)[0]}`")
    kept = before[: len(before) - up]
    other = renumbered(kept, mine, other)
    return (
        kept + [line for entry in mine + other for line in entry] + before[len(kept) :]
    )


def merge_imports(base: str, ours: str, theirs: str) -> tuple[str, str, str]:
    """The three versions, each with the merged list in place of an import list that both sides
    changed."""
    texts = [base, ours, theirs]
    lists = [{m["head"]: m for m in IMPORTS.finditer(text)} for text in texts]
    for head in lists[0].keys() & lists[1].keys() & lists[2].keys():
        if any(text.count(head) != 1 for text in texts):
            continue
        old, mine, other = (
            [n.strip() for n in side[head]["names"].split(",") if n.strip()]
            for side in lists
        )
        if mine == old or other == old:
            continue
        added = [n for n in other if n not in old and n not in mine]
        names = [n for n in mine if n in other or n not in old] + added
        merged = f"{head}{', '.join(names)}}};\n"
        texts = [
            text.replace(side[head][0], merged) for text, side in zip(texts, lists)
        ]
    return texts[0], texts[1], texts[2]


def same_numbers(base: str, ours: str, theirs: str) -> None:
    """Raises `Conflict` when both sides changed one line alike and it holds a number: both
    counted their own addition, and the merge has two."""
    old: list[str] = base.splitlines()

    def changes(side: str) -> set[tuple[int, int, str]]:
        new = side.splitlines()
        blocks = difflib.SequenceMatcher(None, old, new, autojunk=False).get_opcodes()
        return {
            (i1, i2, "\n".join(new[j1:j2]))
            for kind, i1, i2, j1, j2 in blocks
            if kind == "replace"
        }

    for start, end, text in changes(ours) & changes(theirs):
        if re.findall(r"\d+", text) != re.findall(r"\d+", "\n".join(old[start:end])):
            raise Conflict("both sides changed one number alike")


def text_merge(
    base: Path, ours: Path, theirs: Path, options: Sequence[str] = ()
) -> tuple[str, bool]:
    """Git's text merge of three files, and whether it is free of conflicts."""
    done = subprocess.run(
        ["git", "merge-file", "-p", *options, str(ours), str(base), str(theirs)],
        capture_output=True,
        check=False,
    )
    # The exit status is the number of conflicts, up to 127, and higher for an error.
    if done.returncode > 127 or done.returncode < 0:
        raise OSError(done.stderr.decode("utf-8", "replace").strip())
    return done.stdout.decode("utf-8"), done.returncode == 0


def last_variant(base: list[str], ours: list[str], theirs: list[str]) -> str | None:
    """The variant theirs' count names, when the three versions of the lines are one count of
    an enum's variants and each side names another one as the last."""
    if not len(base) == len(ours) == len(theirs) == 1:
        return None
    found = [LAST.fullmatch(side[0]) for side in (base, ours, theirs)]
    old, mine, other = found
    if not old or not mine or not other:
        return None
    if len({m[1] + m[3] for m in (old, mine, other)}) != 1:
        return None
    return other[2] if len({old[2], mine[2], other[2]}) == 3 else None


def check_last(text: str, variant: str) -> None:
    """Raises `Conflict` unless `variant` is the last one of its enum in the merged `text`."""
    for body in re.findall(
        r"^( *)(?:pub(?:\([^)]*\))? )?enum \w+ \{\n(.*?)^\1\}", text, re.M | re.S
    ):
        names = re.findall(rf"^{body[0]}    ([A-Z]\w*)", body[1], re.M)
        if variant in names:
            if names[-1] != variant:
                raise Conflict(f"the count names `{variant}`, which is not the last")
            return
    raise Conflict(f"no enum has the counted variant `{variant}`")


def resolve(text: str) -> str:
    """A text merge with its conflicts resolved, from one that shows the base version too."""
    merged: list[str] = []
    parts: list[list[str]] = []
    counted: list[str] = []
    for line in text.splitlines(keepends=True):
        mark = line[0] if line[:MARKER] == line[0] * MARKER else ""
        if mark in ("<", "|", "=") and mark:
            parts.append([])
        elif mark == ">":
            ours, base, theirs = parts
            if not base:
                merged = both(merged, ours, theirs)
            elif variant := last_variant(base, ours, theirs):
                counted.append(variant)
                merged += theirs
            else:
                raise Conflict("both sides changed the same lines")
            parts = []
        else:
            (parts[-1] if parts else merged).append(line)
    for variant in counted:
        check_last("".join(merged), variant)
    return "".join(merged)


def formatted(text: str, shown: str) -> str:
    """The text as `rustfmt` formats the file `shown`, whose path is from the worktree's top
    folder. Raises `Conflict` when it is no Rust or there is no `rustfmt`."""
    config = next(
        (p for p in Path(shown).parents if (p / "rustfmt.toml").is_file()), Path()
    )
    try:
        done = subprocess.run(
            ["rustfmt", "--edition", "2024", "--config-path", str(config)],
            input=text.encode("utf-8"),
            capture_output=True,
            check=False,
        )
    except OSError as error:
        raise Conflict(f"rustfmt did not run: {error}") from error
    if done.returncode != 0:
        raise Conflict("rustfmt refuses both additions together")
    return done.stdout.decode("utf-8")


def merge(base: Path, ours: Path, theirs: Path, shown: str) -> str:
    """The merged text of the file from its three versions, which it may rewrite. Raises
    `Conflict`."""
    text, clean = text_merge(base, ours, theirs)
    if clean:
        return text
    paths = (base, ours, theirs)
    versions = merge_imports(*(p.read_text(encoding="utf-8") for p in paths))
    same_numbers(*versions)
    for path, version in zip(paths, versions):
        path.write_text(version, encoding="utf-8", newline="\n")
    marked = text_merge(base, ours, theirs, ("--diff3", f"--marker-size={MARKER}"))[0]
    return formatted(resolve(marked), shown)


def main(argv: list[str]) -> int:
    """Git's call: `%O %A %B [%P]`. Writes the merge into the `%A` file and returns 0, or on a
    conflict leaves git's text merge with conflict markers there and returns 1."""
    base, ours, theirs = paths = [Path(a) for a in argv[:3]]
    shown = argv[3] if len(argv) > 3 else "a Rust file"
    before = [p.read_bytes() for p in paths]
    try:
        merged = merge(base, ours, theirs, shown)
        status = 0
    except (Conflict, UnicodeDecodeError) as conflict:
        print(f"{NAME}: {shown}: {conflict}", file=sys.stderr)
        for path, content in zip(paths, before):
            path.write_bytes(content)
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

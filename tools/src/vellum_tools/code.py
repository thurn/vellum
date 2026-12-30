"""`just code`: read Rust by symbol instead of by line range.

A tool result stays in an agent's context and is read again on every later request, so reading
400 lines to find one function costs far more than the function. `outline` lists a file's items
with their lines, `show` prints whole definitions by name, and `uses` lists where a name occurs.
Each bounds what it prints. The definitions come from `rust_items.py`, which reads the text of
the source: nothing is compiled and no server runs.
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
from collections import defaultdict
from collections.abc import Iterable
from pathlib import Path

from . import paths
from .rust_items import Item, bounded, outline, parse

# About 5,000 tokens of Rust.
OUTLINE_CHARS: int = 12_000
ITEM_CHARS: int = 12_000
USES_CHARS: int = 8_000
# The list of a name that was asked for under the wrong owner, which is less likely to help.
GUESS_CHARS: int = 1_500
USES_PER_FILE: int = 3
LINE_CHARS: int = 160
# A name with more definitions than this gets a list of them instead of their text.
DEFINITIONS: int = 4
CARDS: str = "engine/cards/"
DEFINES: str = (
    r"(fn|struct|enum|union|trait|type|const|static|mod|macro_rules!)[[:space:]]+(mut[[:space:]]+)?"
)


class CodeError(Exception):
    """A request that names nothing in the tree."""


def git(root: Path, *args: str) -> list[str]:
    """The lines a git command prints. `git grep` exits 1 when it finds nothing."""
    done = subprocess.run(
        ["git", *args], cwd=root, capture_output=True, text=True, encoding="utf-8"
    )
    if done.returncode > 1:
        raise CodeError(done.stderr.strip())
    return done.stdout.splitlines()


def scope(within: str | None) -> list[str]:
    """The pathspec for Rust files whose path contains `within`."""
    if within and within.endswith(".rs"):
        return [f"*{within}"]
    return [f"*{within}*.rs"] if within else ["*.rs"]


def grep(root: Path, flags: str, pattern: str, within: str | None) -> list[str]:
    return git(root, "grep", "--untracked", flags, "-e", pattern, "--", *scope(within))


def find_file(root: Path, cwd: Path, given: str) -> Path:
    """The file `given` names, from the current directory, the checkout's root, or as the end
    of one tracked path."""
    for base in (cwd, root):
        if (base / given).is_file():
            return (base / given).resolve()
    ending = given.removeprefix("./")
    found = [
        p
        for p in git(root, "ls-files", "-co", "--exclude-standard", "--", "*.rs")
        if p == ending or p.endswith("/" + ending)
    ]
    if len(found) == 1:
        return root / found[0]
    if found:
        raise CodeError(
            f"{given} names {len(found)} files: {' '.join(sorted(found)[:8])}"
        )
    raise CodeError(f"no Rust file {given}")


def relative(root: Path, path: Path) -> str:
    try:
        return path.relative_to(root).as_posix()
    except ValueError:
        return path.as_posix()


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def outline_file(root: Path, path: Path) -> str:
    text = read(path)
    name = relative(root, path)
    lines = outline(parse(text))
    body = bounded(lines, OUTLINE_CHARS, f"just code show {name}:<line>")
    return f"{name} ({len(text.splitlines())} lines)\n{body}"


def walk(items: list[Item], parent: str = "") -> list[tuple[str, Item]]:
    """Every item below `items` with the name of the item that holds it."""
    found: list[tuple[str, Item]] = []
    for item in items:
        found.append((parent, item))
        found.extend(walk(item.children, item.name))
    return found


def text_of(root: Path, path: Path, item: Item, full: bool) -> str:
    """An item's source under its path and lines. One that is too long becomes an outline of
    what it holds, or its first lines when it holds no items."""
    name = relative(root, path)
    lines = read(path).split("\n")[item.first - 1 : item.last]
    head = f"== {name}:{item.first}-{item.last}"
    if full or sum(len(line) + 1 for line in lines) <= ITEM_CHARS:
        return "\n".join([head, *lines])
    if item.children:
        body = bounded(outline([item]), ITEM_CHARS, "--full prints the item")
        return f"{head} (outline: {len(lines)} lines, --full prints them)\n{body}"
    return f"{head}\n{bounded(lines, ITEM_CHARS, '--full prints them')}"


def at_line(root: Path, path: Path, line: int, full: bool) -> str:
    """The innermost item holding `line`; for a variant, the variant."""
    holding = [i for _, i in walk(parse(read(path))) if i.first <= line <= i.last]
    if not holding:
        raise CodeError(f"no item at {relative(root, path)}:{line}")
    return text_of(root, path, holding[-1], full)


def definitions(root: Path, symbol: str, within: str | None) -> list[tuple[Path, Item]]:
    """The items `symbol` names. `Owner::name` is a method, associated item or variant of
    `Owner`, or an item in the module file `owner.rs` or `owner/`."""
    *owners, name = symbol.split("::")
    owner = owners[-1] if owners else ""
    if not re.fullmatch(r"\w+", name) or (owner and not re.fullmatch(r"\w+", owner)):
        raise CodeError(f"{symbol} is not a name, Owner::name or file.rs:line")
    files = set(grep(root, "-lwE", DEFINES + name, within))
    if owner:
        both = grep(
            root,
            "-lwE",
            rf"(enum|impl|trait|mod)([^[:alnum:]_].*)?[^[:alnum:]_]{owner}",
            within,
        )
        named = set(grep(root, "-lw", name, within))
        files |= set(both) & named
    found = named_in(root, files, name)
    if not owner:
        found = [f for f in found if f[2].kind != "variant"]
    else:
        exact = [f for f in found if f[0] == owner]
        found = exact or [
            f for f in found if owner in (f[1].stem, f[1].parent.name) and not f[0]
        ]
    return [(path, item) for _, path, item in found]


def named_in(
    root: Path, files: Iterable[str], name: str
) -> list[tuple[str, Path, Item]]:
    """The items called `name` in `files`, each with the name of the item that holds it."""
    return [
        (parent, root / file, item)
        for file in sorted(files)
        for parent, item in walk(parse(read(root / file)))
        if item.name == name and item.kind != "impl"
    ]


def elsewhere(root: Path, symbol: str, within: str | None) -> list[tuple[Path, Item]]:
    """The items `symbol` may mean when `definitions` finds none: variants given without their
    enum, or items whose owner was guessed wrong. Prefers the items with the most of the given
    owners in their path or their parent, such as the crate in `vellum_card::OneAtATime`.
    """
    *owners, name = symbol.split("::")
    files = set(grep(root, "-lwE", DEFINES + name, within))
    if not files:
        # A variant has no keyword to search for.
        files = set(grep(root, "-lwE", rf"^[[:space:]]+{name}", within))
    ranked: dict[int, list[tuple[Path, Item]]] = defaultdict(list)
    for parent, path, item in named_in(root, files, name):
        places = {parent, path.stem, *Path(relative(root, path)).parts}
        ranked[sum(owner in places for owner in owners)].append((path, item))
    return ranked[max(ranked)] if ranked else []


def show(root: Path, cwd: Path, symbol: str, within: str | None, full: bool) -> str:
    place = re.fullmatch(r"(.+\.rs):(\d+)(?:-\d+)?", symbol)
    if place:
        return at_line(root, find_file(root, cwd, place[1]), int(place[2]), full)
    found = definitions(root, symbol, within)
    note = ""
    if not found:
        found = elsewhere(root, symbol, within)
        name = symbol.split("::")[-1]
        note = (
            f"code: no item {symbol}, but {name} is defined here:\n"
            if name != symbol
            else f"code: {name} is a variant:\n"
        )
    if not found:
        raise CodeError(
            f"no definition of {symbol}: a macro may generate it, "
            f"so try just code uses {symbol.split('::')[-1]}"
        )
    if len(found) <= DEFINITIONS:
        return note + "\n".join(text_of(root, path, item, full) for path, item in found)
    lines = [
        f"{relative(root, path)}:{item.line}: {item.signature[:LINE_CHARS]}"
        for path, item in found
    ]
    listed = bounded(
        lines, GUESS_CHARS if note else USES_CHARS, "narrow with --in <path>"
    )
    return (
        f"{note}== {symbol.split('::')[-1] if note else symbol} has {len(found)} "
        "definitions; name one with "
        f"Owner::name, <file>:<line> or --in <path>\n{listed}"
    )


def uses(root: Path, symbol: str, within: str | None) -> str:
    """Where a name occurs outside imports and comments, by file, with card files last and
    only counted unless `within` asks for them."""
    if not re.fullmatch(r"\w+(::\w+)*", symbol):
        raise CodeError(f"{symbol} is not a name")
    by_file: dict[str, list[str]] = defaultdict(list)
    for hit in grep(root, "-nw", symbol, within):
        file, line, text = hit.split(":", 2)
        text = text.strip()
        if not text.startswith(("//", "use ", "pub use ", "pub(crate) use ")):
            by_file[file].append(f"  {line}: {text[:LINE_CHARS]}")
    if not by_file:
        raise CodeError(f"no use of {symbol}")
    cards = sorted(f for f in by_file if f.startswith(CARDS) and not within)
    others = sorted(set(by_file) - set(cards))
    total = sum(map(len, by_file.values()))
    lines = [f"== {symbol}: {total} uses in {len(by_file)} files"]
    if cards:
        lines.append(f"{len(cards)} card files, such as {' '.join(cards[:3])}")
    for file in others:
        hits = by_file[file]
        lines.append(f"{file} ({len(hits)})")
        lines.extend(hits[: None if len(others) == 1 else USES_PER_FILE])
    return bounded(lines, USES_CHARS, "narrow with --in <path>")


def run(args: argparse.Namespace) -> int:
    root, cwd = paths.REPO, Path.cwd()
    failed = 0
    for target in args.targets:
        try:
            if args.action == "outline":
                print(outline_file(root, find_file(root, cwd, target)))
            elif args.action == "show":
                print(show(root, cwd, target, args.within, args.full))
            else:
                print(uses(root, target, args.within))
        except CodeError as error:
            print(f"code: {error}", file=sys.stderr)
            failed = 1
    return failed


def register(sub: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = sub.add_parser("code", help="read Rust by symbol: outline, show and uses")
    p.set_defaults(func=run)
    actions = p.add_subparsers(dest="action", required=True)
    listed = actions.add_parser("outline", help="a file's items and their lines")
    listed.add_argument("targets", nargs="+", metavar="file")
    shown = actions.add_parser("show", help="whole definitions, by name")
    shown.add_argument(
        "targets", nargs="+", metavar="symbol", help="name, Owner::name or file.rs:line"
    )
    shown.add_argument("--full", action="store_true", help="print a long item whole")
    used = actions.add_parser("uses", help="where a name occurs, by file")
    used.add_argument("targets", nargs="+", metavar="symbol")
    for parser in (shown, used):
        parser.add_argument(
            "--in", dest="within", metavar="path", help="only paths containing this"
        )

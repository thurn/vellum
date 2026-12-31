"""`just code`: read Rust by symbol instead of by line range.

A tool result stays in an agent's context and is read again on every later request, so reading
400 lines to find one function costs far more than the function. `outline` lists a file's items
with their lines, `show` prints whole definitions by name, and `uses` lists where a name occurs.
Each bounds what it prints. `show` bounds a whole command: it prints the shortest definitions first
and lists those past the bound with their lines instead. `uses` only counts a name that occurs very
often, by crate or directory. The definitions come from `rust_items.py`, which reads the text
of the source: nothing is compiled and no server runs. A search reads every Rust file of the
checkout, which takes a second or more, so `show` searches for all its names at once.
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
from collections import defaultdict
from collections.abc import Iterable
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
from pathlib import Path

from . import paths
from .rust_items import Item, bounded, outline, parse

# About 5,000 tokens of Rust.
OUTLINE_CHARS: int = 12_000
ITEM_CHARS: int = 12_000
# All the definitions of one `show` command, so that naming many does not print a file's worth. It
# has room for one long definition and a few short ones: asking again for what was left out costs a
# request, which reads the whole conversation again.
SHOW_CHARS: int = 16_000
# The lines printed on each side of a `file.rs:line` that falls in a longer item.
AROUND: int = 20
USES_CHARS: int = 8_000
# The list of a name that was asked for under the wrong owner, which is less likely to help.
GUESS_CHARS: int = 1_500
USES_PER_FILE: int = 3
# A name with more uses than this outside card files gets counts instead of lines: a list of them in
# the order of their paths ends before it reaches most of the crates.
USES_LISTED: int = 100
LINE_CHARS: int = 160
# A name with more definitions than this gets a list of them instead of their text.
DEFINITIONS: int = 4
CARDS: str = "engine/cards/"
DEFINES: str = (
    r"\b(?:fn|struct|enum|union|trait|type|const|static|mod|macro_rules!)\s+(?:mut\s+)?"
)
OWNS: str = r"\b(?:enum|impl|trait|mod)\b(?:.*\W)?"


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


def holds_line(path: Path, line: int) -> bool:
    return any(i.first <= line <= i.last for i in parse(read(path)))


def find_file(root: Path, cwd: Path, given: str, line: int | None = None) -> Path:
    """The file `given` names, from the current directory, the checkout's root, or as the end
    of one tracked path. When it is the end of several, only those with an item at `line` count.
    """
    for base in (cwd, root):
        if (base / given).is_file():
            return (base / given).resolve()
    ending = given.removeprefix("./")
    files = git(root, "ls-files", "-co", "--exclude-standard", "--", "*.rs")
    # `kernel/src/lib.rs` is the end of `vellum_kernel/src/lib.rs`, when nothing matches better.
    found = [p for p in files if p == ending or p.endswith("/" + ending)] or [
        p for p in files if "/" in ending and p.endswith("_" + ending)
    ]
    at = ""
    if line is not None and len(found) > 1:
        holding = [p for p in found if (root / p).is_file()]
        holding = [p for p in holding if holds_line(root / p, line)]
        if holding:
            found = holding
            at = f" with an item at line {line}"
    if len(found) == 1:
        return root / found[0]
    if found:
        listed = bounded(sorted(found), GUESS_CHARS, "give more of the path")
        raise CodeError(f"{given} names {len(found)} files{at}:\n{listed}")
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


@dataclass
class Shown:
    """What `show` found for one symbol: the text to print, and the shorter line that stands for
    it when the command has printed enough."""

    text: str
    brief: str


def place_of(root: Path, path: Path, item: Item) -> str:
    return f"{relative(root, path)}:{item.first}-{item.last}"


def shown(root: Path, path: Path, item: Item, text: str) -> Shown:
    return Shown(text, f"{place_of(root, path, item)}: {item.signature[:LINE_CHARS]}")


def text_of(root: Path, path: Path, item: Item, full: bool) -> str:
    """An item's source under its path and lines. One that is too long becomes an outline of
    what it holds, or its first lines when it holds no items."""
    lines = read(path).split("\n")[item.first - 1 : item.last]
    head = f"== {place_of(root, path, item)}"
    if full or sum(len(line) + 1 for line in lines) <= ITEM_CHARS:
        return "\n".join([head, *lines])
    if item.children:
        body = bounded(outline([item]), ITEM_CHARS, "--full prints the item")
        return f"{head} (outline: {len(lines)} lines, --full prints them)\n{body}"
    return f"{head}\n{bounded(lines, ITEM_CHARS, '--full prints them')}"


def at_line(root: Path, path: Path, first: int, last: int, full: bool) -> Shown:
    """The innermost item holding the line `first`; for a variant, the variant. Of an item much
    longer than the lines asked for, only those lines and `AROUND` more on each side."""
    text = read(path)
    holding = [i for _, i in walk(parse(text)) if i.first <= first <= i.last]
    if not holding:
        raise CodeError(f"no item at {relative(root, path)}:{first}")
    item = holding[-1]
    start = max(item.first, first - AROUND)
    end = min(item.last, max(first, last) + AROUND)
    if full or (start, end) == (item.first, item.last):
        return shown(root, path, item, text_of(root, path, item, full))
    lines = text.split("\n")[start - 1 : end]
    head = (
        f"== {relative(root, path)}:{start}-{end}, part of {item.first}-{item.last}: "
        f"{item.signature[:LINE_CHARS]}"
    )
    body = bounded(lines, ITEM_CHARS, "ask for a later line")
    return shown(root, path, item, f"{head}\n{body}")


def matches(root: Path, pattern: str, within: str | None) -> list[tuple[str, str]]:
    """Each file and the text in it that `pattern`, a Perl regular expression, matches."""
    found = (hit.partition(":") for hit in grep(root, "-oP", pattern, within))
    return [(file, text) for file, _, text in found]


def files_by_name(
    root: Path, before: str, names: set[str], within: str | None
) -> dict[str, set[str]]:
    """The files in which each of `names` follows a match of `before`, from one search."""
    files: dict[str, set[str]] = defaultdict(set)
    if names:
        either = "|".join(sorted(names))
        for file, text in matches(root, rf"{before}(?:{either})\b", within):
            for name in names.intersection(re.findall(r"\w+", text)):
                files[name].add(file)
    return files


class Index:
    """The files that may define the symbols of one command."""

    def __init__(self, root: Path, symbols: list[str], within: str | None) -> None:
        self.root = root
        self.within = within
        split = [s.split("::") for s in symbols if re.fullmatch(r"\w+(::\w+)*", s)]
        names = {parts[-1] for parts in split}
        owners = {parts[-2] for parts in split if len(parts) > 1}
        with ThreadPoolExecutor(2) as pool:
            defined = pool.submit(files_by_name, root, DEFINES, names, within)
            owned = pool.submit(files_by_name, root, OWNS, owners, within)
            self.defined: dict[str, set[str]] = defined.result()
            self.owned: dict[str, set[str]] = owned.result()

    def definitions(self, symbol: str) -> list[tuple[Path, Item]]:
        """The items `symbol` names. `Owner::name` is a method, associated item or variant of
        `Owner`, or an item in the module file `owner.rs` or `owner/`."""
        *owners, name = symbol.split("::")
        files = set(self.defined.get(name, ()))
        if not owners:
            found = named_in(self.root, files, name)
            return [(path, i) for _, path, i in found if i.kind != "variant"]
        owner = owners[-1]
        word = re.compile(rf"\b{name}\b")
        files |= {
            f for f in self.owned.get(owner, ()) if word.search(read(self.root / f))
        }
        found = named_in(self.root, files, name)
        exact = [(path, item) for parent, path, item in found if parent == owner]
        return exact or [
            (path, item)
            for parent, path, item in found
            if owner in (path.stem, path.parent.name) and not parent
        ]

    def elsewhere(self, symbol: str) -> list[tuple[Path, Item]]:
        """The items `symbol` may mean when `definitions` finds none: variants given without
        their enum, or items whose owner was guessed wrong. Prefers the items with the most of
        the given owners in their path or their parent, such as the crate in
        `vellum_card::OneAtATime`."""
        *owners, name = symbol.split("::")
        files = self.defined.get(name, set())
        if not files and name[0].isupper():
            # A variant has no keyword to search for.
            files = files_by_name(self.root, r"^\s+", {name}, self.within)[name]
        ranked: dict[int, list[tuple[Path, Item]]] = defaultdict(list)
        for parent, path, item in named_in(self.root, files, name):
            places = {parent, path.stem, *Path(relative(self.root, path)).parts}
            ranked[sum(owner in places for owner in owners)].append((path, item))
        return ranked[max(ranked)] if ranked else []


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


def find(index: Index, cwd: Path, symbol: str, full: bool) -> list[Shown]:
    """What `show` prints for one symbol."""
    root = index.root
    place = re.fullmatch(r"(.+\.rs):(\d+)(?:-(\d+))?", symbol)
    if place:
        first = int(place[2])
        path = find_file(root, cwd, place[1], first)
        return [at_line(root, path, first, int(place[3] or first), full)]
    if not re.fullmatch(r"\w+(::\w+)*", symbol):
        raise CodeError(f"{symbol} is not a name, Owner::name or file.rs:line")
    found = index.definitions(symbol)
    name = symbol.split("::")[-1]
    note = ""
    if not found:
        found = index.elsewhere(symbol)
        note = (
            f"code: no item {symbol}, but {name} is defined here:\n"
            if name != symbol
            else f"code: {name} is a variant:\n"
        )
    if not found:
        raise CodeError(
            f"no definition of {symbol}: a macro may generate it, "
            f"so try just code uses {name}"
        )
    if len(found) <= DEFINITIONS:
        printed = [
            shown(root, path, item, text_of(root, path, item, full))
            for path, item in found
        ]
        printed[0].text = note + printed[0].text
        return printed
    lines = [
        f"{relative(root, path)}:{item.line}: {item.signature[:LINE_CHARS]}"
        for path, item in found
    ]
    listed = bounded(
        lines, GUESS_CHARS if note else USES_CHARS, "narrow with --in <path>"
    )
    head = f"{name if note else symbol} has {len(found)} definitions"
    text = (
        f"{note}== {head}; name one with Owner::name, <file>:<line> or --in <path>\n"
        f"{listed}"
    )
    return [Shown(text, head)]


def show(
    root: Path, cwd: Path, symbols: list[str], within: str | None, full: bool
) -> tuple[str, list[str]]:
    """The definitions of `symbols`, and what was wrong with those that have none. Prints whole
    definitions while they fit in `SHOW_CHARS`, the shortest first so that a long one doesn't take
    the room of several others, and lists the rest. Both are in the order they were asked for.
    """
    index = Index(root, [s for s in symbols if ".rs:" not in s], within)
    printed: dict[str, Shown] = {}
    errors: list[str] = []
    for symbol in symbols:
        try:
            found = find(index, cwd, symbol, full)
        except CodeError as error:
            errors.append(str(error))
            continue
        for one in found:
            printed.setdefault(one.text, one)
    fits: set[str] = set()
    size = 0
    for text in sorted(printed, key=len):
        size += len(text) + 1
        if full or not fits or size <= SHOW_CHARS:
            fits.add(text)
    kept = [text for text in printed if text in fits]
    left = [one.brief for text, one in printed.items() if text not in fits]
    if left:
        kept.append(
            f"== {len(left)} not printed, because one command prints about {SHOW_CHARS:,} "
            "characters; ask for those you still need:"
        )
        kept.append(bounded(left, USES_CHARS, "name fewer symbols"))
    return "\n".join(kept), errors


def lines_with(root: Path, symbol: str, within: str | None) -> dict[str, list[str]]:
    """The lines of each file that hold `symbol`, outside imports and comments."""
    by_file: dict[str, list[str]] = defaultdict(list)
    for hit in grep(root, "-nw", symbol, within):
        file, line, text = hit.split(":", 2)
        text = text.strip()
        if not text.startswith(("//", "use ", "pub use ", "pub(crate) use ")):
            by_file[file].append(f"  {line}: {text[:LINE_CHARS]}")
    return by_file


def held_by(by_file: dict[str, list[str]], depth: int | None) -> dict[str, int]:
    """How many of the uses are below each directory of at most `depth` parts."""
    held: dict[str, int] = defaultdict(int)
    for file, hits in by_file.items():
        held["/".join(file.split("/")[:-1][:depth])] += len(hits)
    return held


def counted(by_file: dict[str, list[str]]) -> list[str]:
    """How many of the uses each crate holds, the most first, or each directory when they are all
    in one crate."""
    held = held_by(by_file, 3)
    if len(held) == 1:
        held = held_by(by_file, None)
    return [
        f"{held[place]:5} {place}" for place in sorted(held, key=lambda p: -held[p])
    ]


def uses(root: Path, symbol: str, within: str | None) -> str:
    """Where a name occurs outside imports and comments, by file, with card files last and
    only counted unless `within` asks for them. A name with more than `USES_LISTED` uses in other
    files is only counted there too."""
    if not re.fullmatch(r"\w+(::\w+)*", symbol):
        raise CodeError(f"{symbol} is not a name")
    by_file = lines_with(root, symbol, within)
    name = symbol.split("::")[-1]
    note = ""
    if not by_file and name != symbol:
        # A method is called as `value.name()`, without its owner.
        by_file = lines_with(root, name, within)
        note = f"code: no {symbol} as written, but {name} occurs here:\n"
    if not by_file:
        raise CodeError(f"no use of {symbol}")
    cards = sorted(f for f in by_file if f.startswith(CARDS) and not within)
    others = sorted(set(by_file) - set(cards))
    total = sum(map(len, by_file.values()))
    lines = [f"== {name if note else symbol}: {total} uses in {len(by_file)} files"]
    if cards:
        lines.append(f"{len(cards)} card files, such as {' '.join(cards[:3])}")
    code = {f: by_file[f] for f in others if not f.startswith(CARDS)}
    if len(code) > 1 and sum(map(len, code.values())) > USES_LISTED:
        lines.append(
            "too many to list: narrow with --in <path>, or name one with Owner::name"
        )
        lines.extend(counted(code))
        others = []
    for file in others:
        hits = by_file[file]
        lines.append(f"{file} ({len(hits)})")
        lines.extend(hits[: None if len(others) == 1 else USES_PER_FILE])
    limit = GUESS_CHARS if note else USES_CHARS
    return note + bounded(lines, limit, "narrow with --in <path>")


def run(args: argparse.Namespace) -> int:
    root: Path = paths.REPO
    cwd: Path = Path.cwd()
    if args.action == "show":
        text, errors = show(root, cwd, args.targets, args.within, args.full)
        if text:
            print(text)
        for error in errors:
            print(f"code: {error}", file=sys.stderr)
        return 1 if errors else 0

    def one(target: str) -> tuple[str, bool]:
        try:
            if args.action == "outline":
                return outline_file(root, find_file(root, cwd, target)), True
            return uses(root, target, args.within), True
        except CodeError as error:
            return f"code: {error}", False

    # Each target waits for a search of its own.
    with ThreadPoolExecutor(4) as pool:
        printed = list(pool.map(one, args.targets))
    for text, good in printed:
        print(text, file=sys.stdout if good else sys.stderr)
    return 0 if all(good for _, good in printed) else 1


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
    shown.add_argument(
        "--full", action="store_true", help="print every item whole, however long"
    )
    used = actions.add_parser("uses", help="where a name occurs, by file")
    used.add_argument("targets", nargs="+", metavar="symbol")
    for parser in (shown, used):
        parser.add_argument(
            "--in", dest="within", metavar="path", help="only paths containing this"
        )

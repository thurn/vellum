"""The function-length check: a function's body may have 100 lines of code, not counting the
cases it lists.

It replaces Clippy's `too_many_lines`, which counts every line, so that one more arm in a long
exhaustive `match` refused a landing and only a Clippy build said so. This check reads the
source, needs no build, and counts a body as follows:

- Blank lines and lines that hold only a comment do not count.
- The arms of a `match`, and the entries of a struct, array or macro list, are a list. All the
  short entries of one list count as one line together, however many they are. An entry is
  short when it has at most `SHORT` lines, counted by these same rules.
- A longer entry counts in full. A pattern of several lines (`A | B | C`) is itself a list of
  cases, so it counts as the line with the `=>`.

A function over `LIMIT` is on `data/function-length-allowlist.json` with its count, keyed by
`path::Owner::name`: a listed function may not grow, and the check fails when one is shorter
than its entry (lower the number) or within the limit or gone (remove the entry). `--shrink`
does both, and moves no entry to a new name or file: do that by hand when a function moves.
An item that a macro generates is not found. Frozen code is exempt.
"""

from __future__ import annotations

import json
import re
import sys
from collections.abc import Iterator, Sequence
from dataclasses import dataclass, field
from pathlib import Path

from . import paths
from .card_names_lex import lex_c_like
from .rust_items import Item, parse

LIMIT = 100  # The lines of code a function's body may have.
SHORT = (
    8  # An entry of a list with at most this many lines is part of the list's one line.
)
ALLOWLIST: Path = paths.REPO / "data" / "function-length-allowlist.json"

SCOPE: tuple[str, ...] = (
    "engine/crates",
    "engine/cards",
    "client/crates",
    "modules",
    "ignite/crates",
)
# Paths from the repository root whose whole subtree is not checked.
EXEMPT: tuple[str, ...] = ("engine/crates/vellum_search_frozen/src",)

OPENERS: dict[str, str] = {"(": ")", "[": "]", "{": "}"}
MACRO: re.Pattern[str] = re.compile(r"\b(\w+)!\s*$")
PATH: re.Pattern[str] = re.compile(r"(?:\b[A-Z]\w*|\bSelf)(?:::<[^{}();]*>)?$")
DECLARES: re.Pattern[str] = re.compile(
    r"(?:->|\b(?:impl|for|struct|enum|union|trait|mod))\s*$"
)
# Comments and literals, which `_may_be_long` blanks so that a `}` inside one is not taken for
# the end of a function. Only a filter: `lex_c_like` is exact, and too slow for every file.
NOT_CODE: re.Pattern[str] = re.compile(
    r"""//[^\n]*|/\*.*?\*/|\br(#*)".*?"\1|"(?:\\.|[^"\\])*"|'(?:\\[^'\n]+|[^\\'\n])"""
    r"'",
    re.DOTALL,
)
FN: re.Pattern[str] = re.compile(r"\bfn\b")
FIELD: re.Pattern[str] = re.compile(
    r"\s*(?:#\[[^\]]*\]\s*)*(?:\.\.|\w+\s*(?::(?!:)|$))"
)
# Words after which a `[` starts an array and does not index the word.
BEFORE_ARRAY: frozenset[str] = frozenset(
    {"in", "return", "else", "break", "if", "while", "match"}
)


@dataclass
class _Group:
    """A pair of brackets, by the offsets of both, with the pairs inside it."""

    open: int
    close: int
    children: list[_Group] = field(default_factory=list)


def _groups(skeleton: str) -> list[_Group]:
    top: list[_Group] = []
    stack: list[_Group] = []
    for found in re.finditer(r"[()\[\]{}]", skeleton):
        char = found[0]
        if char in OPENERS:
            group = _Group(found.start(), len(skeleton))
            (stack[-1].children if stack else top).append(group)
            stack.append(group)
        elif stack:
            stack.pop().close = found.start()
    return top


def _post_order(groups: list[_Group]) -> Iterator[_Group]:
    for group in groups:
        yield from _post_order(group.children)
        yield group


def _without_generic_commas(skeleton: str) -> str:
    """`skeleton` with the commas between type arguments blanked, so that they end no arm or
    entry. rustfmt spaces a less-than sign, so a `<` against the text before it is generic.
    """
    chars = list(skeleton)
    for opened in re.finditer(r"(?<=[\w:])<(?![<=])", skeleton):
        angles, brackets = 0, 0
        for at in range(opened.start(), len(skeleton)):
            char = skeleton[at]
            angles += (char == "<") - (char == ">" and skeleton[at - 1] not in "-=")
            brackets += (char in "([{") - (char in ")]}")
            if not angles or brackets < 0:
                break
            if char == "," and not brackets:
                chars[at] = " "
    return "".join(chars)


class _File:
    def __init__(self, text: str) -> None:
        code, skeleton = lex_c_like(text, True)
        self.skeleton: str = _without_generic_commas(skeleton)
        self.written: list[bool] = [bool(line.strip()) for line in code.split("\n")]
        self.newlines: list[int] = [m.start() for m in re.finditer("\n", self.skeleton)]
        self.removed: set[int] = set()
        tree = _groups(self.skeleton)
        self.groups: dict[int, _Group] = {g.open: g for g in _post_order(tree)}
        matches = self._match_bodies()
        for group in self.groups.values():  # Inner groups come before outer ones.
            if group.open in matches:
                self._collapse(group, self._arms(group))
            else:
                self._collapse(group, self._entries(group))

    def line(self, offset: int) -> int:
        """The line of `offset`, counted from 0."""
        low, high = 0, len(self.newlines)
        while low < high:
            middle = (low + high) // 2
            if self.newlines[middle] < offset:
                low = middle + 1
            else:
                high = middle
        return low

    def lines(self, start: int, end: int) -> set[int]:
        """The lines of code that the text from `start` to `end` touches and that count."""
        text = self.skeleton[start:end]
        first = start + len(text) - len(text.lstrip())
        last = start + len(text.rstrip())
        if first >= last:
            return set()
        return {
            n
            for n in range(self.line(first), self.line(last - 1) + 1)
            if self.written[n] and n not in self.removed
        }

    def _match_bodies(self) -> set[int]:
        found: set[int] = set()
        for match in re.finditer(r"(?<![.#\w])match\b", self.skeleton):
            at = match.end()
            while at < len(self.skeleton) and self.skeleton[at] not in "{;)]}":
                group = self.groups.get(at)
                at = group.close + 1 if group else at + 1
            if self.skeleton[at : at + 1] == "{":
                found.add(at)
        return found

    def _split(self, group: _Group, separators: str) -> list[tuple[int, int]]:
        spans: list[tuple[int, int]] = []
        start = at = group.open + 1
        while at < group.close:
            inner = self.groups.get(at)
            if inner:
                at = inner.close + 1
                continue
            if self.skeleton[at] in separators:
                spans.append((start, at))
                start = at + 1
            at += 1
        spans.append((start, group.close))
        return [(a, b) for a, b in spans if self.skeleton[a:b].strip()]

    def _entries(self, group: _Group) -> list[tuple[int, int]]:
        """The entries of a struct, array or macro list; none when `group` is something
        else, such as a block or a call's arguments."""
        before = self.skeleton[max(0, group.open - 200) : group.open].rstrip()
        char = self.skeleton[group.open]
        if macro := MACRO.search(before):
            # A `;` between the parts makes them statements (`cfg_if!`), not a list.
            if self._find(group.open + 1, group.close, ";") >= 0:
                return []
            return self._split(group, ",|" if macro[1] == "matches" else ",")
        if char == "[":
            word = re.search(r"\w+$", before)
            if before.endswith((")", "]", "?", "#")) or (
                word and word[0] not in BEFORE_ARRAY
            ):
                return []
            return self._split(group, ",")
        if char == "{" and (path := PATH.search(before)):
            head = before[: path.start()]
            head = re.sub(r"(?:\w+::)+$", "", head)
            if DECLARES.search(head):
                return []
            entries = self._split(group, ",")
            # A block can end in what looks like a field, but it holds a `;` of its own.
            if self._find(group.open + 1, group.close, ";") < 0 and all(
                FIELD.match(self.skeleton[a:b].rstrip()) for a, b in entries
            ):
                return entries
        return []

    def _arms(self, group: _Group) -> list[tuple[int, int]]:
        arms: list[tuple[int, int]] = []
        start = at = group.open + 1
        while at < group.close:
            arrow = self._find(at, group.close, "=>")
            if arrow < 0:
                break
            body = arrow + 2
            while body < group.close and self.skeleton[body].isspace():
                body += 1
            block = self.groups.get(body) if self.skeleton[body] == "{" else None
            end = block.close + 1 if block else body
            rest = self.skeleton[end : group.close].lstrip()
            if not block or rest.startswith((".", "?", "as ")):
                comma = self._find(end, group.close, ",")
                end = group.close if comma < 0 else comma
            pattern = self.lines(start, arrow + 2)
            self.removed |= pattern - {self.line(arrow)}
            arms.append((start, end))
            after = self.skeleton[end : group.close]
            if after.lstrip().startswith(","):
                end += len(after) - len(after.lstrip()) + 1
            start = at = end
        return arms

    def _find(self, at: int, end: int, what: str) -> int:
        """The next `what` from `at` that is not inside brackets, or -1."""
        while at < end:
            group = self.groups.get(at)
            if group:
                at = group.close + 1
            elif self.skeleton.startswith(what, at):
                return at
            else:
                at += 1
        return -1

    def _collapse(self, group: _Group, entries: list[tuple[int, int]]) -> None:
        short: set[int] = set()
        long: set[int] = set()
        for start, end in entries:
            lines = self.lines(start, end)
            (short if len(lines) <= SHORT else long).update(lines)
        short -= long | {self.line(group.open), self.line(group.close)}
        if short:
            self.removed |= short - {min(short)}

    def body_length(self, start_line: int, last_line: int) -> int | None:
        """The count of the body of the function whose `fn` is on `start_line` and that ends
        on `last_line` (both from 1); `None` for a declaration with no body."""
        at = self.newlines[start_line - 2] + 1 if start_line > 1 else 0
        while at < len(self.skeleton) and self.skeleton[at] not in "{;":
            group = self.groups.get(at)
            at = group.close + 1 if group else at + 1
        if self.skeleton[at : at + 1] != "{":
            return None
        first = self.line(at) + 1
        return sum(
            self.written[n] and n not in self.removed
            for n in range(first, last_line - 1)
        )


def _functions(items: list[Item], owner: str = "") -> Iterator[tuple[str, Item]]:
    for item in items:
        name = f"{owner}{item.name}"
        if item.kind == "fn":
            yield name, item
        yield from _functions(item.children, f"{name}::")


def measure(text: str) -> dict[str, int]:
    """The count of each function in `text`, by `Owner::name`. Functions that share a name,
    such as two `cfg` variants, share the larger count."""
    source = _File(text)
    found: dict[str, int] = {}
    for name, item in _functions(parse(text)):
        count = source.body_length(item.line, item.last)
        if count is not None:
            found[name] = max(count, found.get(name, 0))
    return found


def _in_scope(rel: str) -> bool:
    return (
        rel.endswith(".rs")
        and any(rel.startswith(f"{d}/") for d in SCOPE)
        and "target" not in rel.split("/")
        and not any(rel.startswith(f"{e}/") for e in EXEMPT)
    )


def _may_be_long(text: str) -> bool:
    """Whether a function of `text` can be over the limit: rustfmt closes a function at the
    indent of its `fn`, so one with that `}` within `LIMIT` lines is short enough."""
    lines = NOT_CODE.sub(lambda found: "\n" * found[0].count("\n"), text).split("\n")
    closes: dict[int, int] = {}
    for at in range(len(lines) - 1, -1, -1):
        line = lines[at].rstrip()
        indent = len(line) - len(line.lstrip())
        if line.lstrip() == "}":
            closes[indent] = at
        elif FN.search(line) and not line.endswith((";", "}")):
            end = closes.get(indent)
            if end is None or end - at > LIMIT:
                return True
    return False


def over_limit(root: Path, files: Sequence[str]) -> dict[str, int]:
    """The functions over the limit in the in-scope ones of `files`, by `path::name`."""
    found: dict[str, int] = {}
    for rel in sorted(files):
        path = root / rel
        if not _in_scope(rel) or not path.is_file():
            continue
        text = path.read_text()
        if text.count("\n") <= LIMIT or not _may_be_long(text):
            continue
        for name, count in measure(text).items():
            if count > LIMIT:
                found[f"{rel}::{name}"] = count
    return found


def _every_file(root: Path) -> list[str]:
    return [
        path.relative_to(root).as_posix()
        for directory in SCOPE
        for path in (root / directory).rglob("*.rs")
    ]


def problems(over: dict[str, int], allowed: dict[str, int]) -> list[str]:
    """Why the functions and the allowlist disagree, one line each."""
    list_file = ALLOWLIST.relative_to(paths.REPO)
    found = []
    for key, count in sorted(over.items()):
        if key not in allowed:
            found.append(
                f"{key}: {count} lines of code, over {LIMIT}: move a part of it to another "
                f"function (if it only moved or was renamed, move its entry in {list_file})"
            )
        elif count > allowed[key]:
            found.append(
                f"{key}: {count} lines of code, up from {allowed[key]} on the allowlist: "
                "a function over the limit may not grow"
            )
    for key, count in sorted(allowed.items()):
        have = over.get(key)
        if have is None:
            found.append(
                f"{key}: no longer over {LIMIT} lines (or gone): remove the entry "
                f"from {list_file}"
            )
        elif have < count:
            found.append(
                f"{key}: {have} lines, below the allowlist's {count}: lower it in {list_file}"
            )
    return found


def check(
    root: Path,
    allowlist: Path,
    shrink: bool = False,
    only: Sequence[str] | None = None,
) -> list[str]:
    """What is wrong with the functions under `root` against the `allowlist` file. With
    `shrink` the file is first lowered to what the code has: only down. When `only` is given,
    only those repository-relative paths are checked against the allowlist."""
    allowed: dict[str, int] = json.loads(allowlist.read_text())
    if only is not None and not shrink:
        chosen = {rel for rel in only if _in_scope(rel)}
        subset = {k: v for k, v in allowed.items() if k.split("::", 1)[0] in chosen}
        return problems(over_limit(root, sorted(chosen)), subset)
    over = over_limit(root, _every_file(root))
    if shrink:
        allowed = {k: min(c, over[k]) for k, c in sorted(allowed.items()) if k in over}
        allowlist.write_text(json.dumps(allowed, indent=2) + "\n")
    return problems(over, allowed)


def step(*args: str) -> int:
    """The `function-length` check; `--shrink` also lowers the allowlist to the functions'
    lengths."""
    found = check(paths.REPO, ALLOWLIST, "--shrink" in args)
    for line in found:
        print(f"function-length: {line}")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(step(*sys.argv[1:]))

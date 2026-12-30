"""Find the items of a Rust source file and print them as an outline, without a compiler.

An item is a function, type, trait, `impl` block, module, constant or macro. The parser reads
source that is already formatted by rustfmt, knows nothing of types or macro expansion, and
returns what it recognizes: an item a macro generates is not found.

It uses only the standard library and works with Python 3.9, because the hook in
`read_guard.py` runs it with the system's `python3`.
"""

from __future__ import annotations

import re
from dataclasses import dataclass, field

from .card_names_lex import lex_c_like

ITEM: re.Pattern[str] = re.compile(
    r"^[ \t]*(?:pub(?:\([^)]*\))?\s+)?(?:default\s+)?"
    r"(?:(?:const|async|unsafe|extern(?:\s+\"[^\"]*\")?)\s+(?=(?:const|async|unsafe|extern|fn|impl|trait)\b))*"
    r"(?:(?P<kind>fn|struct|enum|union|trait|type|const|static|mod)\s+(?:mut\s+)?(?P<name>\w+)"
    r"|(?P<impl>impl)\b|(?P<macro>macro_rules)!\s*(?P<macro_name>\w+))",
    re.MULTILINE,
)
VARIANT: re.Pattern[str] = re.compile(r"[ \t]*(?:#\[[^\n]*\]\s*)*(\w+)")
CONTAINERS: frozenset[str] = frozenset({"impl", "trait", "mod"})
# These end at a `;`, which can follow a braced value.
STATEMENTS: frozenset[str] = frozenset({"const", "static", "type"})
SIGNATURE_CHARS: int = 160


@dataclass
class Item:
    """One item. Lines count from 1, and `first` includes its doc comment and attributes."""

    kind: str
    name: str
    signature: str
    first: int
    line: int
    last: int
    children: list[Item] = field(default_factory=list)


def _end(skeleton: str, start: int, statement: bool) -> tuple[int, int]:
    """Where the item starting at `start` opens its body (or ends, with none) and where it
    ends, both as offsets."""
    depth = 0
    body = -1
    for at in range(start, len(skeleton)):
        char = skeleton[at]
        if char in "([{":
            if char == "{" and depth == 0 and body < 0:
                body = at
            depth += 1
        elif char in ")]}":
            depth -= 1
            if depth < 0:
                return (at if body < 0 else body), at
            if char == "}" and depth == 0 and not statement:
                return body, at + 1
        elif char == ";" and depth == 0:
            return (at if body < 0 else body), at + 1
    return (len(skeleton) if body < 0 else body), len(skeleton)


def _impl_name(header: str) -> str:
    """The type an `impl` header is for, without its path, lifetimes or type arguments."""
    header = re.sub(r"\bwhere\b.*", "", header, flags=re.DOTALL)
    rest = header.split("impl", 1)[1]
    depth, plain = 0, []
    for at, char in enumerate(rest):
        if char == "<":
            depth += 1
        elif char == ">" and rest[at - 1] != "-":
            depth -= 1
        elif depth == 0:
            plain.append(char)
    words = re.findall(r"\w+", re.split(r"\bfor\b", "".join(plain))[-1])
    return words[-1] if words else ""


class _Source:
    def __init__(self, text: str) -> None:
        self.text = text
        self.lines: list[str] = text.split("\n")
        self.skeleton: str = lex_c_like(text, True)[1]
        self.starts: list[int] = [0]
        for line in self.lines:
            self.starts.append(self.starts[-1] + len(line) + 1)

    def line(self, offset: int) -> int:
        low, high = 0, len(self.starts)
        while low < high:
            middle = (low + high) // 2
            if self.starts[middle] <= offset:
                low = middle + 1
            else:
                high = middle
        return low

    def first(self, line: int) -> int:
        """The first line of the doc comment and attributes above `line`."""
        at = line - 1
        while at > 0:
            above = self.lines[at - 1].strip()
            if above.startswith(("///", "#[", "/**")):
                at -= 1
            elif above in (")]", "]", "))]"):
                opened = at - 1
                while opened > 0 and not self.lines[opened].strip().startswith("#["):
                    opened -= 1
                if not self.lines[opened].strip().startswith("#["):
                    break
                at = opened
            else:
                break
        return at + 1

    def variants(self, start: int, end: int) -> list[Item]:
        found: list[Item] = []
        at = start
        while at < end:
            match = VARIANT.match(self.skeleton, self._skip(at, end))
            if match is None or match.end() > end:
                break
            stop, depth = match.end(), 0
            while stop < end and (self.skeleton[stop] != "," or depth):
                depth += self.skeleton[stop] in "([{"
                depth -= self.skeleton[stop] in ")]}"
                stop += 1
            line = self.line(match.start(1))
            name = match.group(1)
            last = self.line(max(stop - 1, match.start(1)))
            found.append(Item("variant", name, name, self.first(line), line, last))
            at = stop + 1
        return found

    def _skip(self, at: int, end: int) -> int:
        while at < end and self.skeleton[at].isspace():
            at += 1
        return at

    def items(self, start: int, end: int) -> list[Item]:
        found: list[Item] = []
        at = start
        while match := ITEM.search(self.skeleton, at, end):
            kind = match["kind"] or match["impl"] or "macro"
            offset = match.start() + len(match[0]) - len(match[0].lstrip())
            body, stop = _end(self.skeleton, match.end(), kind in STATEMENTS)
            stop = min(stop, end)
            header = self.skeleton[offset:body]
            name = match["name"] or match["macro_name"] or _impl_name(header)
            line = self.line(offset)
            signature = " ".join(self.text[offset:body].split())
            if kind in STATEMENTS:
                signature = signature.split(" = ", 1)[0]
            item = Item(
                kind, name, signature, self.first(line), line, self.line(stop - 1)
            )
            if self.skeleton[body : body + 1] == "{":
                if kind in CONTAINERS:
                    item.children = self.items(body + 1, stop - 1)
                elif kind == "enum":
                    item.children = self.variants(body + 1, stop - 1)
            found.append(item)
            at = max(stop, match.end())
        return found


def parse(text: str) -> list[Item]:
    """The items of a source file, in order, with those inside `impl`, `trait` and `mod`
    blocks and the variants of an enum as children."""
    source = _Source(text)
    return source.items(0, len(source.skeleton))


def _short(text: str) -> str:
    return text if len(text) <= SIGNATURE_CHARS else text[: SIGNATURE_CHARS - 3] + "..."


def outline(items: list[Item], first: int = 1, last: int | None = None) -> list[str]:
    """One line for each item that touches the lines `first` to `last`: its lines and its
    signature. An enum's variants share a line, a module named `tests` is not opened, and a
    module in another file is left out."""
    found: list[str] = []

    def add(item: Item, depth: int) -> None:
        if item.last < first or (last is not None and item.first > last):
            return
        if item.kind == "mod" and not item.children and item.line == item.last:
            return  # `mod name;` says nothing that the file's path does not.
        pad = "  " * depth
        found.append(f"{item.first}-{item.last}: {pad}{_short(item.signature)}")
        if item.kind == "enum":
            names = [
                f"{v.name}:{v.line}"
                for v in item.children
                if v.last >= first and (last is None or v.first <= last)
            ]
            if names:
                found.append(f"  {pad}variants {' '.join(names)}")
        elif item.kind != "mod" or item.name != "tests":
            for child in item.children:
                add(child, depth + 1)

    for item in items:
        add(item, 0)
    return found


def bounded(lines: list[str], limit: int, more: str) -> str:
    """`lines` joined, stopping before `limit` characters with a line that counts the rest
    and says `more`. A single longer line is cut."""
    kept: list[str] = []
    size = 0
    for index, line in enumerate(lines):
        if size + len(line) + 1 > limit:
            if not kept:
                kept.append(line[:limit] + "...")
                index += 1
            if index < len(lines):
                kept.append(f"... {len(lines) - index} more lines: {more}")
            break
        kept.append(line)
        size += len(line) + 1
    return "\n".join(kept)

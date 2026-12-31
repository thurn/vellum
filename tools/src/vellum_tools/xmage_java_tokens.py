"""Read the tokens of a Java file and the members of its class, for XMage's tests."""

from __future__ import annotations

import re
from collections.abc import Iterator
from dataclasses import dataclass

_TOKEN: re.Pattern[str] = re.compile(
    r"""(?P<space>\s+)
    |(?P<comment>//[^\n]*|/\*.*?\*/)
    |(?P<str>"(?:\\.|[^"\\\n])*")
    |(?P<char>'(?:\\.|[^'\\\n])+')
    |(?P<num>\d[\w.]*)
    |(?P<id>(?!\d)[\w$]+)
    |(?P<punct>->|::|\+\+|--|\+=|-=|\*=|/=|==|!=|<=|>=|&&|\|\||.)""",
    re.DOTALL | re.VERBOSE,
)

_CLOSERS = {"(": ")", "[": "]", "{": "}"}


@dataclass(frozen=True)
class Token:
    kind: str
    text: str
    start: int
    end: int


class Java:
    """The tokens of a file, comments and whitespace left out, with each bracket matched."""

    def __init__(self, source: str) -> None:
        self.source = source
        self.tokens: list[Token] = []
        self.comments: list[tuple[int, int]] = []
        for match in _TOKEN.finditer(source):
            kind = match.lastgroup or "punct"
            if kind == "comment":
                self.comments.append(match.span())
            elif kind != "space":
                self.tokens.append(Token(kind, match[0], match.start(), match.end()))
        self.closing: dict[int, int] = {}
        open_brackets: list[int] = []
        for index, token in enumerate(self.tokens):
            if token.kind != "punct":
                continue
            if token.text in _CLOSERS:
                open_brackets.append(index)
            elif token.text in _CLOSERS.values() and open_brackets:
                self.closing[open_brackets.pop()] = index
        for index in open_brackets:
            self.closing[index] = len(self.tokens) - 1

    def text(self, index: int) -> str:
        """The token's text, or nothing past the end of the file."""
        return self.tokens[index].text if 0 <= index < len(self.tokens) else ""

    def after(self, index: int) -> int:
        """The index after the token, or after its closing bracket."""
        return self.closing.get(index, index) + 1

    def split(self, low: int, high: int, separator: str) -> list[tuple[int, int]]:
        """The ranges of `low..high` between each `separator` that is in no bracket."""
        parts: list[tuple[int, int]] = []
        start = index = low
        while index < high:
            if self.text(index) == separator:
                parts.append((start, index))
                start = index + 1
            index = self.after(index)
        if start < high:
            parts.append((start, high))
        return parts

    def statement_end(self, index: int) -> int:
        """The index after the statement that starts at `index`, its blocks included."""
        word = self.text(index)
        if word == "{":
            return self.after(index)
        if word in ("for", "while", "if", "switch", "synchronized"):
            end = self.statement_end(self.after(index + 1))
            if word == "if" and self.text(end) == "else":
                end = self.statement_end(end + 1)
            return end
        if word == "do":
            end = self.statement_end(index + 1)
            return self.after(end + 1) + 1
        if word == "try":
            end = index + 1
            if self.text(end) == "(":
                end = self.after(end)
            end = self.after(end)
            while self.text(end) == "catch":
                end = self.after(self.after(end + 1))
            if self.text(end) == "finally":
                end = self.after(end + 1)
            return end
        while index < len(self.tokens) and self.text(index) != ";":
            index = self.after(index)
        return index + 1

    def statements(self, low: int, high: int) -> Iterator[tuple[int, int]]:
        while low < high:
            end = self.statement_end(low)
            yield low, end
            low = end

    def source_of(self, first: int, last: int) -> str:
        """The source of the tokens `first..=last` with each comment replaced by a space
        and each run of whitespace by one space."""
        start, end = self.tokens[first].start, self.tokens[last].end
        pieces: list[str] = []
        for low, high in self.comments:
            if start <= low < end:
                pieces.append(self.source[start:low])
                start = high
        pieces.append(self.source[start:end])
        return re.sub(r"\s+", " ", " ".join(pieces))


@dataclass(frozen=True)
class Method:
    name: str
    # The simple name of each annotation, with its arguments as written.
    annotations: dict[str, str]
    # The first token after the annotations and the closing brace of the body.
    first: int
    last: int
    body: int
    # The `(` of the parameter list.
    parameters: int


@dataclass(frozen=True)
class Class:
    name: str
    base: str | None
    annotations: dict[str, str]
    methods: list[Method]
    # The token ranges of each field declaration, without the `;`.
    fields: list[tuple[int, int]]


def _annotation(java: Java, index: int) -> tuple[str, str, int]:
    """The name, the arguments and the end of the annotation whose `@` is at `index`."""
    index += 1
    while java.text(index + 1) == ".":
        index += 2
    name = java.text(index)
    index += 1
    if java.text(index) != "(":
        return name, "", index
    end = java.after(index)
    return name, " ".join(java.text(i) for i in range(index + 1, end - 1)), end


def classes(java: Java) -> Iterator[Class]:
    """The top-level classes of the file."""
    annotations: dict[str, str] = {}
    index = 0
    while index < len(java.tokens):
        word = java.text(index)
        if word == "@" and java.text(index + 1) != "interface":
            name, arguments, index = _annotation(java, index)
            annotations[name] = arguments
            continue
        if word == "class":
            opening = index
            base = None
            while opening < len(java.tokens) and java.text(opening) != "{":
                if java.text(opening) == "extends":
                    base = java.text(opening + 1)
                opening += 1
            found = Class(java.text(index + 1), base, annotations, [], [])
            _members(java, opening, found)
            yield found
            annotations = {}
            index = java.after(opening)
            continue
        if word == ";":
            annotations = {}
        index += 1


def _members(java: Java, opening: int, found: Class) -> None:
    index, high = opening + 1, java.closing.get(opening, opening)
    annotations: dict[str, str] = {}
    while index < high:
        if java.text(index) == "@":
            name, arguments, index = _annotation(java, index)
            annotations[name] = arguments
            continue
        first = index
        parameters: int | None = None
        assigned = nested = False
        while index < high and java.text(index) != ";":
            word = java.text(index)
            if word == "{" and not assigned:
                break
            if word == "=":
                assigned = True
            elif word in ("class", "interface", "enum"):
                nested = True
            elif word == "(" and parameters is None and not assigned:
                parameters = index
            index = java.after(index)
        if java.text(index) == "{":
            if parameters is not None and not nested:
                found.methods.append(
                    Method(
                        java.text(parameters - 1),
                        annotations,
                        first,
                        java.closing[index],
                        index,
                        parameters,
                    )
                )
            index = java.after(index)
        else:
            if parameters is None and not nested and index > first:
                found.fields.append((first, index))
            index += 1
        annotations = {}

"""Turn XMage's Java tests into records of the neutral test format.

Each `@Test` method is read as a list of call statements. `xmage_java_tokens` finds the
statements, `xmage_test_calls` says what each call means, `xmage_test_values` reads its arguments, and `xmage_test_format`
describes the records. Nothing is guessed: whatever is not understood is left out of the
record and named in `unsupported`.
"""

from __future__ import annotations

import ast
from collections.abc import Iterator
from pathlib import Path

from .rulings import digest
from .xmage_java_tokens import Class, Java, Method, classes
from .xmage_test_calls import Game, apply
from .xmage_test_values import (
    TEST_PLAYER,
    Color,
    Constant,
    Keyword,
    Player,
    Unsupported,
    Value,
)
from .xmage_test_format import Record

# Where the XMage checkout keeps its tests.
TESTS = Path("Mage.Tests/src/test/java/org/mage/test")
_BASE = "CardTestPlayerBase"
_PLAYERS: dict[str, Player] = {f"player{seat}": Player(seat) for seat in "ABCD"}
_MODIFIERS = ("final", "static", "private", "protected", "public")
_CONSTANT_TYPES = ("String", "int", "Integer", "boolean")
_LOOPS = ("for", "while", "do")
_BRANCHES = ("if", "switch", "try", "synchronized")


class _File:
    def __init__(self, java: Java, found: Class) -> None:
        self.java = java
        self.helpers: set[str] = {
            method.name
            for method in found.methods
            if not {"Test", "Before"} & method.annotations.keys()
        }
        self.constants: dict[str, Value] = {}
        for low, high in found.fields:
            self.declare(low, high, self.constants)

    # Values.

    def declare(self, low: int, high: int, names: dict[str, Value]) -> bool:
        """Note the constant that `low..high` declares, when it declares one."""
        java = self.java
        while java.text(low) in _MODIFIERS:
            low += 1
        if java.text(low) not in _CONSTANT_TYPES or java.text(low + 2) != "=":
            return False
        try:
            names[java.text(low + 1)] = self.value(low + 3, high, names)
        except Unsupported:
            return False
        return True

    def value(self, low: int, high: int, names: dict[str, Value]) -> Value:
        java = self.java
        if found := self.operator(low, high):
            left = self.value(low, found, names)
            right = self.value(found + 1, high, names)
            return _combine(java.text(found), left, right)
        if low >= high:
            raise Unsupported("unresolved value")
        first, kind = java.text(low), java.tokens[low].kind
        if first == "(" and java.after(low) == high:
            return self.value(low + 1, high - 1, names)
        if first == "-" and high == low + 2 and java.tokens[low + 1].kind == "num":
            return -_number(java.text(low + 1))
        if high == low + 1:
            if kind == "str":
                return _string(first)
            if kind == "num":
                return _number(first)
            if first in ("true", "false"):
                return first == "true"
            if first == "null":
                return None
            if first in names:
                return names[first]
            if first in _PLAYERS:
                return _PLAYERS[first]
            raise Unsupported("unresolved value")
        return self.qualified(low, high, names)

    def operator(self, low: int, high: int) -> int | None:
        """Where Java applies the last `+`, `-` or `*` of an expression: the right-most
        `+` or `-` outside brackets, else the right-most `*`."""
        java = self.java
        sums: list[int] = []
        products: list[int] = []
        index = low
        while index < high:
            word = java.text(index)
            # A sign has no left operand: the `-` of `a * -1` or of a leading `-1`.
            if index > low and java.text(index - 1) not in ("+", "-", "*"):
                if word in ("+", "-"):
                    sums.append(index)
                elif word == "*":
                    products.append(index)
            index = java.after(index)
        found = sums or products
        return found[-1] if found else None

    def qualified(self, low: int, high: int, names: dict[str, Value]) -> Value:
        """`Owner.NAME`, `XAbility.class`, `XAbility.getInstance()` or `new X(...)`."""
        java = self.java
        words = [java.text(index) for index in range(low, high)]
        if words[0] == "new":
            opening = low + 2
            while opening < high and java.text(opening) != "(":
                opening += 1
            if opening < high and java.after(opening) == high:
                owner = java.text(opening - 1)
                inside = [java.text(index) for index in range(opening + 1, high - 1)]
                if owner == "ObjectColor" and len(inside) == 1:
                    color = self.value(opening + 1, high - 1, names)
                    if isinstance(color, str):
                        return Color(color)
                if owner.endswith("Ability") and set(inside) <= {"true", "false"}:
                    return Keyword(owner)
            raise Unsupported("unresolved object")
        if words[-4:] == [".", "getInstance", "(", ")"]:
            return Keyword(words[-5])
        dotted = len(words) % 2 == 1 and all(word == "." for word in words[1::2])
        if not dotted or len(words) < 3:
            raise Unsupported("unresolved value")
        owner, name = words[-3], words[-1]
        if name == "class":
            return Keyword(owner)
        if owner == "TestPlayer" and name in TEST_PLAYER:
            return TEST_PLAYER[name]
        return Constant(owner, name)

    # Statements.

    def read(
        self,
        method: Method,
        game: Game,
        names: dict[str, Value],
        reasons: dict[str, None],
    ) -> None:
        java = self.java
        body = java.statements(method.body + 1, java.closing[method.body])
        for low, high in body:
            try:
                self.statement(low, high, game, names, reasons)
            except Unsupported as reason:
                reasons[str(reason)] = None

    def statement(
        self,
        low: int,
        high: int,
        game: Game,
        names: dict[str, Value],
        reasons: dict[str, None],
    ) -> None:
        java = self.java
        words = [java.text(index) for index in range(low, high)]
        if any(
            java.text(index) in self.helpers
            and java.text(index + 1) == "("
            and (java.text(index - 1) != "." or java.text(index - 2) == "this")
            for index in range(low, high)
        ):
            raise Unsupported("helper method")
        if words[0] in _LOOPS:
            raise Unsupported("loop")
        if words[0] in _BRANCHES:
            raise Unsupported("branch")
        if words[0] == "{":
            for inner in java.statements(low + 1, high - 1):
                self.statement(*inner, game, names, reasons)
            return
        if words == [";"]:
            return
        if "->" in words or "::" in words:
            raise Unsupported("lambda")
        high -= 1
        if words[:2] in (["this", "."], ["super", "."]):
            low += 2
        if java.text(low + 1) == "(" and java.after(low + 1) == high:
            arguments = java.split(low + 2, high - 1, ",")
            name = java.text(low)
            if name.startswith("show") or name.startswith("addCustom"):
                apply(game, name, [])
                return
            apply(game, name, [self.value(*part, names) for part in arguments])
            return
        if self.declare(low, high, names):
            return
        raise Unsupported(self.unread(low, high))

    def unread(self, low: int, high: int) -> str:
        """What a statement that is no call of the test is."""
        java = self.java
        index = low
        while index < high:
            word = java.text(index)
            if word == "=":
                declared = index - low > 1
                return "local variable" if declared else "assignment"
            if word == "(":
                called = java.text(index - 1)
                if java.text(index - 2) == ".":
                    called = f"{java.text(index - 3)}.{called}"
                return f"call {called}"
            index += 1
        return "statement"

    def record(self, path: str, method: Method, before: list[Method]) -> Record:
        game = Game()
        reasons: dict[str, None] = {}
        for setup in before:
            self.read(setup, game, dict(self.constants), reasons)
        self.read(method, game, dict(self.constants), reasons)
        # A helper or a branch that is left out may hold the `execute`.
        if not game.executed and not reasons:
            reasons["no execute"] = None
        record: Record = {
            "id": f"{path}::{method.name}",
            "hash": digest(self.java.source_of(method.first, method.last)),
            "strict": game.strict,
            "seats": 2,
            "keep_library": game.keep_library,
            "stop": game.stop,
        }
        if game.life:
            record["life"] = game.life
        if game.setup:
            record["setup"] = game.setup
        if game.actions:
            record["actions"] = game.actions
        if game.attacks:
            record["attacks"] = game.attacks
        if game.blocks:
            record["blocks"] = game.blocks
        if game.answers:
            record["answers"] = game.answers
        if game.checks:
            record["checks"] = game.checks
        if reasons:
            record["unsupported"] = list(reasons)
        return record


def _combine(operator: str, left: Value, right: Value) -> Value:
    """Java's `+`, `-` or `*` of two constants."""
    if operator == "+" and (isinstance(left, str) or isinstance(right, str)):
        return _joined(left) + _joined(right)
    if type(left) is int and type(right) is int:
        if operator == "+":
            return left + right
        return left - right if operator == "-" else left * right
    raise Unsupported("unresolved value")


def _joined(value: Value) -> str:
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, str | int):
        return str(value)
    raise Unsupported("unresolved value")


def _number(text: str) -> int:
    if not text.isdigit():
        raise Unsupported("unresolved number")
    return int(text)


def _string(literal: str) -> str:
    # Java's escapes that test strings use are Python's too.
    value: object = ast.literal_eval(literal)
    return str(value)


def parse(source: str, path: str) -> list[Record]:
    """A record for each `@Test` method of the file at `path` below `org/mage/test/`."""
    java = Java(source)
    records: list[Record] = []
    for found in classes(java):
        file = _File(java, found)
        before = [m for m in found.methods if "Before" in m.annotations]
        for method in found.methods:
            if "Test" not in method.annotations:
                continue
            record = file.record(path, method, before)
            reasons = record.get("unsupported", [])
            if "Ignore" in method.annotations or "Ignore" in found.annotations:
                reasons = ["ignored by XMage", *reasons]
            if "expected" in method.annotations["Test"].split():
                reasons = [*reasons, "expected exception"]
            if found.base != _BASE:
                reasons = [f"base class {found.base}", *reasons]
            if reasons:
                record["unsupported"] = reasons
            records.append(record)
    return records


def folder(root: Path, name: str) -> Iterator[Record]:
    """The records of every test in the folder `name` below `org/mage/test/` of the XMage
    checkout at `root`, subfolders included, ordered by path and then by place in the file.
    """
    tests = root / TESTS
    files = sorted(
        (path.relative_to(tests).as_posix(), path)
        for path in (tests / name).rglob("*.java")
    )
    for relative, path in files:
        yield from parse(path.read_text(encoding="utf-8"), relative)

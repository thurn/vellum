"""The neutral test format: one JSON object for each XMage test.

The parser of XMage's Java tests writes these records and Vellum's player of them reads
them. The pairs in `tools/tests/fixtures/xmage_tests/` show both sides.

- `id` is the path below `org/mage/test/`, `::`, the method. The fixtures use
  `cards/fixtures/<name>.java`.
- `hash` is `rulings.digest` of the method's source from the first word after its annotations
  to its closing brace, with each comment replaced by a space, then each run of whitespace
  replaced by one space. `@Before` methods are not part of it.
- `null` values and empty lists and maps may be omitted. `stop` may be omitted only when
  `unsupported` is not empty.
- An unsupported statement, a loop with its body included, is left out of the record, and the
  statements around it are still read.
- `targets` holds one entry for each target: XMage's `"A^B"` is two. An answer that XMage
  splits at `^` is a list.
- A check with no `at` is checked at `stop`. A check with `at` also has `player` and `after`,
  the number of entries of `actions` that come before the call in the source: it runs once
  that player has done those of their actions.
- `value` of a check: a number for the counts, `life` and `stack_size`; `[power, toughness]`
  for `power_toughness`; a string for `type` (`"creature"`), `subtype` (`"Goblin"`), `color`
  (letters of `WUBRG`), `ability` (the keyword as printed, `"first strike"`) and
  `attached_to` (the name of the permanent that `card` is attached to, whose controller is
  `player`). `playable` has none. `not` negates a check.
- A `tapped` check with no `value` says every permanent of the name is tapped, or, with
  `not`, none is. With a `value`, exactly that many are tapped, or, with `not`, untapped.
- `player` is `A` to `D`, seats P0 to P3 in turn order. XMage's multiplayer games take turns
  A, D, C, B, so the parser writes XMage's `playerD` of a four-player game as `B`.
- `commander` marks a Commander game, whose `command` zone holds commanders.
- `counter` of a `counter_count` check is the counter's name, `"+1/+1"` or `"loyalty"`.
"""

from __future__ import annotations

import re
from collections.abc import Callable
from typing import NotRequired, TypedDict, cast

SEATS = ("A", "B", "C", "D")
# The variants of `TurnStep` in `engine/crates/vellum_card/src/ids.rs`.
STEPS = (
    "Untap",
    "Upkeep",
    "Draw",
    "PrecombatMain",
    "BeginningOfCombat",
    "DeclareAttackers",
    "DeclareBlockers",
    "FirstStrikeDamage",
    "CombatDamage",
    "EndOfCombat",
    "PostcombatMain",
    "End",
    "Cleanup",
)
ZONES = ("battlefield", "hand", "graveyard", "library", "exile", "command")


class PlayerRef(TypedDict):
    """A target or defender that is a player."""

    player: str


Target = str | PlayerRef


class Setup(TypedDict):
    player: str
    zone: str
    card: str
    count: int
    tapped: bool


class Time(TypedDict):
    turn: int
    step: str


class Action(TypedDict):
    player: str
    turn: int
    step: str
    do: str
    card: NotRequired[str | None]
    ability: NotRequired[str | None]
    targets: NotRequired[list[Target]]
    on_stack: NotRequired[str | None]
    count: NotRequired[int | None]


class Attack(TypedDict):
    player: str
    turn: int
    card: str
    defender: NotRequired[Target | None]


class Block(TypedDict):
    player: str
    turn: int
    card: str
    attacker: str


class Skip(TypedDict):
    skip: bool


class Amount(TypedDict):
    amount: int


class X(TypedDict):
    x: int


Single = str | bool | Skip | Amount | X | PlayerRef
Answer = Single | list[Single]


class Answers(TypedDict):
    choices: NotRequired[list[Answer]]
    targets: NotRequired[list[Answer]]
    modes: NotRequired[list[Answer]]


Check = TypedDict(
    "Check",
    {
        "at": NotRequired[Time | None],
        "after": NotRequired[int | None],
        "check": str,
        "player": NotRequired[str | None],
        "card": NotRequired[str | None],
        "ability": NotRequired[str | None],
        "counter": NotRequired[str | None],
        "value": NotRequired[int | str | list[int] | None],
        "not": NotRequired[bool],
    },
)


class Record(TypedDict):
    id: str
    hash: str
    strict: bool
    seats: int
    commander: NotRequired[bool]
    life: NotRequired[dict[str, int]]
    keep_library: NotRequired[list[str]]
    setup: NotRequired[list[Setup]]
    actions: NotRequired[list[Action]]
    attacks: NotRequired[list[Attack]]
    blocks: NotRequired[list[Block]]
    answers: NotRequired[dict[str, Answers]]
    stop: NotRequired[Time | None]
    checks: NotRequired[list[Check]]
    unsupported: NotRequired[list[str]]


# A validator adds what is wrong with a value, found at a path, to a list.
Validator = Callable[[object, str, list[str]], None]


def _is(test: Callable[[object], bool], wanted: str) -> Validator:
    def validate(value: object, path: str, found: list[str]) -> None:
        if not test(value):
            found.append(f"{path}: {value!r} is not {wanted}")

    return validate


def _list(item: Validator) -> Validator:
    def validate(value: object, path: str, found: list[str]) -> None:
        if not isinstance(value, list):
            found.append(f"{path}: {value!r} is not a list")
            return
        for index, entry in enumerate(cast(list[object], value)):
            item(entry, f"{path}[{index}]", found)

    return validate


def _object(
    required: dict[str, Validator], optional: dict[str, Validator] | None = None
) -> Validator:
    """An object with these fields; an optional one may also be `null`."""
    others: dict[str, Validator] = optional or {}

    def validate(value: object, path: str, found: list[str]) -> None:
        if not isinstance(value, dict):
            found.append(f"{path}: {value!r} is not an object")
            return
        fields = cast(dict[str, object], value)
        prefix = f"{path}." if path else ""
        found.extend(
            f"{prefix}{name}: missing" for name in required if name not in fields
        )
        for name, field in fields.items():
            if name in required:
                required[name](field, prefix + name, found)
            elif name not in others:
                found.append(f"{prefix}{name}: unknown field")
            elif field is not None:
                others[name](field, prefix + name, found)

    return validate


def _one_of(*values: str) -> Validator:
    return _is(lambda value: value in values, f"one of {', '.join(values)}")


def _integer(value: object) -> bool:
    return type(value) is int


_text: Validator = _is(lambda value: isinstance(value, str), "a string")
_int: Validator = _is(_integer, "a number")
_bool: Validator = _is(lambda value: isinstance(value, bool), "true or false")
_seat: Validator = _one_of(*SEATS)
_step: Validator = _one_of(*STEPS)


def _target(value: object, path: str, found: list[str]) -> None:
    if isinstance(value, dict):
        _object({"player": _seat})(cast(object, value), path, found)
    else:
        _text(value, path, found)


_ANSWER_OBJECTS: dict[str, Validator] = {
    "skip": _bool,
    "amount": _int,
    "x": _int,
    "player": _seat,
}


def _single_answer(value: object, path: str, found: list[str]) -> None:
    if isinstance(value, dict):
        fields = cast(dict[str, object], value)
        names = [name for name in fields if name in _ANSWER_OBJECTS]
        required = {name: _ANSWER_OBJECTS[name] for name in names[:1]}
        _object(required)(fields, path, found)
        if not fields:
            found.append(f"{path}: an empty answer")
    elif not isinstance(value, str | bool):
        found.append(f"{path}: {value!r} is not an answer")


def _answer(value: object, path: str, found: list[str]) -> None:
    if isinstance(value, list):
        _list(_single_answer)(cast(object, value), path, found)
    else:
        _single_answer(value, path, found)


def _by_seat(item: Validator) -> Validator:
    return _object({}, {seat: item for seat in SEATS})


_time: Validator = _object({"turn": _int, "step": _step})


# The fields each `do` requires and allows besides `player`, `turn`, `step` and `do`.
_ACTIONS: dict[str, tuple[dict[str, Validator], dict[str, Validator]]] = {
    "play_land": ({"card": _text}, {}),
    "cast": ({"card": _text}, {"targets": _list(_target), "on_stack": _text}),
    "activate": (
        {"ability": _text},
        {"card": _text, "targets": _list(_target), "on_stack": _text},
    ),
    "mana": ({"ability": _text}, {"card": _text}),
    "wait": ({}, {"count": _int}),
    "concede": ({}, {}),
}


def _action(value: object, path: str, found: list[str]) -> None:
    fields = cast(dict[str, object], value) if isinstance(value, dict) else {}
    do = fields.get("do")
    kind = _ACTIONS.get(do) if isinstance(do, str) else None
    if kind is None:
        found.append(f"{path}.do: {do!r} is not one of {', '.join(_ACTIONS)}")
        return
    required, optional = kind
    common = {"player": _seat, "turn": _int, "step": _step, "do": _text}
    _object({**common, **required}, optional)(fields, path, found)


_pair: Validator = _is(
    lambda value: isinstance(value, list)
    and len(cast(list[object], value)) == 2
    and all(_integer(part) for part in cast(list[object], value)),
    "[power, toughness]",
)
_colors: Validator = _is(
    lambda value: isinstance(value, str) and set(value) <= set("WUBRG"),
    "letters of WUBRG",
)

# The fields each `check` requires and allows besides `check`, `at`, `after` and `not`.
_count: tuple[dict[str, Validator], dict[str, Validator]] = (
    {"value": _int},
    {"player": _seat, "card": _text},
)
_owned_count: tuple[dict[str, Validator], dict[str, Validator]] = (
    {"player": _seat, "value": _int},
    {"card": _text},
)


def _of_card(value: Validator) -> tuple[dict[str, Validator], dict[str, Validator]]:
    return {"card": _text, "value": value}, {"player": _seat}


_CHECKS: dict[str, tuple[dict[str, Validator], dict[str, Validator]]] = {
    "permanent_count": _count,
    "graveyard_count": _count,
    "exile_count": _count,
    "hand_count": _owned_count,
    "library_count": _owned_count,
    "life": ({"player": _seat, "value": _int}, {}),
    "power_toughness": _of_card(_pair),
    "counter_count": (
        {"counter": _text, "value": _int},
        {"player": _seat, "card": _text},
    ),
    "tapped": ({"card": _text}, {"player": _seat, "value": _int}),
    "type": _of_card(_text),
    "subtype": _of_card(_text),
    "color": _of_card(_colors),
    "ability": _of_card(_text),
    "attached_to": _of_card(_text),
    "stack_size": ({"value": _int}, {"player": _seat}),
    "playable": ({"player": _seat, "ability": _text}, {}),
}


def _check(value: object, path: str, found: list[str]) -> None:
    fields = cast(dict[str, object], value) if isinstance(value, dict) else {}
    name = fields.get("check")
    kind = _CHECKS.get(name) if isinstance(name, str) else None
    if kind is None:
        found.append(f"{path}.check: {name!r} is not a known check")
        return
    required, optional = kind
    timed: dict[str, Validator] = {}
    if fields.get("at") is not None:
        timed = {"at": _time, "after": _int, "player": _seat}
    _object(
        {"check": _text, **required, **timed},
        {
            **{key: rule for key, rule in optional.items() if key not in timed},
            **({} if timed else {"at": _time}),
            "not": _bool,
        },
    )(fields, path, found)


_hash: Validator = _is(
    lambda value: isinstance(value, str) and bool(re.fullmatch("[0-9a-f]{12}", value)),
    "12 hex digits",
)

_record: Validator = _object(
    {
        "id": _text,
        "hash": _hash,
        "strict": _bool,
        "seats": _is(lambda value: _integer(value) and value in (2, 3, 4), "2, 3 or 4"),
    },
    {
        "keep_library": _list(_seat),
        "commander": _bool,
        "life": _by_seat(_int),
        "setup": _list(
            _object(
                {
                    "player": _seat,
                    "zone": _one_of(*ZONES),
                    "card": _text,
                    "count": _int,
                    "tapped": _bool,
                }
            )
        ),
        "actions": _list(_action),
        "attacks": _list(
            _object(
                {"player": _seat, "turn": _int, "card": _text}, {"defender": _target}
            )
        ),
        "blocks": _list(
            _object({"player": _seat, "turn": _int, "card": _text, "attacker": _text})
        ),
        "answers": _by_seat(
            _object(
                {},
                {name: _list(_answer) for name in ("choices", "targets", "modes")},
            )
        ),
        "stop": _time,
        "checks": _list(_check),
        "unsupported": _list(_text),
    },
)


def problems(record: object) -> list[str]:
    """The wrong, unknown and missing fields of a record, each with its path."""
    found: list[str] = []
    _record(record, "", found)
    if isinstance(record, dict):
        fields = cast(dict[str, object], record)
        if fields.get("stop") is None and not fields.get("unsupported"):
            found.append("stop: missing")
    return found

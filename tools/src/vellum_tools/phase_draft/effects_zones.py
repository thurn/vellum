"""Effects that act on zones and objects: sacrifice, tap, untap, attach, shuffle, discard,
mill, scry, surveil and putting a card into a library.

Each reader handles one Phase node. A search, and a move whose origin is a zone other than
the battlefield, is several Phase nodes that `compose` folds, so neither is read here.
"""

from __future__ import annotations

import re

from .amounts import amount
from .build import Build
from .effects import affected, targeted
from .node import Node, Unsupported, fixed, items, node_kind, number
from .registry import EFFECTS, Reader
from .targets import STACK, filter_of

# The "this Equipment" an attach effect moves is not a field of the Phase node, so the
# reader accepts only the wordings that name it.
ATTACHES_THIS: re.Pattern[str] = re.compile(
    r"^(When this \w+ enters(?: the battlefield)?, attach it to target |"
    r"Attach this \w+ to target )"
)
PLAYER_COUNTS = {
    "Discard": ("discard", "Discard"),
    "Mill": ("mill", "Mill"),
    "Scry": ("scry", "Scry"),
    "Surveil": ("surveil", "Surveil"),
}


def count_of(value: object, build: Build) -> tuple[int | None, str]:
    """A count as a number when it is fixed (Phase writes some as a bare integer), and as
    an `Amount` expression otherwise."""
    if type(value) is int:
        return number(value), f"Amount::Fixed({value})"
    node = value if isinstance(value, dict) else {}
    if node.get("type") == "Fixed":
        return fixed(value), f"Amount::Fixed({fixed(value)})"
    return None, amount(value, build)


def player_count(kind: str) -> Reader:
    builder: str = PLAYER_COUNTS[kind][0]
    variant: str = PLAYER_COUNTS[kind][1]

    def read(code: Node, build: Build) -> str:
        subject = affected(code, build, kind)
        if not subject.players:
            raise Unsupported(
                f"effect.target: {kind} needs a player", code.field_kind("target")
            )
        if kind == "Mill":
            code.expect("destination", "Graveyard")
        random = False
        up_to = False
        if kind == "Discard":
            code.expect("filter", None)
            code.expect("self_ref", False)
            code.expect("unless_filter", None)
            random = bool(code.take("random", False))
            up_to = bool(code.take("up_to", False))
            if random and up_to:
                raise Unsupported(
                    "effect.up_to: unsupported with random", code.field_kind("up_to")
                )
        number_, expression = count_of(code.take("count"), build)
        if random:
            result = f"discard_at_random({subject.players}, {expression})"
        elif up_to:
            if number_ is None:
                raise Unsupported(
                    "effect.count: up to a variable count", code.field_kind("count")
                )
            result = f"discard_up_to({subject.players}, {number_})"
        elif number_ is None:
            result = f"Effect::{variant} {{ player: {subject.players}, count: {expression} }}"
        else:
            result = f"{builder}({subject.players}, {number_})"
        return targeted(build, subject, result)

    return read


def sacrifice(code: Node, build: Build) -> str:
    """ "Sacrifice [this]" or "[player] sacrifices [count] [permanents] of their choice". A
    `Typed` target here is a filter the sacrificing player chooses from, never a target.
    """
    scope = build.scope
    if scope.duration is not None:
        raise Unsupported(
            "ability.duration: unsupported on Sacrifice", "ability.duration"
        )
    count = (
        number(code.take("count"), 1) if type(code.fields.get("count")) is int else None
    )
    if count is None:
        count = fixed(code.take("count"), 1)
    value = code.take("target")
    chosen = Node(value, "target")
    kind = chosen.take("type")
    if kind == "SelfRef" and count == 1 and not scope.all_players:
        chosen.finish()
        return "sacrifice(this())"
    if kind != "Typed":
        raise Unsupported(
            f"target.type: unsupported value {kind!r} for Sacrifice",
            node_kind("target", kind),
        )
    properties = items(chosen.fields.get("properties", []))
    if STACK in properties or any(
        isinstance(item, dict) and item.get("type") in ("Another", "InZone")
        for item in properties
    ):
        raise Unsupported(
            "target.properties: unsupported on Sacrifice", "effect:Sacrifice.properties"
        )
    if chosen.take("controller") is not None:
        raise Unsupported(
            "target.controller: unsupported on Sacrifice", "effect:Sacrifice.controller"
        )
    players = "each_player()" if scope.all_players else "you()"
    return f"sacrifice_chosen({players}, {filter_of(chosen, build)}, {count})"


def object_action(kind: str) -> Reader:
    def read(code: Node, build: Build) -> str:
        subject = affected(code, build, kind)
        if not subject.objects:
            raise Unsupported(
                f"effect.target: {kind} needs objects", code.field_kind("target")
            )
        return targeted(build, subject, f"Effect::{kind}({subject.objects})")

    return read


def attach(code: Node, build: Build) -> str:
    if not ATTACHES_THIS.match(build.description):
        raise Unsupported(
            "effect.target: the attached object is not in the node",
            code.field_kind("attached"),
        )
    subject = affected(code, build, "Attach")
    if not subject.objects or subject.kind != "Permanent":
        raise Unsupported(
            "effect.target: Attach needs a permanent", code.field_kind("target")
        )
    return targeted(build, subject, f"attach(this(), {subject.objects})")


def shuffle(code: Node, build: Build) -> str:
    subject = affected(code, build, "Shuffle")
    if not subject.players:
        raise Unsupported(
            "effect.target: Shuffle needs a player", code.field_kind("target")
        )
    return targeted(build, subject, f"shuffle({subject.players})")


def put_at_library_position(code: Node, build: Build) -> str:
    subject = affected(code, build, "PutAtLibraryPosition")
    if not subject.objects:
        raise Unsupported(
            "effect.target: PutAtLibraryPosition needs objects",
            code.field_kind("target"),
        )
    position = Node(code.take("position"), "position")
    kind = position.take("type")
    if kind in ("Top", "Bottom"):
        where = f"LibraryPosition::{kind}"
    elif kind == "NthFromTop":
        where = f"LibraryPosition::FromTop({number(position.take('n'), 2)})"
    else:
        raise Unsupported(
            f"position.type: unsupported value {kind!r}", node_kind("position", kind)
        )
    position.finish()
    return targeted(build, subject, f"put_into_library({subject.objects}, {where})")


for _kind in PLAYER_COUNTS:
    EFFECTS.register(_kind, player_count(_kind))
for _kind, _reader in (
    ("Sacrifice", sacrifice),
    ("Tap", object_action("Tap")),
    ("Untap", object_action("Untap")),
    ("Attach", attach),
    ("Shuffle", shuffle),
    ("PutAtLibraryPosition", put_at_library_position),
):
    EFFECTS.register(_kind, _reader)

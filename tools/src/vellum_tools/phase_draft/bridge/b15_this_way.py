"""Counts of what an instruction destroyed, exiled, sacrificed, milled or discarded.

- "Sacrifice any number of [permanents]": a choice of any number of yours, then the
  sacrifice of them. What follows reads how many with `Amount::ThatMany`.
- `FilteredTrackedSetSize` of a narrower kind than the instruction before took: "for each
  nontoken creature destroyed this way" is `Amount::Count` of `Objects::Matching` of
  `Objects::Those`. Of a kind that restricts nothing more, it is `Amount::ThatMany`, or
  after a destroy `Amount::DestroyedThisWay`.

`Objects::Those` and `Amount::ThatMany` name what the instruction before did, so a count
after any other instruction stays refused. So do a count by controller that also narrows
the kind, and what was "put into a graveyard" or "died" after a destroy, which Vellum's
destroyed permanents do not say exactly.
"""

from __future__ import annotations

import json
import re
from typing import cast

from ... import render_diff
from ..build import Build
from ..node import Json, Node, Unsupported, items, tag
from ..registry import EFFECTS, QUANTITIES, Reader
from ..targets import filter_of
from . import b13_choice, b13_later, b13_refs

# Imported for their registrations, whose readers this module wraps.
from . import b4_trigger_limits_discards as _amounts  # noqa: F401
from . import b14_choices as _choices  # noqa: F401

ANY_NUMBER = "any_number_sacrificed"
SAYS_ANY_NUMBER: re.Pattern[str] = re.compile(
    r"(?:^|[.,:—] |\bthen )sacrifice any number of\b", re.IGNORECASE
)
# Each cause: the instructions that do it, and the words that say "this way" of it.
DONE: dict[str, tuple[frozenset[str], str]] = {
    "Destroyed": (frozenset({"Destroy", "DestroyAll"}), r"\bdestroyed this way\b"),
    "Exiled": (frozenset({"ChangeZone", "ChangeZoneAll"}), r"\bexiled this way\b"),
    "Sacrificed": (frozenset({"Sacrifice"}), r"\bsacrificed this way\b"),
    "Discarded": (frozenset({"Discard", "DiscardCard"}), r"\bdiscarded this way\b"),
    "Milled": (
        frozenset({"Mill"}),
        r"\bmilled this way\b|\bput into (?:your|their) graveyard this way\b",
    ),
    "Returned": (
        frozenset({"Bounce"}),
        r"\breturned to (?:its|their) owner's hand this way\b",
    ),
}
NON_TOKEN: Json = {"type": "NonToken"}


def words(build: Build) -> str:
    """The text being read. A later link of a chain has no text of its own, so it reads
    its ability's, which `b13_later` noted. That note outlives its ability, so the text of
    the node at hand comes first."""
    text = build.description or str(build.noted.get(b13_later.TEXT, ""))
    return render_diff.strip_reminder_text(text, render_diff.Context(()))


def reject(kind: str, why: str) -> Unsupported:
    return Unsupported(f"{kind}: {why}", kind)


def yours(value: object) -> Json:
    """A sacrificing player's filter: only permanents they control can be sacrificed."""
    node = dict(cast(Json, value))
    if node.get("type") == "Or":
        node["filters"] = [yours(each) for each in items(node.get("filters"))]
        return node
    if node.get("controller") not in (None, "You"):
        raise reject("effect:Sacrifice.controller", "another player's permanents")
    node["controller"] = "You"
    return node


def any_number_count(code: Node) -> bool:
    """Whether a sacrifice's count is "any number": up to all that its target matches."""
    target = code.fields.get("target")
    return code.fields.get("count") == {
        "type": "UpTo",
        "max": {"type": "Ref", "qty": {"type": "ObjectCount", "filter": target}},
    }


def sacrifice_any_number(code: Node, build: Build) -> str:
    kind = "effect:Sacrifice.count"
    scope = build.scope
    if scope.duration is not None or scope.all_players or scope.up_to:
        raise reject(f"{kind}@scope", "not only your own sacrifice")
    if build.optional:
        raise reject(f"{kind}@optional", "an optional choice of any number")
    if not SAYS_ANY_NUMBER.search(words(build)):
        raise reject(f"{kind}@wording", "not 'sacrifice any number of'")
    b13_choice.check_chain(build)
    code.take("count")
    objects = b13_choice.chosen_set(yours(code.take("target")), "Battlefield", build)
    build.chose_itself = True
    build.noted[ANY_NUMBER] = True
    chosen = f"choose_any_number(you(), {objects}, Prompt::new(Purpose::Sacrifice))"
    return f"sequence(&[{chosen}, sacrifice(those())])"


def sacrifice(previous: Reader) -> Reader:
    def read(code: Node, build: Build) -> str:
        if any_number_count(code):
            return sacrifice_any_number(code, build)
        return previous(code, build)

    return read


def after_any_number(build: Build) -> bool:
    return bool(build.noted.get(ANY_NUMBER)) and build.chain[-1:] == ["Sacrifice"]


def that_much(previous: Reader) -> Reader:
    """ "That much" after a sacrifice of any number: how many were sacrificed."""

    def read(node: Node, build: Build) -> str:
        if after_any_number(build):
            return "Amount::ThatMany"
        return previous(node, build)

    return read


def cause_of(node: Node, build: Build) -> str | None:
    """Which of `DONE` the count is of, when the instruction before is the only one that can
    have made the set. Phase does not always say the cause."""
    cause = node.fields.get("caused_by")
    destination = node.fields.get("destination")
    previous = build.links[-1][0] if build.links else ""
    if destination is not None:
        return "Milled" if (destination, previous) == ("Graveyard", "Mill") else None
    if cause is None:
        text = words(build)
        fitting = [
            name
            for name, (instructions, wording) in DONE.items()
            if previous in instructions and re.search(wording, text, re.IGNORECASE)
        ]
        return fitting[0] if len(fitting) == 1 else None
    if not isinstance(cause, str) or cause not in DONE:
        return None
    instructions, wording = DONE[cause]
    said = re.search(wording, words(build), re.IGNORECASE)
    return cause if previous in instructions and said else None


def narrowing(counted: Json, cause: str, moved: Json | None) -> Json | None:
    """What `counted` asks of an object beyond what the instruction before already did, as a
    `Typed` node, or None when a filter of the objects as they are now cannot say it."""
    if tag(counted) == "Or":
        # "Artifact or land cards": each alternative is asked of the cards moved.
        return counted if moved is None else None
    if tag(counted) != "Typed":
        return None
    types = items(counted.get("type_filters"))
    properties = items(counted.get("properties") or [])
    controller = counted.get("controller")
    plain = types in ([], ["Card"]) and not properties
    if moved is None:
        # Cards that were never permanents: any filter of cards reads them.
        return counted if controller is None else None
    taken = items(moved.get("type_filters"))
    if types == ["Permanent"] and cause != "Exiled":
        types = []
    types = [each for each in types if each != "Card" and each not in taken]
    properties = [
        p for p in properties if p not in items(moved.get("properties") or [])
    ]
    if plain:
        types = []
    # A permanent that left the battlefield is read as the card it is now, which says its
    # type and whether it is a token, but not what else it was.
    if any(p != NON_TOKEN for p in properties) or any(
        not (isinstance(each, dict) and "Non" in each) for each in types
    ):
        return None
    if controller not in (None, "You") or (
        controller == "You" and (types or properties)
    ):
        return None
    return {
        "type": "Typed",
        "type_filters": types,
        "controller": controller,
        "properties": properties,
    }


def moved_permanents(kind: str, effect: Json) -> tuple[bool, Json | None]:
    """Whether the instruction before moved permanents, and the filter of them. Cards moved
    from a graveyard, a hand or a library have no filter to subtract."""
    if kind in ("Mill", "Discard", "DiscardCard"):
        return False, None
    if kind.startswith("ChangeZone"):
        if effect.get("origin") == "Graveyard":
            return False, None
        if '"zone": "Graveyard"' in json.dumps(effect.get("target")):
            return False, None
    target = effect.get("target")
    if not isinstance(target, dict) or tag(cast(Json, target)) not in ("Typed", "Or"):
        return True, None
    return True, cast(Json, target)


def names_each_one(build: Build) -> bool:
    """Whether the instruction that counts also acts on the set itself, as "for each card
    exiled this way, create a copy of that card" does. Repeating it would copy every card
    each time."""
    chain = build.noted.get(b13_later.CHAIN)
    index = len(build.links)
    if not isinstance(chain, list) or index >= len(cast(list[object], chain)):
        return False
    link = cast(list[Json], chain)[index]
    return '"TrackedSet"' in json.dumps(link.get("effect"))


def narrowed(node: Node, build: Build) -> str | None:
    """The count, or None when this reader does not take it."""
    link = b13_refs.previous_link(build)
    cause = cause_of(node, build)
    counted = node.fields.get("filter")
    if link is None or cause is None or not isinstance(counted, dict):
        return None
    if names_each_one(build):
        raise reject(
            "qty:FilteredTrackedSetSize@per_object", "each object has its own effect"
        )
    permanents, moved = moved_permanents(*link)
    if permanents and (moved is None or tag(moved) != "Typed"):
        # Several kinds were moved, so only a count of all of them is sure.
        if cast(Json, counted) != {
            "type": "Typed",
            "type_filters": ["Permanent"],
            "controller": None,
            "properties": [],
        }:
            return None
        rest: Json | None = {"type": "Typed", "type_filters": [], "properties": []}
    else:
        rest = narrowing(cast(Json, counted), cause, moved if permanents else None)
    if rest is None:
        return None
    controller = rest.get("controller")
    if tag(rest) == "Typed":
        types = items(rest.get("type_filters"))
        everything = types in ([], ["Card"]) and not rest.get("properties")
        if everything:
            for key in ("caused_by", "destination", "filter"):
                node.fields.pop(key, None)
            if controller == "You":
                return "Amount::ThoseOf(Players::You)"
            return b13_refs.how_many(cause)
    if rest.get("type") == "Or":
        filters = [card_filter(each, build) for each in items(rest.get("filters"))]
        if len(filters) < 2 or None in filters:
            return None
        filtered = f"Filter::AnyOf(&[{', '.join(cast(list[str], filters))}])"
    else:
        one = card_filter(rest, build)
        if one is None:
            return None
        filtered = one
    for key in ("caused_by", "destination", "filter"):
        node.fields.pop(key, None)
    return f"Amount::Count(&Objects::Matching(&Objects::Those, {filtered}))"


def card_filter(value: object, build: Build) -> str | None:
    typed = Node(value, "qty:FilteredTrackedSetSize.filter")
    typed.expect("type", "Typed", required=True)
    if typed.fields.get("controller") is not None:
        return None
    result = filter_of(typed, build)
    typed.finish()
    return result


def this_way(previous: Reader) -> Reader:
    def read(node: Node, build: Build) -> str:
        result = narrowed(node, build)
        return previous(node, build) if result is None else result

    return read


EFFECTS.readers["Sacrifice"] = sacrifice(EFFECTS.reader("Sacrifice"))
QUANTITIES.readers["EventContextAmount"] = that_much(
    QUANTITIES.reader("EventContextAmount")
)
QUANTITIES.readers["FilteredTrackedSetSize"] = this_way(
    QUANTITIES.reader("FilteredTrackedSetSize")
)

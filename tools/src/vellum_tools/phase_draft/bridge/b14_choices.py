"""Choices made as an ability resolves, and instructions done a computed number of times.

These are the shapes `b13_choice` and `b13_repeat` refuse, so this module's readers are
tried first and hand every other shape to them.

- "Untap up to five lands" is `untap_up_to`, and "tap any number of untapped creatures you
  control" is a `choose_any_number` followed by the tap.
- "Exile any number of [permanents] you control until this leaves the battlefield" is the
  same choice followed by `exile_until_this_leaves`.
- "Put a card an opponent owns from exile into that player's graveyard", and the returns of
  a card from exile, choose among the cards in exile and then move the one chosen.
- "[Instruction] X times" and "copy it for each ..." read the amount once: `do_times`, or
  `copy_spell_times` for a copy.
"""

from __future__ import annotations

import json
import re

from ..amounts import amount
from ..build import Build, put_onto
from ..node import Node, Unsupported, fixed, items, tag
from ..registry import EFFECT_CHOICES, QUANTITIES, Reader
from . import b13_choice, b13_refs, b13_repeat, b14_entry
from .b7_amounts_refs import counter_variants

TAP_ANY: re.Pattern[str] = re.compile(r"\btap any number of untapped\b", re.IGNORECASE)
UNTAP_UP_TO: re.Pattern[str] = re.compile(r"\buntap up to \w+\b", re.IGNORECASE)
ANY_NUMBER: re.Pattern[str] = re.compile(r"\bexile any number of\b", re.IGNORECASE)
# The words that make each pass of a repeated instruction about a different player, which
# one amount would lose.
PER_PLAYER: re.Pattern[str] = re.compile(r"\bthat (?:player|opponent)\b", re.IGNORECASE)
# The instructions done again a computed number of times. Each needs no new target or
# choice of its own player for a pass.
TIMES = ("CopySpell", "CopyTokenOf", "Investigate", "Proliferate")
EXILED_AND = "ExiledBySource"


def refused(why: str, what: str) -> Unsupported:
    return Unsupported(f"choice: {why}", f"choice@{what}")


def name_counters() -> None:
    """Teaches `b13_choice` every counter, as it names only +1/+1, -1/-1 and loyalty. This
    reads the catalogs, so it waits until a counter is chosen rather than at import."""
    for name, variant in counter_variants().items():
        b13_choice.COUNTERS.setdefault(name, variant)


def choice(kind: str, code: Node, build: Build) -> Reader | None:
    """This module's reader of a choice that `b13_choice` refuses, or its reader."""
    if build.at_resolution and not build.random_choice and grants(kind, code, build):
        # The permission is used after this resolves, so nothing is chosen now.
        build.at_resolution = False
        return None
    selected = code.fields.get("selection") in b13_choice.AT_RESOLUTION
    if kind == "PutCounter" and (build.at_resolution or selected):
        name_counters()
    if (build.at_resolution or selected) and not build.scope.all_players:
        random = build.random_choice
        reader = resolution_reader(kind, code, build)
        if reader is not None and (not random or reader is from_exile):
            build.at_resolution = False
            if selected:
                code.take("selection")
            return reader
    return b14_entry.chosen_moves(kind, code, build)


def grants(kind: str, code: Node, build: Build) -> bool:
    """A permission to cast a card an earlier instruction names, until a stated time."""
    return (
        kind == "CastFromZone"
        and build.scope.duration is not None
        and tag(code.fields.get("target")) in ("ParentTarget", "TrackedSetFiltered")
    )


def names_exile(value: object) -> bool:
    """Whether the target says which cards in exile it means."""
    node = value if isinstance(value, dict) else {}
    in_exile = {"type": "InZone", "zone": "Exile"}
    return tag(node) == "And" or in_exile in items(node.get("properties") or [])


def resolution_reader(kind: str, code: Node, build: Build) -> Reader | None:
    if kind in ("Tap", "Untap") and build.scope.duration is None:
        return tap_choice if kind == "Tap" else untap_choice
    if kind != "ChangeZone":
        return None
    if (
        build.scope.duration == "UntilHostLeavesPlay"
        and code.fields.get("destination") == "Exile"
        and code.fields.get("origin") is None
    ):
        return exile_until
    if (
        build.scope.duration is None
        and code.fields.get("origin") == "Exile"
        and names_exile(code.fields.get("target"))
    ):
        return from_exile
    return None


def set_counts(build: Build) -> tuple[int, int | None]:
    """The least and most of the link's `multi_target`, which this reader takes."""
    counts, build.chosen_counts = build.chosen_counts, None
    if counts is None:
        return 1, 1
    if counts.x or counts.distribute is not None:
        raise refused("a count that is computed", "count")
    return counts.least, counts.most


def untap_choice(code: Node, build: Build) -> str:
    b13_choice.check_chain(build)
    least, most = set_counts(build)
    if least != 0 or most is None or not UNTAP_UP_TO.search(build.description):
        raise refused("an untap that is not up to a number", "untap_count")
    objects = b13_choice.chosen_set(code.take("target"), "Battlefield", build)
    return f"untap_up_to(you(), {most}, {objects})"


def any_number(code: Node, build: Build, then: str) -> str:
    """A choice of any number of permanents, and then `then` of them."""
    objects = b13_choice.chosen_set(code.take("target"), "Battlefield", build)
    build.chose_itself = True
    chosen = f"choose_any_number(you(), {objects}, Prompt::new(Purpose::Choose))"
    return f"sequence(&[{chosen}, {then}])"


def check_any_number(build: Build) -> None:
    """A choice of any number says its own "you may", since it may choose none, so a later
    link may follow an optional one, but only a link that no condition gates."""
    following = build.chain_after
    if following is None:
        return
    link = following if isinstance(following, dict) else {}
    if "ParentTarget" in json.dumps(following) or (
        build.optional and link.get("condition") is not None
    ):
        b13_choice.check_chain(build)


def tap_choice(code: Node, build: Build) -> str:
    check_any_number(build)
    if set_counts(build) != (0, None) or not TAP_ANY.search(build.description):
        raise refused("a tap that is not of any number", "tap_count")
    return any_number(code, build, "Effect::Tap(those())")


def exile_until(code: Node, build: Build) -> str:
    b13_choice.check_chain(build)
    if set_counts(build) != (0, None) or not ANY_NUMBER.search(build.description):
        raise refused("an exile that is not of any number", "duration")
    code.take("destination")
    code.take("origin")
    for flag in (
        "owner_library",
        "enter_transformed",
        "under_your_control",
        "enter_tapped",
        "enters_attacking",
    ):
        code.expect(flag, False)
    build.moved = "exiled"
    return any_number(code, build, "exile_until_this_leaves(those())")


def exiled_objects(value: object, build: Build) -> str:
    """The cards in exile to choose among: those this object exiled, or a player's."""
    node = value if isinstance(value, dict) else {}
    if tag(node) != "And":
        return b13_choice.chosen_set(value, "Exile", build)
    members = items(Node(node, "target").take("filters"))
    if len(members) != 2 or members[1] != {"type": EXILED_AND}:
        raise refused("a set that is not exiled with this", "set:And")
    typed = Node(members[0], "target")
    typed.expect("type", "Typed", required=True)
    if typed.fields.get("controller") is not None or typed.fields.get("properties"):
        raise refused("a narrowed card exiled with this", "set:And")
    types = items(typed.take("type_filters", []))
    typed.finish()
    if types == ["Card"]:
        return "exiled_with_this()"
    if types == ["Creature"]:
        return "Objects::Matching(&exiled_with_this(), Filter::Types(Types::CREATURE))"
    raise refused("a type of card exiled with this", "set:And")


def from_exile(code: Node, build: Build) -> str:
    """ "[You may] put a card in exile [into a graveyard, into a hand, onto the
    battlefield]"."""
    random, build.random_choice = build.random_choice, False
    b13_choice.check_chain(build)
    if build.chosen_counts is not None:
        raise refused("a choice of several", "several")
    code.expect("origin", "Exile", required=True)
    for flag in (
        "owner_library",
        "enter_transformed",
        "under_your_control",
        "enter_tapped",
        "enters_attacking",
    ):
        code.expect(flag, False)
    destination = code.take("destination")
    under = code.take("enters_under")
    if under not in (None, "You") or (under and destination != "Battlefield"):
        raise refused("an unreadable controller", "controller")
    text = build.description.lower()
    if destination == "Graveyard" and "graveyard" in text:
        then, place = "put_into_graveyard(those())", "Graveyard"
    elif destination == "Hand" and "hand" in text:
        then, place = "return_to_hand(those())", "Hand"
    elif destination == "Battlefield" and "onto the battlefield" in text:
        player = "you()" if under else ""
        then, place = put_onto(build, "those()", player), "Battlefield"
    else:
        raise refused(f"a move to {destination}", "destination")
    objects = exiled_objects(code.take("target"), build)
    build.moved = ""
    return f"sequence(&[{b13_choice.pick(objects, place, random, build)}, {then}])"


def repeated(kind: str, value: object) -> Reader:
    def read(code: Node, build: Build) -> str:
        unsupported = Unsupported(
            f"ability.repeat_for: unsupported on {kind}", f"ability.repeat_for@{kind}"
        )
        if (
            build.scope.all_players
            or build.scope.duration is not None
            or build.scope.up_to
            or build.chosen_counts is not None
            or PER_PLAYER.search(build.description)
        ):
            raise unsupported
        if tag(value) == "Fixed":
            times = f"Amount::Fixed({fixed(value, 2, 10)})"
        else:
            times = amount(value, build)
        before = len(build.targets)
        once = b13_repeat.read_once(kind, code, build)
        if len(build.targets) != before and kind not in ("CopySpell", "CopyTokenOf"):
            raise unsupported
        if kind == "CopySpell":
            copy = re.fullmatch(r"copy_spell\((.*)\)", once)
            if copy is None:
                raise unsupported
            return f"copy_spell_times({copy[1]}, {times})"
        return f"do_times(&{times}, &{once})"

    return read


def repeats(kind: str, code: Node, build: Build) -> Reader | None:
    value = build.repeat_for
    fixed_here = tag(value) == "Fixed" and kind in b13_repeat.REPEATED
    if value is None or fixed_here or kind not in TIMES:
        return b13_repeat.choice(kind, code, build)
    build.repeat_for = None
    return repeated(kind, value)


def tapped_this_way(previous: Reader) -> Reader:
    """ "For each creature tapped this way", which Phase writes with no cause: every object
    the tap before chose was tapped."""

    def read(node: Node, build: Build) -> str:
        link = b13_refs.previous_link(build)
        if (
            node.fields.get("caused_by") is None
            and link is not None
            and link[0] == "Tap"
            and "tapped this way" in b13_refs.words(build)
        ):
            moved = link[1].get("target")
            counted = node.fields.get("filter")
            if (
                isinstance(moved, dict)
                and isinstance(counted, dict)
                and counted.get("controller") is None
                and b13_refs.covers(counted, moved)
            ):
                node.take("filter")
                return "Amount::ThatMany"
        return previous(node, build)

    return read


def replace(old: object, new: object) -> None:
    readers = EFFECT_CHOICES.readers
    readers[readers.index(old)] = new  # type: ignore[assignment, arg-type]


# `b14_entry` reads how a moved card enters around `b13_choice`, so it stands where that was.
replace(b14_entry.chosen_moves, choice)
replace(b13_repeat.choice, repeats)
QUANTITIES.readers["FilteredTrackedSetSize"] = tapped_this_way(
    QUANTITIES.reader("FilteredTrackedSetSize")
)

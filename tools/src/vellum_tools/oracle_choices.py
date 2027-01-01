"""Choices that a card's Oracle text words and an oracle asks in its own way.

Vellum answers with a number: the place of a form among those a creature may become as it
enters, or a kind of counter. XMage asks for the form by its words, and asks "Remove a [kind]
counter?" once for each kind. Forge asks whether to remove a counter before it asks which kind.
"""

from __future__ import annotations

import json
import re
from collections.abc import Mapping
from itertools import islice, takewhile
from typing import TYPE_CHECKING, cast

from .card_facts import Json, Unsupported
from .oracle_counters import forge_counters, require_counter
from .trace_answers import color_set

if TYPE_CHECKING:
    from .xmage_trace import Position

# "A 3/3 artifact creature", "a 1/6 Wall artifact creature with defender in addition to its other
# types". The subtype a form adds is not among the words XMage offers.
FORM: re.Pattern[str] = re.compile(
    r"(an? \d+/\d+ )(?:[A-Z][a-z]+ )?((?:artifact )?creature(?: with [a-z ]+?)?)"
    r"(?=,|\.| in addition)"
)
# The purpose the Forge steps give the choice of a kind for a removal that may be declined.
REMOVE_ONE = "remove-one-counter"
# The purpose of the choice of the spell to copy next, of several that one effect copies.
COPY_ORDER = "copy-order"
COLOR_SET = "color-set"


# Pure power/toughness forms ("your choice of 5/1 or 1/5") that XMage offers as "a 5/1 creature".
PT_FORM: re.Pattern[str] = re.compile(r"\b(\d+/\d+)\b")


def forms(oracle: Mapping[str, str]) -> list[str]:
    """The forms of the one card in `oracle` that becomes one of several as it enters."""
    for text in oracle.values():
        marker = "it becomes your choice of"
        if marker in text:
            found = [size + rest for size, rest in FORM.findall(text)]
            if found:
                return found
            tail = text.split(marker, 1)[1].split(".", 1)[0]
            pts = PT_FORM.findall(tail)
            if pts:
                return [f"a {pt} creature" for pt in pts]
    raise Unsupported("a choice of form that no card's Oracle text words")


def may_remove_one(oracle: Mapping[str, str], name: str) -> bool:
    """Whether an ability of the card may remove a single counter of any kind, or none."""
    return "you may remove a counter from" in oracle.get(name, "").lower()


def chooses_color_set(oracle: Mapping[str, str], source: str) -> bool:
    """Whether an effect lets the player choose one or more colors."""
    return "the color or colors of your choice" in oracle.get(source, "").lower()


def forge_purpose(oracle: Mapping[str, str], purpose: object, position: Json) -> object:
    """Distinguish choices that Forge asks in another form from choices of the same kind."""
    # Forge asks which creatures to tap as any other choice of permanents.
    if purpose == "tap-any-number":
        return "choose"
    stack = cast(list[Json], position.get("stack", []))
    if purpose not in ("color", "remove-counter-kind") or not stack:
        return purpose
    source = cast(str, stack[-1]["name"])
    if purpose == "color" and chooses_color_set(oracle, source):
        return COLOR_SET
    if purpose == "remove-counter-kind" and may_remove_one(oracle, source):
        return REMOVE_ONE
    return purpose


def forge_color_sets(steps: list[Json]) -> list[Json]:
    """Replace each run of color picks with the one answer Forge's chooseColors takes."""
    combined: list[Json] = []
    index = 0
    while index < len(steps):
        step = steps[index]
        index += 1
        if step.get("purpose") == COLOR_SET:
            following = takewhile(
                lambda later, player=step["player"]: later.get("purpose") == COLOR_SET
                and later.get("kind") == "ChooseUpTo"
                and later.get("player") == player,
                islice(steps, index, None),
            )
            colors, used = color_set(
                cast(Json, answer["pick"]) for answer in (step, *following)
            )
            step = {**step, "pick": {"pick": "Colors", "colors": colors}}
            index += used - 1
        combined.append(step)
    return combined


def refuse_like_spells(pick: Json, stack: list[Json]) -> None:
    """Refuses a choice of the spell or ability to copy next where the stack holds two of its name.
    The trace names the spell, or the source of the ability, and says no more, so an oracle could
    copy the other one."""
    name = pick.get("card")
    alike = [bool(item.get("spell")) for item in stack if item["name"] == name]
    if (sum(alike) or len(alike)) != 1:
        raise Unsupported("the order of copies of spells that share a name")


def name_counter(step: Json, position: Json) -> None:
    """Gives a Forge step that removes one counter the kind's name in Forge."""
    pick = cast(Json, step.get("pick", {}))
    if step.get("purpose") != REMOVE_ONE or pick.get("pick") != "Number":
        return
    offered = cast(list[tuple[int, str]], position["counter_kinds"])
    kind = next(name for number, name in offered if number == pick["n"])
    named = require_counter(forge_counters(), kind, "Forge", "in a choice of a kind")
    step["pick"] = {**pick, "counter": named}


def xmage_choice(
    oracle: Mapping[str, str], purpose: object, pick: Json, p: Position
) -> str | None:
    """The choice XMage's test player queues for this answer, as a Java expression, or `None` for
    a purpose that is not asked here."""
    if purpose == "form":
        return f'"{forms(oracle)[cast(int, pick["n"])]}"'
    if purpose == "play-permission":
        # XMage lists each permission under the name of the object that gives it.
        if pick["pick"] == "Done":
            raise Unsupported("a card played by an effect rather than a permanent")
        return json.dumps(pick["card"])
    if purpose != "remove-counter-kind":
        return None
    source = cast(str, p.stack[-1]["name"]) if p.stack else ""
    if may_remove_one(oracle, source) and len(p.counter_kinds) == 1:
        return "false" if pick["pick"] == "Done" else "true"
    # XMage's RemoveCounterCost and RemoveCounterTargetEffect ask the kind of counter once, with
    # how many of it, where Vellum asks a kind for each counter. An effect that asks about each
    # kind in turn does so in an order the script cannot know.
    raise Unsupported("a choice of the kind of counter to remove")

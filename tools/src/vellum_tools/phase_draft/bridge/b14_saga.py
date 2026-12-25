"""A Saga's chapters, and the lore counter it enters with.

Phase writes one `CounterAdded` trigger for each chapter number, with `saga_chapter`
repeating its counter threshold. `read` takes them and the entry replacement out of a
face's entry before the rest of it is read. It reads each Oracle paragraph ("I, II — ...")
as one chapter ability of its own, so that a paragraph no reader knows is refused with its
own node kind and hides nothing about the others. It takes only the exact shapes; anything
else stays for a reader to refuse.
"""

from __future__ import annotations

import re
from dataclasses import replace
from typing import TYPE_CHECKING, cast

from ..build import Ability, Build
from ..compose import ability
from ..node import Json, Node, Unsupported, tag
from ..registry import EFFECTS, Reader
from .b7_triggers_counters import (
    chapter_body,
    chapter_error,
    chapter_line,
    chapter_number,
    intrinsic,
)

if TYPE_CHECKING:
    from ...draft_reading import Reading

# The flavor name some chapters print after their symbols: "I — Sonic Wings — ...".
NAMED: re.Pattern[str] = re.compile(r"^[IVX, ]+ — (?P<name>[^—.]+?) — ")

# CR 715.3a: a Saga without read ahead enters with a lore counter. The engine does this,
# so the card's file says nothing about it.
LORE_COUNTER: Json = {
    "type": "PutCounter",
    "counter_type": "lore",
    "count": {"type": "Fixed", "value": 1},
    "target": {"type": "SelfRef"},
}
# Each field of the replacement that says it, and of the ability it executes. Any other
# field must be empty.
ENTERS_WITH_LORE: Json = {
    "event": "Moved",
    "mode": {"type": "Mandatory"},
    "valid_card": {"type": "SelfRef"},
    "description": "Saga ETB lore counter",
    "destination_zone": "Battlefield",
}


def enters_with_lore(raw: object) -> bool:
    """Whether a replacement is the one that gives a Saga its first lore counter."""
    if not isinstance(raw, dict):
        return False
    fields = dict(cast(Json, raw))
    execute = fields.pop("execute", None)
    if not isinstance(execute, dict):
        return False
    body = dict(cast(Json, execute))
    if body.pop("effect", None) != LORE_COUNTER or body.pop("kind", None) != "Spell":
        return False
    return (
        not any(body.values())
        and all(
            value == ENTERS_WITH_LORE.get(key) or (not value and key != "description")
            for key, value in fields.items()
        )
        and fields.get("description") == ENTERS_WITH_LORE["description"]
    )


# The one wording with which a later chapter returns what an earlier one exiled, which
# Phase writes as the tracked set of its own ability, where nothing was tracked.
RETURNS: str = "return the exiled card to the battlefield under its owner's control."
TRACKED_RETURN: Json = {
    "type": "ChangeZone",
    "origin": None,
    "destination": "Battlefield",
    "target": {"type": "TrackedSet", "id": 0},
    "owner_library": False,
    "enter_transformed": False,
    "enter_tapped": False,
    "enters_attacking": False,
}
LINKED_RETURN: Json = {
    "type": "ChangeZoneAll",
    "origin": "Exile",
    "destination": "Battlefield",
    "target": {"type": "ExiledBySource"},
}
OPPONENTS_GRAVEYARDS: Json = {
    "type": "Typed",
    "type_filters": [],
    "controller": "Opponent",
    "properties": [],
}


def is_saga(entry: Json) -> bool:
    card_type = entry.get("card_type")
    if not isinstance(card_type, dict):
        return False
    subtypes = cast(Json, card_type).get("subtypes")
    return isinstance(subtypes, list) and "Saga" in cast(list[object], subtypes)


def chapter_of(raw: object) -> tuple[int, object] | None:
    """A chapter trigger's number and the ability it executes, or None for any other
    node."""
    if not isinstance(raw, dict):
        return None
    fields = dict(cast(Json, raw))
    number = fields.get("saga_chapter")
    if (
        type(number) is not int
        or fields.get("mode") != "CounterAdded"
        or fields.get("description") != f"Chapter {number}"
    ):
        return None
    del fields["saga_chapter"]
    node = Node(fields, "triggers:CounterAdded")
    node.take("mode")
    if chapter_number(node.take("counter_filter")) != number:
        return None
    node.take("description")
    intrinsic(node)
    return number, chapter_body(node)


def moves(execute: object) -> tuple[object, object]:
    """The destination and target of an ability whose effect is one move of one object."""
    if not isinstance(execute, dict):
        return None, None
    effect = cast(Json, execute).get("effect")
    if not isinstance(effect, dict) or tag(cast(Json, effect)) != "ChangeZone":
        return None, None
    fields = cast(Json, effect)
    return fields.get("destination"), fields.get("target")


def exiled_returns(execute: object, chapters: dict[int, object], line: str) -> object:
    """A chapter that returns "the exiled card", naming what another chapter exiled, as the
    linked ability it is (CR 607.2a). Any other chapter is returned as is."""
    destination, target = moves(execute)
    if destination != "Battlefield" or tag(target) != "TrackedSet":
        return execute
    said = line.split(" — ", 1)[1]
    others: list[object] = []
    for other in chapters.values():
        if moves(other)[0] == "Exile" and other not in others:
            others.append(other)
    if len(others) != 1 or not said.lower().startswith(RETURNS):
        return execute
    body = cast(Json, execute)
    if body["effect"] != TRACKED_RETURN:
        return execute
    return {**body, "effect": LINKED_RETURN}


def paragraph(
    line: str, numbers: list[int], chapters: dict[int, object], build: Build
) -> Ability:
    """The chapter ability of one Oracle paragraph."""
    first, last = numbers[0], numbers[-1]
    if numbers != list(range(first, last + 1)) or any(
        number not in chapters for number in numbers
    ):
        raise chapter_error(f"Unsupported Saga chapter paragraph {line!r}")
    execute = chapters[first]
    if any(chapters[number] != execute for number in numbers):
        raise chapter_error(f"Unmatched Saga chapter bodies for {line!r}")
    builder = (
        f"Ability::chapter({first})"
        if first == last
        else f"Ability::chapters::<{first}, {last}>()"
    )
    named = NAMED.match(line)
    build.description = line[named.end() :] if named else line
    drafted = ability(exiled_returns(execute, chapters, line), build, builder)
    return replace(drafted, flavor_word=named["name"]) if named else drafted


def read(entry: Json, reading: Reading) -> Json:
    """Reads a Saga face's chapters into `reading` and returns the entry without them.
    Any other face's entry is returned as is."""
    if not is_saga(entry):
        return entry
    result = dict(entry)
    if isinstance(replacements := entry.get("replacements"), list):
        result["replacements"] = [
            raw for raw in cast(list[object], replacements) if not enters_with_lore(raw)
        ]
    triggers = entry.get("triggers")
    if not isinstance(triggers, list):
        return result
    chapters: dict[int, object] = {}
    others: list[object] = []
    for raw in cast(list[object], triggers):
        try:
            found = chapter_of(raw)
        except Unsupported as error:
            reading.attempt("", lambda error=error: refuse(error))
            continue
        if found is None or found[0] in chapters:
            others.append(raw)
        else:
            chapters[found[0]] = found[1]
    result["triggers"] = others
    said: set[int] = set()
    for line in reading.build.oracle_lines:
        line = line.strip()
        if not (numbers := chapter_line(line)):
            continue
        said.update(numbers)
        reading.attempt(
            line,
            lambda line=line, numbers=numbers: [
                paragraph(line, numbers, chapters, reading.build)
            ],
        )
    if not set(chapters) <= said:
        error = chapter_error("A Saga chapter has no Oracle paragraph")
        reading.attempt("", lambda: refuse(error))
    return result


def refuse(error: Unsupported) -> list[Ability]:
    raise error


def with_members(previous: Reader) -> Reader:
    """ "Create a Treasure token and a 2/2 blue Bird creature token": Phase writes each
    token after the first in `additional_members`."""

    def read_token(code: Node, build: Build) -> str:
        members = code.fields.get("additional_members")
        if not isinstance(members, list) or not members:
            return previous(code, build)
        code.take("additional_members")
        made = [previous(code, build)]
        for member in cast(list[object], members):
            node = Node(member, "effect")
            node.expect("type", "Token", required=True)
            made.append(previous(node, build))
            node.finish()
        return f"sequence(&[{', '.join(made)}])"

    return read_token


def opponents_graveyards(previous: Reader) -> Reader:
    """ "Exile all opponents' graveyards"."""

    def read_move(code: Node, build: Build) -> str:
        plain = build.scope.duration is None and not build.scope.all_players
        if (
            not plain
            or code.fields.get("origin") != "Graveyard"
            or code.fields.get("destination") != "Exile"
            or code.fields.get("target") != OPPONENTS_GRAVEYARDS
        ):
            return previous(code, build)
        for field in ("origin", "destination", "target"):
            code.take(field)
        return (
            "exile(Objects::All { zone: Zone::Graveyard, "
            "filter: Filter::Whose(&Players::EachOpponent) })"
        )

    return read_move


EFFECTS.readers["Token"] = with_members(EFFECTS.reader("Token"))
EFFECTS.readers["ChangeZoneAll"] = opponents_graveyards(EFFECTS.reader("ChangeZoneAll"))

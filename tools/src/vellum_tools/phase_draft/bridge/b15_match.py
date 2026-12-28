"""Clauses that the card says once and Phase splits, or words so that no clause matches.

- "When ~ dies or is put into exile", which Phase writes as two zone changes, is the one
  event `TriggerEvent::DiesOrExiled` (`dies_or_exiled`).
- "Whenever you play a land or cast a spell", which Phase writes as two triggers, is the one
  event `TriggerEvent::PlaysFrom` (`play_or_cast`).
- "When ~ becomes monstrous".
- Two targets "controlled by different players" (`different_controllers`).
- A spell's quoted ability that ends a sentence (`split_quoted`), and the abilities an
  instant or sorcery has in another zone (`beside_spell`).
"""

from __future__ import annotations

import re
from collections.abc import Callable, Iterable
from dataclasses import replace
from typing import cast

from ... import render_diff
from .. import triggers
from ..build import Ability, Build
from ..hoist import hoisted_trigger
from ..node import Json, Node, Unsupported
from ..registry import TRIGGER_LISTS, TRIGGERS
from ..trigger_events import SELF, expect_plain, finish
from . import b13_twin_events, b14_words

# The fields that differ between the two zone changes of "dies or is put into exile".
ZONE_CHANGE: frozenset[str] = frozenset(
    {"description", "origin", "destination", "trigger_zones"}
)
# The zones Phase has such a trigger work in: all say no more than the battlefield or, for
# the card's own ability, where the card went.
ZONES: frozenset[str] = frozenset({"Battlefield", "Graveyard", "Exile"})

YOU: Json = {"type": "Controller"}
LEGENDARY: Json = {"type": "HasSupertype", "value": "Legendary"}
IN_EXILE: Json = {"type": "InZone", "zone": "Exile"}


def typed(kind: str, *properties: Json) -> Json:
    return {
        "type": "Typed",
        "type_filters": [kind],
        "controller": None,
        "properties": list(properties),
    }


# What "play a land or cast a spell" is about, by Phase's land filter: the filter and the
# origin of the cast half, then the trigger.
PLAYS: tuple[tuple[Json | None, Json | None, Json | None, str], ...] = (
    (None, None, None, "Trigger::plays_from(Players::You, ZoneSet::ALL)"),
    (
        typed("Land", IN_EXILE),
        None,
        {"type": "Equals", "data": "Exile"},
        "Trigger::plays_from(Players::You, ZoneSet::EXILE)",
    ),
    (
        typed("Land", LEGENDARY),
        typed("Card", LEGENDARY),
        None,
        "Trigger::of(TriggerEvent::PlaysFrom { from: ZoneSet::ALL, "
        "kind: vellum_card::PlayKind::LandOrSpell }, "
        "vellum_card::Subject::A(Filter::Supertypes(Supertypes::LEGENDARY)))"
        ".whose(Players::You)",
    ),
)


def rest(node: Node, without: frozenset[str]) -> Json:
    return {key: value for key, value in node.fields.items() if key not in without}


def pairs(
    nodes: list[Node], first: str, second: str
) -> list[tuple[int, int, Node, Node]]:
    """Each trigger of the mode `first` with each other one of the mode `second`."""
    return [
        (i, j, one, two)
        for i, one in enumerate(nodes)
        for j, two in enumerate(nodes)
        if i != j
        and one.fields.get("mode") == first
        and two.fields.get("mode") == second
        and isinstance(one.fields.get("description"), str)
        and isinstance(two.fields.get("description"), str)
    ]


def joined_line(one: Node, two: Node, build: Build) -> str | None:
    """The line of the face that says the triggers `one` and `two` as one."""
    return b13_twin_events.printed_as(
        [str(one.fields["description"]), str(two.fields["description"])], build
    )


def dies_and_exile(dies: Node, exiled: Node) -> bool:
    """Whether the two are a death and the exile of the same object from the battlefield,
    with one effect and nothing else of their own."""
    subject = dies.fields.get("valid_card")
    origin = exiled.fields.get("origin")
    zones = exiled.fields.get("trigger_zones")
    return (
        dies.fields.get("origin") == "Battlefield"
        and dies.fields.get("destination") == "Graveyard"
        and exiled.fields.get("destination") == "Exile"
        # Phase may leave the origin out where the subject can only be a permanent.
        and (
            origin == "Battlefield"
            or (origin is None and subject in (SELF, {"type": "AttachedTo"}))
        )
        and isinstance(zones, list)
        and set(cast(list[str], zones)) <= ZONES
        and dies.fields.get("constraint") is None
        and dies.fields.get("condition") is None
        and dies.fields.get("batched") is False
        and rest(dies, ZONE_CHANGE) == rest(exiled, ZONE_CHANGE)
    )


def dies_or_exiled(
    nodes: list[Node], build: Build
) -> tuple[set[int], list[Ability]] | None:
    """ "When ~ dies or is put into exile, ..." (CR 700.4: "dies" is the move to a
    graveyard from the battlefield)."""
    for i, j, dies, exiled in pairs(nodes, "ChangesZone", "ChangesZone"):
        if not dies_and_exile(dies, exiled):
            continue
        said = joined_line(dies, exiled, build)
        if said is None or " or is put into exile" not in said:
            continue
        found = b14_words.event_head(dies, build)
        if found is None:
            return None
        head = found[1]
        changed = head.replace(
            "Trigger::DIES",
            "Trigger::of(TriggerEvent::DiesOrExiled, vellum_card::Subject::This)",
        ).replace("TriggerEvent::Dies,", "TriggerEvent::DiesOrExiled,")
        if changed == head:
            raise Unsupported(
                "trigger.ChangesZone: no death to add the exile to",
                "trigger:ChangesZone.exile@head",
            )
        # Draft the effect again to keep the statics and tokens it needs.
        first = triggers.abilities(dict(dies.fields), build)[0]
        builder = hoisted_trigger(changed, build)
        dies.fields["description"] = exiled.fields["description"] = said
        return {i, j}, [replace(first, builder=builder)]
    return None


def play_or_cast(
    nodes: list[Node], build: Build
) -> tuple[set[int], list[Ability]] | None:
    """ "Whenever you play a land or cast a spell, ...": playing a land is not casting it
    (CR 305.1), so Phase has a trigger for each."""
    apart = frozenset({"description", "mode", "valid_card", "spell_cast_origin"})
    for i, j, land, spell in pairs(nodes, "LandPlayed", "SpellCast"):
        said = joined_line(land, spell, build)
        if (
            said is None
            or rest(land, apart) != rest(spell, apart)
            or land.fields.get("valid_target") != YOU
            or land.fields.get("constraint") is not None
            or land.fields.get("condition") is not None
            or land.fields.get("spell_cast_origin") is not None
        ):
            continue
        shape = (
            land.fields.get("valid_card"),
            spell.fields.get("valid_card"),
            spell.fields.get("spell_cast_origin"),
        )
        trigger = next((code for *key, code in PLAYS if tuple(key) == shape), None)
        if trigger is None:
            continue
        drafted = triggers.abilities(dict(spell.fields), build)
        if len(drafted) != 1:
            return None
        builder = f"Ability::triggered(&const {{ {trigger} }})"
        land.fields["description"] = spell.fields["description"] = said
        return {i, j}, [replace(drafted[0], builder=builder)]
    return None


MONSTROUS: re.Pattern[str] = re.compile(
    r"(?:When|Whenever) (?P<who>[^,]+?) becomes monstrous, "
)


def becomes_monstrous(node: Node, build: Build) -> list[Ability]:
    """ "When ~ becomes monstrous" (CR 701.37)."""
    node.expect("valid_card", SELF, required=True)
    node.expect("batched", False)
    node.expect("destination", None)
    expect_plain(node, zones=["Battlefield"])
    found = MONSTROUS.match(build.description)
    # A card names itself in full or by its first words.
    if found is None or not (
        found["who"] in ("~", "this creature")
        or build.card_name.startswith(found["who"])
    ):
        raise Unsupported(
            "trigger.BecomeMonstrous: wording the event does not say",
            "trigger:BecomeMonstrous.wording",
        )
    return finish(node, build, "Ability::triggered(&Trigger::BECOMES_MONSTROUS)")


def different_controllers(node: Node, build: Build) -> str:
    """The `TargetSpec` method of "controlled by different players"."""
    node.expect("relation", "DoesNotShare", required=True)
    node.finish()
    if "controlled by different players" not in build.description:
        raise Unsupported(
            "ability.target_constraints: not said",
            "ability.target_constraints@wording",
        )
    return ".different(Quality::Controller)"


def split_quoted(
    text: tuple[str, ...],
    said: Iterable[str],
    context: render_diff.Context,
    clauses: Callable[[str, render_diff.Context], tuple[str, ...]],
) -> tuple[str, ...]:
    """`text` with each clause of a spell that goes on after a quoted ability split there,
    when the candidates' texts `said` say every part: the period inside the quotation marks
    ends the sentence."""
    if not context.spell:
        return text
    known = {part.casefold() for one in said for part in clauses(one, context)}
    found: list[str] = []
    for line in text:
        parts = re.split(r'(?<=\.") ', line)
        if len(parts) > 1 and all(part.casefold() in known for part in parts):
            found.extend(parts)
        else:
            found.append(line)
    return tuple(found)


# Abilities of an instant or sorcery that work from a zone other than the stack.
FROM_ELSEWHERE: tuple[str, ...] = (
    "Ability::cast_self_from(Zone::Graveyard)",
    "Ability::triggered(&const { Trigger::put_into_graveyard(",
    "Ability::triggered(&Trigger::put_into_graveyard(",
)


def beside_spell(expression: str) -> bool:
    """Whether an instant or sorcery has `expression` beside its spell ability
    (CR 113.6)."""
    return expression.startswith(FROM_ELSEWHERE) or b14_words.beside_spell(expression)


TRIGGER_LISTS.add(dies_or_exiled)
TRIGGER_LISTS.add(play_or_cast)
TRIGGERS.register("BecomeMonstrous", becomes_monstrous)

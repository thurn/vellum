"""A color, type or name chosen as an ability resolves, which later instructions read.

Phase marks such a `Choose` with `persist`. Two shapes are read:

- "gains protection from the color of your choice": the modification asks for the color
  itself (`Protection::ChosenColor`), so the `Choose` link adds no instruction.
- "Choose a creature type. ..." and the like: `choose_value`, which the `Chosen` filters of
  the later links read back (CR 607.2d).
"""

from __future__ import annotations

import json

from ..build import Build, Target
from ..node import Node, Unsupported, items, tag
from ..registry import EFFECTS, FOLDS, PROPERTIES, SEARCH_FILTERS, TARGETS, Reader
from ..target_counts import TargetCounts
from ..targets import filter_of
from . import b2_chosen

# Phase's `choice_type` and what a later link that reads the choice holds.
READ_BACK: dict[str, str] = {
    "Color": '"IsChosenColor"',
    "CreatureType": '"IsChosenCreatureType"',
    "CardType": '"IsChosenCardType"',
    "CardName": '"HasChosenName"',
}
PROTECTION = '{"Protection": "ChosenColor"}'
NOT_CHOSEN_TYPE: dict[str, object] = {
    "type": "Not",
    "filter": {
        "type": "Typed",
        "type_filters": [],
        "controller": None,
        "properties": [{"type": "IsChosenCreatureType"}],
    },
}
PARITY = '{"type": "LastNamedChoice"}'
# Every way Phase says that a link reads an earlier choice.
CHOSEN = ("Chosen", "LastChosen")


def refused(why: str) -> Unsupported:
    return Unsupported(f"effect.persist: {why}", "effect.persist")


def protection_of_chosen_color(chain: list[Node], build: Build) -> str | None:
    """ "[Creature] gains protection from the color of your choice"."""
    head = chain[0].fields.get("effect")
    if not isinstance(head, dict) or head != {
        "type": "Choose",
        "choice_type": "Color",
        "persist": True,
    }:
        return None
    link = chain[1].fields
    text = json.dumps(link)
    if tag(link.get("effect")) != "GenericEffect" or text.count(PROTECTION) != 1:
        return None
    if sum(text.count(word) for word in CHOSEN) != 1:
        return None
    if link.get("condition") is not None or link.get("optional"):
        return None
    # Imported here: `compose` imports the registries that this module fills.
    from ..compose import ability

    effects = ability(dict(link), build, parent=True).effects
    if len(effects) == 1:
        return effects[0]
    return f"sequence(&[{', '.join(effects)}])"


def choose(code: Node, build: Build) -> str:
    """A persisted choice that a later link reads through a filter, or "odd or even"."""
    if code.fields.get("choice_type") == "OddOrEven":
        code.take("choice_type")
        code.expect("persist", False)
        if PARITY not in json.dumps(build.chain_after):
            raise refused("no later link reads the parity")
        return "choose_value(you(), ChosenKind::Parity)"
    if code.fields.get("persist") is not True:
        return PREVIOUS(code, build)
    kind = b2_chosen.chosen_kind(code)
    code.take("persist")
    later = json.dumps(build.chain_after)
    chosen = kind.removeprefix("ChosenKind::")
    read_back = READ_BACK.get(chosen)
    if read_back is None or read_back not in later:
        raise refused(f"no later link reads the {chosen}")
    if sum(later.count(word) for word in CHOSEN) != later.count(read_back):
        raise refused("a later link reads the choice in another way")
    return f"choose_value(you(), {kind})"


def chosen_name(node: Node, build: Build) -> str:
    """The cards with the chosen name, as a whole search or reveal filter."""
    node.take("type")
    node.finish()
    return "Filter::Chosen(ChosenKind::CardName)"


def chosen_parity(node: Node, build: Build) -> str:
    """ "With mana value of the chosen quality": odd or even."""
    node.expect("parity", {"type": "LastNamedChoice"}, required=True)
    return "Filter::Chosen(ChosenKind::Parity)"


def not_of_chosen_type(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    """ "All creatures that aren't of the chosen type": `And` of the permanents' type and
    the `Not` of the chosen creature type. It names a set, so it is never a target."""
    members = items(node.take("filters"))
    if up_to or len(members) != 2 or members[1] != NOT_CHOSEN_TYPE:
        raise Unsupported("target: unsupported And", "target:And")
    typed = Node(members[0], "target")
    typed.expect("type", "Typed", required=True)
    filters = filter_of(typed, build)
    typed.finish()
    excluded = "Filter::Not(&Filter::Chosen(ChosenKind::CreatureType))"
    return Target(objects=f"permanents(Filter::All(&[{filters}, {excluded}]))")


PREVIOUS: Reader = EFFECTS.readers["Choose"]
# A registry holds one reader per tag, so this module wraps `b2_chosen`'s and replaces it.
EFFECTS.readers["Choose"] = choose
FOLDS.add(protection_of_chosen_color)
SEARCH_FILTERS.register("HasChosenName", chosen_name)
TARGETS.register("And", not_of_chosen_type)
PROPERTIES.register("ManaValueParity", chosen_parity)

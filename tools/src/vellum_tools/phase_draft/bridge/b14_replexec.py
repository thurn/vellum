"""What a replacement effect does instead, for the shapes b13_replexec refuses: "This land
enters tapped with two depletion counters on it", "If you would draw a card, draw two cards
instead", "Prevent all combat damage that would be dealt to and dealt by enchanted
creature", and prevention of damage to "other" permanents.

A rewrite that no `Rewrite` variant says is refused with a node kind that names its
effect. Each reader wraps the one registered before it for its event.
"""

from __future__ import annotations

import re
from typing import cast

from ..amounts import condition
from ..build import Ability, Build
from ..compose import ability
from ..node import Json, Node, Unsupported, node_kind, number
from ..registry import REPLACEMENTS
from .b13_replcond import (
    TAP_SELF,
    body,
    counter_variant,
    effect_type,
    filtered,
    said,
)

# Imported for their registrations, whose readers this module wraps.
from . import b13_replexec as _previous, b14_replcond as _conditions  # noqa: F401
from .b14_replcond import ANOTHER, properties, without

TAPPED_WITH: re.Pattern[str] = re.compile(r" enters tapped (?:and )?with ")
ENCHANTED: re.Pattern[str] = re.compile(
    r"Prevent all (?P<combat>combat )?damage that would be dealt "
    r"(?P<to>to and dealt )?by enchanted creature\."
)
OTHERS: re.Pattern[str] = re.compile(
    r"Prevent all (?:combat |noncombat )?damage that would be dealt to other [^,.]+\."
)
COMBAT: dict[object, str] = {
    None: "None",
    "CombatOnly": "Some(true)",
    "NoncombatOnly": "Some(false)",
}
HOST: Json = {"type": "AttachedTo"}
ALL_PREVENTED: Json = {"Prevention": {"amount": "All"}}
LIBRARY_EMPTY: Json = {
    "type": "OnlyIfQuantity",
    "lhs": {
        "type": "Ref",
        "qty": {
            "type": "ZoneCardCount",
            "zone": "Library",
            "card_types": [],
            "scope": "Controller",
        },
    },
    "comparator": "EQ",
    "rhs": {"type": "Fixed", "value": 0},
}
HAND_EMPTY: Json = {
    "type": "OnlyIfQuantity",
    "lhs": {
        "type": "Ref",
        "qty": {"type": "HandSize"},
    },
    "comparator": "EQ",
    "rhs": {"type": "Fixed", "value": 0},
}
DRAW = "If you would draw a card"
EXCEPT_FIRST = " except the first one you draw in each of your draw steps"


def reject(what: str, why: str) -> Unsupported:
    return Unsupported(f"{what}: {why}", what)


def tapped_with_counters(node: Node, build: Build) -> Ability:
    """Two replacements in one paragraph: enters tapped, and enters with counters."""
    node.expect("mode", {"type": "Mandatory"})
    node.expect("valid_card", {"type": "SelfRef"})
    node.expect("condition", None)
    node.expect("destination_zone", "Battlefield")
    text = said(node, build)
    if not TAPPED_WITH.search(text):
        raise reject("replacement.description", "not 'enters tapped with'")
    execute = dict(cast(Json, node.take("execute")))
    link = execute.pop("sub_ability", None)
    if body({**execute, "sub_ability": None}).fields != TAP_SELF:
        raise reject("replacement.execute.effect", "not only 'enters tapped'")
    code = body(link)
    code.expect("type", "PutCounter", required=True)
    code.expect("target", {"type": "SelfRef"}, required=True)
    kind = counter_variant(code.take("counter_type"))
    count = Node(code.take("count"), "replacement.execute.effect.count")
    count.expect("type", "Fixed", required=True)
    n = number(count.take("value"), 1, 255)
    count.finish()
    code.finish()
    build.description = ""
    build.following.append(
        "Ability::replacing(&Replacement::enters_with_counters("
        f"{kind}, &Amount::Fixed({n}))).in_paragraph_before()"
    )
    return Ability("Ability::replacing(&Replacement::ENTERS_TAPPED)")


def drawn(node: Node, build: Build) -> Ability:
    """ "If you would draw a card, [do something] instead" (CR 614.1a, CR 121.6)."""
    node.expect("mode", {"type": "Mandatory"})
    node.expect("draw_scope", "IndividualDraw", required=True)
    node.expect("valid_card", None)
    text = said(node, build)
    test = node.take("condition")
    execute = node.take("execute")
    if not text.startswith(DRAW) or execute is None:
        raise reject("replacement:Draw", "not 'if you would draw a card ... instead'")
    builder = "Ability::replacing(&Replacement::draws(Players::You))"
    only_if = ""
    if test == {"type": "ExceptFirstDrawInDrawStep"}:
        if not text.startswith(DRAW + EXCEPT_FIRST):
            raise reject("replacement.description", "not 'except the first one'")
        builder = (
            "Ability::replacing(&Replacement::draws_except_first_in_draw_step("
            "Players::You))"
        )
    elif test in (LIBRARY_EMPTY, HAND_EMPTY):
        words = "library has no cards" if test == LIBRARY_EMPTY else "no cards in hand"
        if words not in text:
            raise reject("replacement.description", "not the condition's words")
        quantity = {k: v for k, v in test.items() if k != "type"}
        only_if = condition({"type": "QuantityComparison", **quantity}, build)
    elif test is not None:
        raise Unsupported(
            "replacement.condition: of a draw",
            node_kind("replacement.condition", cast(Json, test).get("type")),
        )
    elif not text.startswith(DRAW + ", "):
        raise reject("replacement.description", "a condition the node leaves out")
    build.description = ""
    instead = ability(execute, build)
    if instead.targets or not instead.effects:
        raise reject("replacement.execute", "not an effect without targets")
    build.description = ""
    if only_if:
        builder += f".only_if(&{only_if})"
    return Ability(builder, instead.effects)


def prevented(node: Node, text: str) -> str:
    """Checks that the node prevents all damage, and gives its `combat` field."""
    node.expect("mode", {"type": "Mandatory"})
    for key in ("condition", "execute", "damage_modification", "redirect_target"):
        node.expect(key, None)
    node.expect("damage_target_filter", None)
    node.expect("shield_kind", ALL_PREVENTED, required=True)
    scope = node.take("combat_scope")
    if scope not in COMBAT:
        raise reject("replacement.combat_scope", f"{scope!r}")
    if (" combat damage " in text) != (scope == "CombatOnly"):
        raise reject("replacement.combat_scope", "the text says otherwise")
    return COMBAT[scope]


def damage_ability(match: str, combat: str, build: Build) -> str:
    build.description = ""
    build.uses.add("use vellum_card::Replaced;")
    return (
        "Ability::replacing(&Replacement { replaces: Replaced::Damage(&DamageMatch { "
        f"{match}, combat: {combat}, ..DamageMatch::ANY }}), "
        "rewrite: Rewrite::PreventAll })"
    )


def enchanted(node: Node, build: Build) -> Ability:
    """Prevention of the damage dealt by the enchanted creature, and with "to and dealt
    by" of the damage dealt to it. Phase writes the latter as two nodes with the same
    text, and the one of the damage dealt to it reads both."""
    text: str = said(node, build)
    match = ENCHANTED.fullmatch(text)
    assert match is not None
    combat = prevented(node, text)
    by = "source: Filter::OneOf(&Objects::AttachedTo)"
    if not match["to"]:
        node.expect("valid_card", None)
        node.expect("damage_source_filter", HOST, required=True)
        return Ability(damage_ability(by, combat, build))
    node.expect("valid_card", HOST, required=True)
    node.expect("damage_source_filter", None)
    to = damage_ability(
        "to: Some(Recipients::Permanents(Objects::AttachedTo))", combat, build
    )
    second = damage_ability(by, combat, build) + ".in_paragraph_before()"
    build.following.append(second)

    def twin(field: str, raw: Json) -> bool:
        return (
            field == "replacements"
            and raw.get("event") == "DamageDone"
            and raw.get("description") == text
            and raw.get("damage_source_filter") == HOST
            and raw.get("valid_card") is None
            and raw.get("shield_kind") == ALL_PREVENTED
        )

    build.optional_drops.append(twin)
    return Ability(to)


def others_prevented(node: Node, build: Build) -> Ability:
    """ "Prevent all noncombat damage that would be dealt to other creatures you
    control"."""
    text = said(node, build)
    if not OTHERS.fullmatch(text):
        raise reject("replacement.description", "not 'dealt to other ...'")
    combat = prevented(node, text)
    node.expect("damage_source_filter", None)
    subject = node.take("valid_card")
    objects = filtered(without(subject, ANOTHER), build, other=False)
    to = f"to: Some(Recipients::Permanents(Objects::Other(&permanents({objects}))))"
    return Ability(damage_ability(to, combat, build))


def named(previous: object, node: Node, build: Build) -> Ability:
    """Runs `previous`, naming the rewrite in the node kind of a refused one."""
    kind = effect_type(node)
    try:
        return previous(node, build)  # type: ignore[operator]
    except Unsupported as error:
        bare = ("replacement.execute", "replacement.execute.effect")
        if error.node_kind in bare and isinstance(kind, str):
            raise Unsupported(
                str(error), node_kind("replacement.execute.effect", kind)
            ) from error
        raise


def moved(previous: object) -> object:
    def read(node: Node, build: Build) -> Ability:
        execute = node.fields.get("execute")
        if (
            effect_type(node) == "Tap"
            and isinstance(execute, dict)
            and cast(Json, execute).get("sub_ability") is not None
            and node.fields.get("condition") is None
        ):
            return tapped_with_counters(node, build)
        return named(previous, node, build)

    return read


def damage(previous: object) -> object:
    def read(node: Node, build: Build) -> Ability:
        text = node.fields.get("description")
        if node.fields.get("shield_kind") is not None and isinstance(text, str):
            if ENCHANTED.fullmatch(text):
                return enchanted(node, build)
            if ANOTHER in properties(node.fields.get("valid_card")):
                return others_prevented(node, build)
        return named(previous, node, build)

    return read


REPLACEMENTS.readers["Moved"] = moved(REPLACEMENTS.readers["Moved"])  # type: ignore[assignment]
REPLACEMENTS.readers["DamageDone"] = damage(REPLACEMENTS.readers["DamageDone"])  # type: ignore[assignment]
REPLACEMENTS.register("Draw", drawn)

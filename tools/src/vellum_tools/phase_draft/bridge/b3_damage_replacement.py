"""Damage-changing replacements: Phase's `DamageDone` replacement with a
`damage_modification` as `Replaced::Damage` of a `DamageMatch`, through
`Replacement::multiplies_damage` (any source, Furnace of Rath), `damage_times` (Fiery
Emancipation's "triple") and `damage_plus` (Torbran, Thane of Red Fell's "that much damage
plus 2").

Phase folds clauses it has no field for into the same node: Fire Servant's "a red instant
or sorcery spell you control" is a `damage_source_filter` of "you control" alone, and
Gratuitous Violence's "a creature you control" the same. So the reader builds the sentence
Vellum's renderer says for what it read, and accepts the node only when its `description`,
which is Oracle text, is exactly that sentence (`DamageDone:description`). The prevention
shapes, with no `damage_modification`, are left to the prevention reader
(`DamageDone:no-modification`), and "minus N" and the other modifications are refused
(`damage_modification:<Tag>`).

It also reads a target filter's `HasColor` property as `Filter::Colors`.
"""

from __future__ import annotations

from ..build import Ability, Build
from ..node import Node, Unsupported, node_kind
from ..registry import PROPERTIES, REPLACEMENTS
from ..targets import COLORS, filter_of

# Phase's `damage_target_filter`: the `to` of the match and how Oracle text names it.
RECIPIENTS: dict[str | None, tuple[str, str]] = {
    None: ("None", "a permanent or player"),
    "OpponentOnly": ("Some(Recipients::Players(Players::EachOpponent))", "an opponent"),
    "OpponentOrTheirPermanents": (
        "Some(Recipients::Both(Players::EachOpponent, Objects::All { zone: Zone::Battlefield, "
        "filter: Filter::Whose(&Players::EachOpponent) }))",
        "an opponent or a permanent an opponent controls",
    ),
}

# Phase's `combat_scope`: the `combat` of the match and the damage Oracle text names.
SCOPES: dict[str | None, tuple[str, str]] = {
    None: ("None", "damage"),
    "CombatOnly": ("Some(true)", "combat damage"),
    "NoncombatOnly": ("Some(false)", "noncombat damage"),
}

# Oracle text's word for each multiplier.
TIMES: dict[str, tuple[int, str]] = {"Double": (2, "double"), "Triple": (3, "triple")}


def has_color(node: Node, build: Build) -> str:
    color = node.take("color")
    if not isinstance(color, str) or color not in COLORS or color == "Colorless":
        raise Unsupported(f"target property.color: unsupported value {color!r}")
    return f"Filter::Colors(Colors::{color.upper()})"


def source(value: object, build: Build) -> tuple[str, str]:
    """The source filter of the match and how Oracle text names the source: "a source", "a
    source you control" or "a red source you control"."""
    if value is None:
        return "Filter::Any", "a source"
    node = Node(value, "damage_source_filter")
    node.expect("type", "Typed", required=True)
    properties = node.fields.get("properties") or []
    if not isinstance(properties, list):
        raise Unsupported(
            "damage_source_filter: unsupported source", "DamageDone:source"
        )
    colors = [
        p.get("color")
        for p in properties
        if isinstance(p, dict) and p.get("type") == "HasColor"
    ]
    if (
        node.fields.get("type_filters") != []
        or node.fields.get("controller") != "You"
        or len(colors) != len(properties)
        or len(colors) > 1
    ):
        raise Unsupported(
            "damage_source_filter: unsupported source", "DamageDone:source"
        )
    expression = filter_of(node, build)
    node.finish()
    color = f"{str(colors[0]).lower()} " if colors else ""
    return expression, f"a {color}source you control"


def damage_done(node: Node, build: Build) -> Ability:
    """A `DamageDone` replacement that adds to or multiplies damage."""
    node.expect("mode", {"type": "Mandatory"})
    for key in ("execute", "valid_card", "condition", "redirect_target", "shield_kind"):
        node.expect(key, None)
    modification = node.take("damage_modification")
    if modification is None:
        raise Unsupported(
            "DamageDone: no damage_modification", "DamageDone:no-modification"
        )
    change = Node(modification, "damage_modification")
    kind = change.take("type")
    to_value = node.take("damage_target_filter")
    if not isinstance(to_value, (str, type(None))) or to_value not in RECIPIENTS:
        raise Unsupported(
            f"damage_target_filter: unsupported {to_value!r}",
            node_kind("damage_target_filter", to_value),
        )
    scope = node.take("combat_scope")
    if not isinstance(scope, (str, type(None))) or scope not in SCOPES:
        raise Unsupported(
            f"combat_scope: unsupported {scope!r}", node_kind("combat_scope", scope)
        )
    source_expression, source_words = source(node.take("damage_source_filter"), build)
    to, to_words = RECIPIENTS[to_value]
    combat, damage_words = SCOPES[scope]
    if kind == "Plus":
        n = change.take("value")
        if not isinstance(n, int) or isinstance(n, bool) or not 0 < n < 256:
            raise Unsupported(f"damage_modification.value: unsupported {n!r}")
        dealt = f"that much damage plus {n}"
    elif isinstance(kind, str) and kind in TIMES:
        n, word = TIMES[kind]
        dealt = f"{word} that damage"
    else:
        raise Unsupported(
            f"damage_modification.type: unsupported {kind!r}",
            node_kind("damage_modification", kind),
        )
    change.finish()
    that = " to that permanent or player" if to_value is None else ""
    said = (
        f"If {source_words} would deal {damage_words} to {to_words}, it deals {dealt}{that} "
        "instead."
    )
    if node.take("description") != said:
        raise Unsupported(
            "DamageDone.description: the text says more than the node",
            "DamageDone:description",
        )
    if (source_expression, to, combat) == ("Filter::Any", "None", "None"):
        if kind != "Plus":
            return Ability(f"Ability::replacing(&Replacement::multiplies_damage({n}))")
        matching = "DamageMatch::ANY"
    else:
        matching = (
            f"DamageMatch {{ source: {source_expression}, to: {to}, combat: {combat} }}"
        )
    phrase = "damage_plus" if kind == "Plus" else "damage_times"
    return Ability(f"Ability::replacing(&{phrase}(&{matching}, {n}))")


REPLACEMENTS.register("DamageDone", damage_done)
PROPERTIES.register("HasColor", has_color)

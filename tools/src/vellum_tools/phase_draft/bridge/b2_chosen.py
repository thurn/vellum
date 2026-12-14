"""Chosen values: the Phase `Choose` effect, as an as-enters choice or a resolution choice,
and the target properties that read the value back ("creatures you control of the chosen
color").

Phase's `Choose` node has a `choice_type` and a `persist` flag. With `persist: true`
inside an as-enters replacement it is Vellum's `Replacement::choose_as_enters`. With
`persist: false` it is `Effect::ChooseValue` in a resolution. Phase drops "the chosen
player" from the clauses that refer to it (Stuffy Doll's damage target is a
`ParentTarget`), so no player-reference reader is registered here.
"""

from __future__ import annotations

import weakref

from ..build import Ability, Build
from ..node import Node, Unsupported, fixed, node_kind
from ..registry import (
    EFFECTS,
    MODIFICATIONS,
    PRODUCED,
    PROPERTIES,
    REPLACEMENTS,
    STATIC_MODES,
    AbilityReader,
)
from . import b3_define_pt as _b3_define_pt

# The `ChosenKind::...` expression recorded by a card's as-enters `Choose` replacement,
# keyed by `id(build)` (cleared when `build` is collected) so
# `MODIFICATIONS["AddChosenSubtype"]` reads the kind from the card's own choice rather
# than Phase's `kind` field (which writes `BasicLandType` even for creature types).
_CHOSEN_KIND: dict[int, str] = {}

# Fixed P/T modifications that Phase emits when it drops a "for each" scaling clause
# (such as Nyxathid's "-1/-1 for each card in the chosen player's hand").
_FIXED_PT: frozenset[str] = frozenset(
    {"AddPower", "AddToughness", "SetPower", "SetToughness"}
)

# Phase's `choice_type` and the `ChosenKind` Vellum names it with. `LandType`, which
# Phase writes for "choose a land type", is not a basic land type and is left out.
KINDS: dict[str, str] = {
    name: f"ChosenKind::{name}"
    for name in (
        "Color",
        "CreatureType",
        "CardName",
        "Player",
        "Opponent",
        "BasicLandType",
        "CardType",
    )
}


def chosen_kind(code: Node) -> str:
    """The `ChosenKind` of a `Choose` node, which is `Unsupported` for any other
    `choice_type`, including the labeled and numeric ones."""
    choice_type = code.take("choice_type")
    if not isinstance(choice_type, str) or choice_type not in KINDS:
        raise Unsupported(
            f"effect:Choose.choice_type: unsupported value {choice_type!r}",
            "effect:Choose.choice_type",
        )
    return KINDS[choice_type]


def choose(code: Node, build: Build) -> str:
    """A choice made while an ability resolves (CR 608.2d): the controller chooses."""
    kind = chosen_kind(code)
    # A persistent choice is made as the permanent enters, which only a replacement reads.
    code.expect("persist", False, required=True)
    return f"choose_value(you(), {kind})"


def moved(previous: object) -> object:
    """The reader of a `Moved` replacement: an as-enters choice here, and every other
    `Moved` replacement (as it enters tapped) by the reader that was registered first.
    """

    def read(node: Node, build: Build) -> Ability:
        execute = node.fields.get("execute")
        effect = execute.get("effect") if isinstance(execute, dict) else None
        if not isinstance(effect, dict) or effect.get("type") != "Choose":
            return previous(node, build)  # type: ignore[operator]
        node.expect("mode", {"type": "Mandatory"})
        node.expect("valid_card", {"type": "SelfRef"})
        node.expect("condition", None)
        node.take("description")
        body = Node(node.take("execute"), "replacement.execute")
        body.expect("kind", "Spell")
        for key in (
            "cost",
            "sub_ability",
            "duration",
            "description",
            "target_prompt",
            "condition",
        ):
            body.expect(key, None)
        for key in (
            "sorcery_speed",
            "optional_targeting",
            "optional",
            "forward_result",
        ):
            body.expect(key, False)
        code = Node(body.take("effect"), "replacement.execute.effect")
        code.expect("type", "Choose", required=True)
        kind = chosen_kind(code)
        code.expect("persist", True, required=True)
        code.finish()
        body.finish()
        key = id(build)
        _CHOSEN_KIND[key] = kind
        weakref.finalize(build, _CHOSEN_KIND.pop, key, "")
        return Ability(f"Ability::replacing(&Replacement::choose_as_enters({kind}))")

    return read


EFFECTS.register("Choose", choose)
# `compose` registered the `Moved` reader for entering tapped, and a registry holds one
# reader per tag, so this module wraps that reader and replaces it.
REPLACEMENTS.readers["Moved"] = moved(REPLACEMENTS.readers["Moved"])  # type: ignore[assignment]


def chosen_property(kind: str) -> object:
    """The reader of a target property that asks for the chosen value of `kind`: Heraldic
    Banner's "Creatures you control of the chosen color" is `Filter::Chosen(ChosenKind::Color)`
    beside the creature and controller filters. The property has no field but its type.
    """

    def read(node: Node, build: Build) -> str:
        return f"Filter::Chosen(ChosenKind::{kind})"

    return read


for _key, _kind in (
    ("IsChosenCreatureType", "CreatureType"),
    ("IsChosenColor", "Color"),
    ("IsChosenCardType", "CardType"),
):
    PROPERTIES.register(_key, chosen_property(_kind))  # type: ignore[arg-type]


def chosen_color_mana(node: Node, build: Build, payment: str) -> str:
    """`{T}: Add one mana of the chosen color.` (Heraldic Banner, Coldsteel Heart)."""
    if fixed(node.take("count")) != 1:
        raise Unsupported(
            "mana produced.count: expected Fixed 1 for ChosenColor",
            node_kind("mana_produced", "ChosenColor"),
        )
    return f"Ability::mana_of({payment}, &[Term::chosen_color()])"


def add_chosen_color(node: Node, build: Build) -> str:
    """`Modification::Chosen { kind: ChosenKind::Color, set }` from the ability's wording.

    Phase also writes `AddChosenColor` for resolution choices ("the color of your choice"),
    which are refused here because `Modification::Chosen` reads a permanent's memo.
    """
    desc = build.description.lower()
    if (
        "in addition to its other colors" in desc
        or "in addition to their other colors" in desc
    ):
        return "Modification::Chosen { kind: ChosenKind::Color, set: false }"
    if (
        "is the chosen color" in desc or "are the chosen color" in desc
    ) and "in addition to" not in desc:
        return "Modification::Chosen { kind: ChosenKind::Color, set: true }"
    raise Unsupported(
        f"modification:AddChosenColor: unsupported phrasing {build.description!r}",
        "modification:AddChosenColor",
    )


def add_chosen_subtype(node: Node, build: Build) -> str:
    """`Modification::Chosen { kind, set }` for a chosen creature type or basic land type.

    Phase writes `kind: "BasicLandType"` even for creature types (Adaptive Automaton,
    Metallic Mimic), so the kind comes from the card's own as-enters `Choose` replacement.
    """
    node.take("kind")
    kind = _CHOSEN_KIND.get(id(build))
    if kind not in ("ChosenKind::CreatureType", "ChosenKind::BasicLandType"):
        raise Unsupported(
            "modification:AddChosenSubtype: card has no as-enters subtype Choose",
            "modification:AddChosenSubtype",
        )
    desc = build.description.lower()
    if (
        "is the chosen type in addition to its other types" in desc
        or "are the chosen type in addition to their other types" in desc
    ):
        return f"Modification::Chosen {{ kind: {kind}, set: false }}"
    if (
        "enchanted land is the chosen type" in desc or "is the chosen type." in desc
    ) and "in addition to" not in desc:
        if kind != "ChosenKind::BasicLandType":
            raise Unsupported(
                f"modification:AddChosenSubtype: set: true unsupported for {kind}",
                "modification:AddChosenSubtype",
            )
        return f"Modification::Chosen {{ kind: {kind}, set: true }}"
    raise Unsupported(
        f"modification:AddChosenSubtype: unsupported phrasing {build.description!r}",
        "modification:AddChosenSubtype",
    )


def reject_for_each_dropped(previous: AbilityReader) -> AbilityReader:
    """Rejects a `Continuous` static ability whose description contains 'for each' when
    Phase emitted only fixed P/T numbers (Nyxathid)."""

    def read(node: Node, build: Build) -> Ability:
        values = node.fields.get("modifications")
        if (
            "for each" in build.description.lower()
            and isinstance(values, list)
            and values
            and all(
                isinstance(v, dict)
                and v.get("type") in _FIXED_PT
                and isinstance(v.get("value"), int)
                for v in values
            )
        ):
            raise Unsupported(
                "static.modifications: Phase dropped 'for each' scaling",
                "modifications:for-each-dropped",
            )
        return previous(node, build)

    return read


PRODUCED.register("ChosenColor", chosen_color_mana)
MODIFICATIONS.register("AddChosenColor", add_chosen_color)
MODIFICATIONS.register("AddChosenSubtype", add_chosen_subtype)
# `b3_define_pt` registered `Continuous` above; wrap it to reject dropped "for each" statics.
assert _b3_define_pt is not None
STATIC_MODES.readers["Continuous"] = reject_for_each_dropped(
    STATIC_MODES.readers["Continuous"]
)

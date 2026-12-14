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

from ..build import Ability, Build
from ..node import Node, Unsupported
from ..registry import EFFECTS, PROPERTIES, REPLACEMENTS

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

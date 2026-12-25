"""The readers of Phase's `Fight` and `Transform` effects (`bridge/b8_fight_transform.py`),
fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools.phase_draft import Build, Unsupported, triggers
from vellum_tools.phase_draft.build import Ability
from vellum_tools.phase_draft.compose import ability

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b8-fight-transform.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())
Json = dict[str, object]


def build(card: str) -> Build:
    made = Build()
    made.oracle_lines = str(CARDS[card]["oracle_text"]).split("\n")
    return made


def spell(card: str) -> Json:
    nodes = cast(list[Json], CARDS[card]["abilities"])
    return copy.deepcopy(nodes[0])


def trigger(card: str) -> Json:
    nodes = cast(list[Json], CARDS[card]["triggers"])
    return copy.deepcopy(nodes[0])


def effect_of(node: Json) -> Json:
    """The first effect node of a spell or of a trigger's execute."""
    holder = cast(Json, node.get("execute", node))
    while "effect" not in holder:
        holder = cast(Json, holder["sub_ability"])
    return cast(Json, holder["effect"])


def read_spell(node: Json, card: str) -> Ability:
    return ability(node, build(card))


def read_trigger(node: Json, card: str) -> Ability:
    (drafted,) = triggers.abilities(node, build(card))
    return drafted


def kind_of(node: Json, card: str, *, triggered: bool) -> str:
    with pytest.raises(Unsupported) as raised:
        if triggered:
            read_trigger(node, card)
        else:
            read_spell(node, card)
    return raised.value.node_kind


def test_two_targets_of_a_spell_are_distinct() -> None:
    drafted = read_spell(spell("pit fight"), "pit fight")
    assert drafted.effects == ("fight(target(), nth_target(1))",)
    assert drafted.targets[1] == "TargetSpec::creature().distinct()"


def test_blood_feud_has_two_distinct_creature_targets() -> None:
    drafted = read_spell(spell("blood feud"), "blood feud")
    assert drafted.effects == ("fight(target(), nth_target(1))",)
    assert drafted.targets == (
        "TargetSpec::creature()",
        "TargetSpec::creature().distinct()",
    )


def test_this_creature_fights_another_target_creature() -> None:
    drafted = read_trigger(trigger("atzocan archer"), "atzocan archer")
    assert "fight(this(), target())" in drafted.expression()
    assert "Filter::Types(Types::CREATURE)).other()" in drafted.expression()


def test_this_creature_fights_a_creature_you_dont_control() -> None:
    drafted = read_trigger(trigger("affectionate indrik"), "affectionate indrik")
    assert "fight(this(), target())" in drafted.expression()


def test_enchanted_creature_fights_a_target() -> None:
    drafted = read_trigger(trigger("cartouche of strength"), "cartouche of strength")
    assert "fight(Objects::AttachedTo, target())" in drafted.expression()


def test_the_triggering_creature_dropped_by_phase_is_rejected() -> None:
    node = trigger("gruul ragebeast")
    assert kind_of(node, "gruul ragebeast", triggered=True) == "effect:Fight.subject"


def test_a_missing_controller_is_rejected() -> None:
    node = spell("pit fight")
    subject = cast(Json, effect_of(node)["subject"])
    subject["controller"] = None
    assert kind_of(node, "pit fight", triggered=False) == "effect:Fight.subject"


def test_a_spell_cannot_fight_itself() -> None:
    node = spell("pit fight")
    effect_of(node)["subject"] = {"type": "SelfRef"}
    assert kind_of(node, "pit fight", triggered=False) == "effect:Fight.subject"


def test_a_parent_target_beside_no_earlier_target_is_rejected() -> None:
    node = spell("blood feud")
    effect_of(node)["target"] = {"type": "ParentTarget"}
    assert kind_of(node, "blood feud", triggered=False).startswith(
        "target:ParentTarget"
    )


def test_a_second_target_whose_controller_was_dropped_is_rejected() -> None:
    # This parse of Hunt the Weak lost "you don't control" from the second creature.
    node = spell("hunt the weak")
    assert kind_of(node, "hunt the weak", triggered=False) == "effect:Fight.subject"


def test_a_transform_double_faced_card_transforms_itself() -> None:
    node = trigger("aberrant researcher")
    effect = effect_of(cast(Json, node["execute"]["sub_ability"]))  # type: ignore[index]
    assert effect == {"type": "Transform", "target": {"type": "SelfRef"}}
    drafted = read_trigger(node, "aberrant researcher")
    assert "transform(this())" in drafted.expression()


def test_a_transform_of_the_parent_target_is_rejected() -> None:
    node = trigger("avacynian missionaries")
    kind = kind_of(node, "avacynian missionaries", triggered=True)
    assert kind == "effect:Transform.target"


def test_a_transform_of_a_token_is_rejected() -> None:
    node = trigger("avacynian missionaries")
    effect_of(node)["target"] = {
        "type": "Typed",
        "type_filters": [{"Subtype": "Incubator"}],
        "controller": None,
        "properties": [],
    }
    assert kind_of(node, "avacynian missionaries", triggered=True) == (
        "effect:Transform.target"
    )

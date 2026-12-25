"""The damage triggers and damage sources of `bridge/b14_damagetrig.py`, fed Phase's own
JSON for each card.
"""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-damagetrig.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], False)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    return draft.phase_candidates(copy.deepcopy(entry), oracle, context, set())


def refusals(entry: Json) -> list[str]:
    return [clause.node_kind or clause.reason for clause in candidates(entry).rejected]


def drafted(entry: Json) -> list[str]:
    """Each ability's expression: its builder, its targets and its effects."""
    lines: list[str] = []
    for found in candidates(entry).abilities:
        parts = [found.ability.builder]
        parts.extend(found.ability.targets)
        parts.extend(found.ability.effects)
        lines.append(" ".join(parts))
    return lines


@pytest.mark.parametrize(
    ("card", "expression"),
    (
        (
            "no mercy",
            "Ability::triggered(&Trigger::deals_damage_to(Subject::A(Filter::Types(Types::CREATURE)), Players::You, false)) destroy(that_card())",
        ),
        (
            "backfire",
            "Ability::triggered(&Trigger::deals_damage_to(Subject::AttachedTo, Players::You, false)) Effect::DealDamage { to: Recipients::Players(controller_of(that_card())), amount: Amount::Carried }",
        ),
        (
            "noble purpose",
            "Ability::triggered(&Trigger::deals_in_all(Subject::A(Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)])), Dealing::Combat)) Effect::GainLife { player: you(), amount: Amount::Carried }",
        ),
        (
            "dinosaur hunter",
            "Ability::triggered(&Trigger::deals_damage(Subject::This, Dealing::Any, DealtTo::Permanent(&const { Filter::Subtype(Subtype::Dinosaur) }))) destroy(that_card())",
        ),
        (
            "satyr firedancer",
            "Ability::triggered(&Trigger::deals_damage(Subject::A(Filter::AnyOf(&[Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]), Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)])])), Dealing::Any, DealtTo::Player).whose(Players::EachOpponent)) TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).that_player_controls() Effect::DealDamage { to: Recipients::Permanents(target()), amount: Amount::Carried }",
        ),
        (
            "gratuitous violence",
            "Ability::replacing(&damage_times(&const { DamageMatch { source: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]), to: None, combat: None } }, 2))",
        ),
        (
            "brash taunter",
            "Ability::triggered(&Trigger::IS_DEALT_DAMAGE) TargetSpec::opponent() Effect::DealDamage { to: Recipients::Players(target_player()), amount: Amount::Carried }",
        ),
    ),
)
def test_the_readers_say_the_vocabulary(card: str, expression: str) -> None:
    assert refusals(CARDS[card]) == []
    assert expression in drafted(CARDS[card])


def test_a_neighbouring_shape_is_refused() -> None:
    entry = copy.deepcopy(CARDS["dinosaur hunter"])
    node: Json = entry
    for key in ["triggers", 0, "valid_target"]:
        node = (
            cast(Json, node[key])
            if isinstance(key, str)
            else cast(list[Json], node)[key]
        )
    node["type"] = "NoSuchKind"
    assert refusals(entry) != []
    assert not any("deals_damage" in line for line in drafted(entry))

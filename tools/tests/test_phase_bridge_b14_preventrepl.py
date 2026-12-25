"""The shields, riders and damage changes of `bridge/b14_preventrepl.py`, fed Phase's own
JSON for each card.
"""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-preventrepl.json"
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
            "argivian blacksmith",
            "Ability::activated(Cost::TAP) TargetSpec::one(TargetKind::Permanent, Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::CREATURE)])) prevent_next_damage(Recipients::Permanents(target()), 2)",
        ),
        (
            "spore frog",
            "Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])) prevent_damage(Recipients::Both(Players::EachPlayer, Objects::All { zone: Zone::Battlefield, filter: Filter::Any }), Prevention::All, None, PreventSide::To, true)",
        ),
        (
            "samite censer-bearer",
            'Ability::activated(Cost::of(mana("{W}"), &[CostPart::SACRIFICE])) prevent_next_damage(Recipients::Permanents(permanents(Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]))), 1)',
        ),
        (
            "essence burn",
            "Ability::spell() TargetSpec::one(TargetKind::Permanent, Filter::AnyOf(&[Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::BLACK)]), Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::GREEN)]), Filter::All(&[Filter::Types(Types::PLANESWALKER), Filter::Colors(Colors::BLACK)]), Filter::All(&[Filter::Types(Types::PLANESWALKER), Filter::Colors(Colors::GREEN)])])) Effect::DealDamage { to: Recipients::Permanents(target()), amount: Amount::Fixed(5) } exile_instead_if_dies_this_turn(target())",
        ),
        (
            "sawhorn nemesis",
            "Ability::replacing(&damage_times(&const { DamageMatch { source: Filter::Any, to: Some(Recipients::Both(Players::Chosen, Objects::All { zone: Zone::Battlefield, filter: Filter::Whose(&Players::Chosen) })), combat: None } }, 2))",
        ),
        (
            "charging tuskodon",
            "Ability::replacing(&damage_times(&const { DamageMatch { source: Filter::OneOf(&Objects::This), to: Some(Recipients::Players(Players::EachPlayer)), combat: Some(true) } }, 2))",
        ),
        (
            "barbed wire",
            'Ability::activated(Cost::mana(mana("{2}"))) prevent_damage(Recipients::Permanents(this()), Prevention::Next(1), None, PreventSide::By, false)',
        ),
    ),
)
def test_the_readers_say_the_vocabulary(card: str, expression: str) -> None:
    assert refusals(CARDS[card]) == []
    assert expression in drafted(CARDS[card])


def test_a_neighbouring_shape_is_refused() -> None:
    entry = copy.deepcopy(CARDS["argivian blacksmith"])
    node: Json = entry
    for key in ["abilities", 0, "effect", "target"]:
        node = (
            cast(Json, node[key])
            if isinstance(key, str)
            else cast(list[Json], node)[key]
        )
    node["type"] = "NoSuchKind"
    assert refusals(entry) != []
    assert not any("prevent_next_damage" in line for line in drafted(entry))

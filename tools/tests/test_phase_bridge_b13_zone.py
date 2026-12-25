"""Abilities activated outside the battlefield, and keyword abilities, read from real
Phase JSON."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-zone.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], False)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    return draft.phase_candidates(entry, oracle, context, set())


def first_ability(name: str) -> tuple[str, tuple[str, ...]]:
    """The builder and effects of the card's first ability."""
    ability = candidates(CARDS[name]).abilities[0].ability
    return ability.builder, ability.effects


def changed(name: str, field: str, value: object) -> draft.PhaseCandidates:
    """The card with one field of its first ability replaced."""
    entry = copy.deepcopy(CARDS[name])
    cast(list[Json], entry["abilities"])[0][field] = value
    return candidates(entry)


def reasons(drafted: draft.PhaseCandidates) -> list[str]:
    return [clause.node_kind or clause.reason for clause in drafted.rejected]


@pytest.mark.parametrize(
    ("card", "builder", "effect"),
    (
        (
            "shinen of fury's fire",
            'Ability::channel(mana("{R}"))',
            "modify(target(), &[Modification::AddKeywords(Keywords::HASTE)], "
            "Duration::EndOfTurn)",
        ),
        (
            "rubblebelt maaka",
            'Ability::activated(Cost::of(mana("{R}"), &[CostPart::DISCARD])).in_hand()',
            "modify(target(), &[Modification::ModifyPt(3, 3)], Duration::EndOfTurn)",
        ),
        (
            "elvish spirit guide",
            "Ability::mana(Cost::of_parts(&[CostPart::This(CostAction::Exile)]), "
            "ManaSet::one(ManaColor::Green)).in_hand()",
            "",
        ),
        (
            "bold biochemist",
            'Ability::activated(Cost::mana(mana("{5}{U}"))).power_up()',
            "add_counters(this(), CounterKind::PlusOne, 1)",
        ),
        (
            "battershield warrior",
            'Ability::activated(Cost::mana(mana("{1}{W}"))).boast()',
            "modify(permanents(Filter::All(&[Filter::Types(Types::CREATURE), "
            "Filter::Whose(&Players::You)])), &[Modification::ModifyPt(1, 1)], "
            "Duration::EndOfTurn)",
        ),
        (
            "demonmail hauberk",
            "Ability::activated(Cost::of_parts(&[CostPart::sacrifice("
            "Filter::Types(Types::CREATURE))])).as_a_sorcery()",
            "attach(this(), target())",
        ),
    ),
)
def test_the_zone_or_keyword_is_on_the_ability(
    card: str, builder: str, effect: str
) -> None:
    found, effects = first_ability(card)
    assert found == builder
    assert (effects[0] if effects else "") == effect


def test_a_return_from_the_graveyard_tapped() -> None:
    builder, effects = first_ability("haunt of the dead marshes")
    assert builder.endswith(".in_graveyard()")
    assert effects == (
        "put_onto_battlefield(&PutOnto { objects: this(), under: None, tapped: true, "
        "linked: false, attacking: None, counters: &[], changed: &[], "
        "attacking_if: None, counters_if: None })",
    )


def test_a_return_from_the_graveyard_as_a_sorcery() -> None:
    builder, effects = first_ability("dread wanderer")
    assert builder.endswith(".as_a_sorcery().in_graveyard()")
    assert effects == ("return_to_battlefield(this())",)


@pytest.mark.parametrize(
    ("card", "field", "value", "reason"),
    (
        ("dread wanderer", "activation_zone", "Exile", "activation_zone:Exile"),
        ("battershield warrior", "ability_tag", {"type": "Backup"}, "Backup"),
        (
            "battershield warrior",
            "activation_restrictions",
            [],
            "activation_restrictions@keyword",
        ),
        ("bold biochemist", "cost_reduction", None, "PowerUp"),
    ),
)
def test_a_neighbouring_shape_is_refused(
    card: str, field: str, value: object, reason: str
) -> None:
    assert any(reason in found for found in reasons(changed(card, field, value)))

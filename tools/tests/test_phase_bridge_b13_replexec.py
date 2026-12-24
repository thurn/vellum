"""The readers of replacement effects of counters, moves and damage
(`bridge/b13_replexec.py`), fed Phase's own JSON."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.compose import replacement

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-replexec.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def node(card: str) -> tuple[dict[str, object], Build]:
    """The card's first replacement as the drafter hands it over, and the face."""
    context = render_diff.context_of(card, [card])
    lines = render_diff.strip_reminder_text(
        str(CARDS[card]["oracle_text"]), context
    ).splitlines()
    entry = shapes.card(copy.deepcopy(CARDS[card]), lines, context)
    replacements = entry["replacements"]
    assert isinstance(replacements, list)
    found = replacements[0]
    assert isinstance(found, dict)
    cost = entry.get("mana_cost")
    shards = cost.get("shards", []) if isinstance(cost, dict) else []
    return found, Build(oracle_lines=lines, has_x="X" in shards, card_name=card)


def read(card: str) -> str:
    found, build = node(card)
    return replacement(found, build).expression()


def rejected(card: str) -> str:
    found, build = node(card)
    with pytest.raises(Unsupported) as raised:
        replacement(found, build)
    return raised.value.node_kind


def test_enters_with_a_fixed_counter() -> None:
    assert read("Barkhide Troll") == (
        "Ability::replacing(&Replacement::enters_with_counters("
        "CounterKind::PlusOne, &Amount::Fixed(1)))"
    )


def test_enters_with_a_counter_for_each_gate() -> None:
    assert read("Gatekeeper Gargoyle") == (
        "Ability::replacing(&Replacement::enters_with_counters("
        "CounterKind::PlusOne, &Amount::Count(&permanents(Filter::All(&["
        "Filter::Subtype(Subtype::Gate), Filter::Whose(&Players::You)])))))"
    )


def test_a_count_of_graveyard_cards_is_rejected() -> None:
    assert rejected("Academy Elite") == "replacement.execute.effect.count"


def test_enters_as_a_copy() -> None:
    assert read("Sculpting Steel") == (
        "Ability::replacing(&Replacement::enter_as_copy("
        "&Filter::Types(Types::ARTIFACT), None))"
    )


def test_enters_as_a_copy_with_an_exception() -> None:
    found, build = node("Sakashima's Student")
    assert replacement(found, build).expression() == (
        "Ability::replacing(&Replacement::enter_as_copy("
        "&Filter::Types(Types::CREATURE), Some(ExceptIx::new(0))))"
    )
    assert build.excepts == ["CopyException(&[CopyChange::AddSubtype(Subtype::Ninja)])"]


def test_sacrifices_a_forest_instead_of_entering() -> None:
    assert read("Heart of Yavimaya") == (
        "Ability::replacing(&Replacement::enters_unless("
        "&CostPart::sacrifice(Filter::Subtype(Subtype::Forest))))"
    )


def test_prevents_all_damage_to_itself() -> None:
    assert read("Cho-Manno, Revolutionary") == (
        "Ability::replacing(&Replacement { replaces: Replaced::Damage(&DamageMatch { "
        "source: Filter::Any, to: Some(Recipients::Permanents(Objects::This)), "
        "combat: None }), rewrite: Rewrite::PreventAll })"
    )


def test_one_more_counter() -> None:
    assert read("Conclave Mentor") == (
        "Ability::replacing(&Replacement::counters_put(&Filter::All(&["
        "Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]), "
        "Some(CounterKind::PlusOne), false, Rewrite::Plus(1)))"
    )


def test_a_disturbed_face_exiles_itself() -> None:
    assert read("Lantern Bearer // Lanterns' Lift") == (
        "Ability::replacing(&Replacement::put_into("
        '&Filter::Named("Lanterns\' Lift"), Zone::Graveyard, Zone::Exile))'
    )

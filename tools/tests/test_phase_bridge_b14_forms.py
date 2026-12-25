"""Mutate, prototype and meld cards (`bridge/b14_forms.py`), fed Phase's own JSON for
each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-forms.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))

MUTATE_SPELL = (
    "Ability::spell().target(&TargetSpec::permanent(Filter::All(&[creature(), "
    "Filter::Not(&Filter::Subtype(Subtype::Human)), Filter::Owned(&Players::You)])))"
    ".effect(&Effect::Mutate(target())),"
)


def composed(card: str, entry: Json | None = None) -> draft.Draft:
    found = CARDS[card]
    phase = copy.deepcopy(entry or cast(Json, found["phase"]))
    return draft.compose(
        cast(Json, found["record"]), phase, lambda: (), "", audit=False
    )


def entry_of(card: str) -> Json:
    return copy.deepcopy(cast(Json, CARDS[card]["phase"]))


def test_mutate_names_the_spell_ability_it_adds() -> None:
    result = composed("majestic auricorn")
    assert result.complete
    assert result.expression == (
        "Printed::MajesticAuricorn.keywords(Keywords::VIGILANCE).abilities(&[\n"
        "    Ability::triggered(&Trigger::MUTATES).effect(&gain_life(you(), 4)),\n"
        f"    {MUTATE_SPELL}\n"
        ']).casting(&[CastingOption::mutate(mana("{3}{W}"), 1)]).card()'
    )


def test_a_hybrid_mutate_cost_is_written_as_the_card_prints_it() -> None:
    result = composed("lore drakkis")
    assert result.complete
    assert 'CastingOption::mutate(mana("{U/R}{U/R}"), 1)' in result.expression


def test_a_prototype_card_is_its_face_and_the_prototyped_face() -> None:
    result = composed("rust goliath")
    assert result.complete
    assert result.expression == "card(Card::RustGoliath, &[FACE, FACE.prototyped()])"
    assert result.preamble == (
        "const FACE: Face = Printed::RustGoliath"
        ".keywords(Keywords::REACH.union(Keywords::TRAMPLE));\n"
    )


def test_a_prototype_face_keeps_its_abilities_in_a_static() -> None:
    result = composed("skitterbeam battalion")
    assert result.complete
    assert result.preamble.startswith("static ABILITIES: &[Ability] = &[\n")
    assert ".abilities(ABILITIES).wordings(&[" in result.preamble
    assert "None, &Arrival::NONE)" in result.preamble


@pytest.mark.parametrize(
    ("card", "kind"),
    (("graf rats", "CREATURE"), ("urza, lord protector", "ARTIFACT")),
)
def test_a_meld_pair_is_one_condition_and_its_effect(card: str, kind: str) -> None:
    result = composed(card)
    assert result.complete
    wanted = f"Filter::Types(Types::{kind})"
    assert f"own_and_control_meld_pair({wanted})" in result.expression
    assert f"&meld({wanted})" in result.expression
    assert result.expression.startswith("card_with_shape(\n    Card::")


def invented_entry(card: str) -> Json:
    """The card's entry, its meld arriving some way no reader knows."""
    entry = entry_of(card)
    for trigger in cast(list[Json], entry["triggers"]):
        effect = cast(Json, cast(Json, trigger["execute"])["effect"])
        effect["entry"] = {"type": "NoSuchKind"}
    return entry


def test_a_meld_that_arrives_another_way_is_refused() -> None:
    result = composed("graf rats", invented_entry("graf rats"))
    assert not result.complete


@pytest.mark.parametrize(
    ("card", "keyword", "kind"),
    (
        ("majestic auricorn", "Mutate", "keyword:Mutate.cost"),
        ("rust goliath", "Prototype", "keyword:Prototype.NoSuchKind"),
    ),
)
def test_an_unknown_part_of_a_keyword_is_refused(
    card: str, keyword: str, kind: str
) -> None:
    entry = entry_of(card)
    for listed in cast(list[object], entry["keywords"]):
        if isinstance(listed, dict) and keyword in listed:
            value = cast(Json, cast(Json, listed)[keyword])
            if keyword == "Mutate":
                value["type"] = "NoSuchKind"
            else:
                value["NoSuchKind"] = 1
    result = composed(card, entry)
    assert not result.complete
    assert kind in [clause.node_kind for clause in result.unresolved]

"""The readers of statics over two groups and soulbond pairs (`bridge/b13_paired.py`), fed
Phase's own JSON for each card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import Build, Unsupported

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-paired.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def entry_of(card: str) -> dict[str, object]:
    return copy.deepcopy(CARDS[card])


def build_of(entry: dict[str, object]) -> Build:
    return Build(
        oracle_lines=str(entry["oracle_text"]).split("\n"),
        card_type=entry["card_type"],
    )


def nodes(entry: dict[str, object], field: str) -> list[dict[str, object]]:
    value = entry[field]
    assert isinstance(value, list)
    return value


def static(card: str, index: int = 0) -> str:
    entry = entry_of(card)
    node = nodes(entry, "static_abilities")[index]
    return phase_draft.statics.static(node, build_of(entry)).expression()


def test_soulbond_gives_the_pair_a_keyword() -> None:
    assert static("elgaud shieldmate") == (
        "Ability::static_ability(&LayerSpec { affected: Objects::Pair, "
        "condition: Some(Condition::Paired(Objects::This)), "
        "modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)] })"
    )


def test_two_subtypes_are_one_filter() -> None:
    assert static("howlpack resurgence") == (
        "Ability::static_ability(&LayerSpec { affected: permanents(Filter::All(&["
        "Filter::AnyOf(&[Filter::Subtype(Subtype::Wolf), "
        "Filter::Subtype(Subtype::Werewolf)]), Filter::Types(Types::CREATURE), "
        "Filter::Whose(&Players::You)])), condition: None, "
        "modifications: &[Modification::ModifyPt(1, 1), "
        "Modification::AddKeywords(Keywords::TRAMPLE)] })"
    )


def test_creatures_on_and_off_the_battlefield_are_everywhere() -> None:
    assert (
        "affected: Objects::Everywhere(Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Whose(&Players::You)]))" in static("biotransference")
    )


def test_a_quality_of_either_kind_is_the_hosts_condition() -> None:
    assert (
        "affected: Objects::AttachedTo, condition: Some(Condition::Is("
        "Objects::AttachedTo, Filter::AnyOf(&[Filter::Subtype(Subtype::Human), "
        "Filter::Subtype(Subtype::Angel)])))" in static("bladed bracers", 1)
    )


def test_one_group_alone_leaving_this_one_out_is_refused() -> None:
    with pytest.raises(Unsupported) as raised:
        static("shalai, voice of plenty")
    assert raised.value.node_kind == "static_affected:Or.Another"

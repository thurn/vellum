"""Afflict N, melee, dethrone, training, ingest and poisonous N, read from Phase's
`keywords` list."""

import json
import re
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, phase_draft
from vellum_tools.phase_draft.build import Ability, Build
from vellum_tools.phase_draft.keywords import keyword
from vellum_tools.phase_draft.registry import KEYWORDS

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b6_combat_triggers.json"
)


@pytest.fixture
def phase() -> dict[str, card_store.Json]:
    return cast(dict[str, card_store.Json], json.loads(FIXTURE.read_text()))


def printed(card: card_store.Json) -> Build:
    """A build of the card's Oracle lines without reminder text, as `draft` makes one."""
    text = cast(str, card["oracle_text"])
    return Build(
        oracle_lines=[re.sub(r"\s*\(.*\)", "", line) for line in text.splitlines()]
    )


def entry(card: card_store.Json, name: str) -> object:
    return next(
        k
        for k in cast(list[object], card["keywords"])
        if k == name or isinstance(k, dict) and name in k
    )


def test_all_six_keywords_are_registered() -> None:
    for name in ("Afflict", "Melee", "Dethrone", "Training", "Ingest", "Poisonous"):
        assert name in KEYWORDS


def test_ammit_eternal_has_afflict_3(phase: dict[str, card_store.Json]) -> None:
    card = phase["ammit_eternal"]
    build = printed(card)
    drafted = keyword(entry(card, "Afflict"), build)
    assert isinstance(drafted, Ability)
    assert drafted.expression() == "Ability::afflict(3)"
    assert build.description == "Afflict 3"


def test_deputized_protester_has_melee(phase: dict[str, card_store.Json]) -> None:
    card = phase["deputized_protester"]
    build = printed(card)
    drafted = keyword(entry(card, "Melee"), build)
    assert isinstance(drafted, Ability)
    assert drafted.expression() == "Ability::MELEE"
    assert build.description == "Melee"


def test_grenzos_cutthroat_has_dethrone(phase: dict[str, card_store.Json]) -> None:
    card = phase["grenzos_cutthroat"]
    build = printed(card)
    drafted = keyword(entry(card, "Dethrone"), build)
    assert isinstance(drafted, Ability)
    assert drafted.expression() == "Ability::DETHRONE"
    assert build.description == "Dethrone"


def test_gryff_rider_has_training(phase: dict[str, card_store.Json]) -> None:
    card = phase["gryff_rider"]
    build = printed(card)
    drafted = keyword(entry(card, "Training"), build)
    assert isinstance(drafted, Ability)
    assert drafted.expression() == "Ability::TRAINING"
    assert build.description == "Training"


def test_culling_drone_has_ingest(phase: dict[str, card_store.Json]) -> None:
    card = phase["culling_drone"]
    build = printed(card)
    drafted = keyword(entry(card, "Ingest"), build)
    assert isinstance(drafted, Ability)
    assert drafted.expression() == "Ability::INGEST"
    assert build.description == "Ingest"


def test_poisonous_1_drafts_to_ability_poisonous() -> None:
    build = Build(oracle_lines=["Poisonous 1"])
    drafted = keyword({"Poisonous": 1}, build)
    assert isinstance(drafted, Ability)
    assert drafted.expression() == "Ability::poisonous(1)"
    assert build.description == "Poisonous 1"


def test_afflict_without_a_number_is_rejected() -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        keyword({"Afflict": {"type": "Variable"}}, Build(oracle_lines=["Afflict X"]))
    assert raised.value.node_kind == "keyword:Afflict"


def test_poisonous_past_the_table_is_rejected() -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        keyword({"Poisonous": 4}, Build(oracle_lines=["Poisonous 4"]))
    assert raised.value.node_kind == "keyword:Poisonous.n"


def test_bare_keyword_with_parameter_is_rejected() -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        keyword({"Melee": 1}, Build(oracle_lines=["Melee"]))
    assert raised.value.node_kind == "keyword:Melee"


def test_keyword_not_printed_in_oracle_text_is_rejected(
    phase: dict[str, card_store.Json],
) -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        keyword({"Afflict": 2}, printed(phase["ammit_eternal"]))
    assert raised.value.node_kind == "keyword:Afflict.text"

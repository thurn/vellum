"""Rampage N and provoke, read from Phase's `keywords` list of Craw Giant and Goblin
Grappler."""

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
    Path(__file__).parent / "fixtures" / "phase-bridge-b6_combat_requirements.json"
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


def test_both_keywords_are_registered() -> None:
    assert "Rampage" in KEYWORDS and "Provoke" in KEYWORDS


def test_craw_giant_has_rampage_2(phase: dict[str, card_store.Json]) -> None:
    giant = phase["craw_giant"]
    build = printed(giant)
    drafted = keyword(entry(giant, "Rampage"), build)
    assert isinstance(drafted, Ability)
    assert drafted.expression() == "Ability::rampage(2)"
    assert build.description == "Rampage 2"


def test_goblin_grappler_has_provoke(phase: dict[str, card_store.Json]) -> None:
    grappler = phase["goblin_grappler"]
    build = printed(grappler)
    drafted = keyword(entry(grappler, "Provoke"), build)
    assert isinstance(drafted, Ability)
    assert drafted.expression() == "Ability::PROVOKE"
    assert build.description == "Provoke"


def test_rampage_past_the_table_is_rejected() -> None:
    build = Build(oracle_lines=["Rampage 7"])
    with pytest.raises(phase_draft.Unsupported) as raised:
        keyword({"Rampage": 7}, build)
    assert raised.value.node_kind == "keyword:Rampage.n"


def test_rampage_without_a_number_is_rejected() -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        keyword({"Rampage": {"type": "Variable"}}, Build(oracle_lines=["Rampage X"]))
    assert raised.value.node_kind == "keyword:Rampage"


def test_provoke_with_a_parameter_is_rejected() -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        keyword({"Provoke": 1}, Build(oracle_lines=["Provoke"]))
    assert raised.value.node_kind == "keyword:Provoke"


def test_a_keyword_the_card_does_not_print_is_rejected(
    phase: dict[str, card_store.Json],
) -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        keyword({"Rampage": 3}, printed(phase["craw_giant"]))
    assert raised.value.node_kind == "keyword:Rampage.text"

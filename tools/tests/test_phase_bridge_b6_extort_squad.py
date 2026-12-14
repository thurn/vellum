"""Extort and squad, read from Phase's `keywords` list of Syndic of Tithes and Powder
Ganger."""

import copy
import json
import re
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, phase_draft
from vellum_tools.phase_draft.build import Ability, Build
from vellum_tools.phase_draft.keywords import keyword

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b6-extort-squad.json"
CARDS: dict[str, card_store.Json] = json.loads(FIXTURE.read_text())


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


def test_syndic_of_tithes_has_extort() -> None:
    syndic = CARDS["Syndic of Tithes"]
    build = printed(syndic)
    drafted = keyword({"Extort": None}, build)
    assert entry(syndic, "Extort") == "Extort"
    assert isinstance(drafted, Ability)
    assert drafted.expression() == "Ability::EXTORT"
    assert build.description == "Extort"


def test_extort_with_a_parameter_is_rejected() -> None:
    build = printed(CARDS["Syndic of Tithes"])
    with pytest.raises(phase_draft.Unsupported) as raised:
        keyword({"Extort": 2}, build)
    assert raised.value.node_kind == "keyword:Extort"


def test_powder_ganger_has_squad_2_and_its_trigger() -> None:
    ganger = CARDS["Powder Ganger"]
    build = printed(ganger)
    drafted = keyword(entry(ganger, "Squad"), build)
    assert isinstance(drafted, Ability)
    assert drafted.expression() == "Ability::SQUAD"
    assert build.casting == ['CastingOption::squad(mana("{2}"))']
    assert build.description == "Squad {2}"


def test_squad_with_a_cost_of_more_than_mana_is_rejected() -> None:
    ganger = CARDS["Powder Ganger"]
    value = copy.deepcopy(entry(ganger, "Squad"))
    value["Squad"]["life"] = 2  # type: ignore[index]
    build = printed(ganger)
    with pytest.raises(phase_draft.Unsupported) as raised:
        keyword(value, build)
    assert raised.value.node_kind == "keyword:Squad.cost"
    assert build.casting == []


def test_squad_beside_kicker_is_rejected() -> None:
    # Powder Ganger with a kicker line added: both would count as the times it was kicked.
    ganger = CARDS["Powder Ganger"]
    build = printed(ganger)
    build.oracle_lines.insert(0, "Kicker {1}{R}")
    with pytest.raises(phase_draft.Unsupported) as raised:
        keyword(entry(ganger, "Squad"), build)
    assert raised.value.node_kind == "keyword:Squad+Kicker"
    assert build.casting == []

"""Conspire and demonstrate, read from Phase's `keywords` list of Ghastly Discovery and
Excavation Technique."""

import json
import re
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, phase_draft
from vellum_tools.phase_draft.build import Ability, Build
from vellum_tools.phase_draft.keywords import keyword

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b6-conspire-demonstrate.json"
)
CARDS: dict[str, card_store.Json] = json.loads(FIXTURE.read_text())


def printed(card: card_store.Json) -> Build:
    """A build of the card's Oracle lines without reminder text, as `draft` makes one."""
    text = cast(str, card["oracle_text"])
    return Build(
        oracle_lines=[re.sub(r"\s*\(.*\)", "", line) for line in text.splitlines()]
    )


def test_ghastly_discovery_has_conspire_as_a_casting_option() -> None:
    discovery = CARDS["Ghastly Discovery"]
    assert discovery["keywords"] == ["Conspire"]
    build = printed(discovery)
    assert keyword("Conspire", build) is None
    assert build.casting == ["CastingOption::Conspire"]
    assert build.description == "Conspire"


def test_excavation_technique_has_demonstrate() -> None:
    technique = CARDS["Excavation Technique"]
    assert technique["keywords"] == ["Demonstrate"]
    build = printed(technique)
    drafted = keyword("Demonstrate", build)
    assert isinstance(drafted, Ability)
    assert drafted.expression() == "Ability::DEMONSTRATE"
    assert build.casting == []
    assert build.description == "Demonstrate"


@pytest.mark.parametrize(
    ("name", "card"),
    [("Conspire", "Ghastly Discovery"), ("Demonstrate", "Excavation Technique")],
)
def test_a_parameter_is_rejected(name: str, card: str) -> None:
    build = printed(CARDS[card])
    with pytest.raises(phase_draft.Unsupported) as raised:
        keyword({name: 2}, build)
    assert raised.value.node_kind == f"keyword:{name}"
    assert build.casting == []


def test_a_keyword_the_card_does_not_print_is_rejected() -> None:
    # Ghastly Discovery has no demonstrate line, so the keyword is not its own.
    build = printed(CARDS["Ghastly Discovery"])
    with pytest.raises(phase_draft.Unsupported) as raised:
        keyword("Demonstrate", build)
    assert raised.value.node_kind == "keyword:Demonstrate.text"

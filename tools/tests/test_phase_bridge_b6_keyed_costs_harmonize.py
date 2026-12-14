"""Phase's harmonize keyword, read as a reduced casting option."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import keywords

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b6-keyed-costs-harmonize.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def harmonize_entry(card: str) -> dict[str, object]:
    """The card's `keywords` entry for harmonize."""
    for entry in CARDS[card]["keywords"]:  # type: ignore[union-attr]
        if isinstance(entry, dict) and "Harmonize" in entry:
            return entry
    raise AssertionError(card)


def test_harmonize_is_a_reduced_option_with_its_mana_cost() -> None:
    build = phase_draft.Build()
    assert keywords.keyword(harmonize_entry("Mammoth Bellow"), build) is None
    assert build.casting == ['CastingOption::harmonize(mana("{5}{G}{U}{R}"))']


def test_harmonize_of_one_color() -> None:
    build = phase_draft.Build()
    assert keywords.keyword(harmonize_entry("Channeled Dragonfire"), build) is None
    assert build.casting == ['CastingOption::harmonize(mana("{5}{R}{R}"))']


def test_harmonize_with_a_cost_of_more_than_mana_is_rejected() -> None:
    # Mammoth Bellow's harmonize with a part that is not mana added to its cost.
    entry = copy.deepcopy(harmonize_entry("Mammoth Bellow"))
    entry["Harmonize"]["life"] = 2  # type: ignore[index]
    build = phase_draft.Build()
    with pytest.raises(phase_draft.Unsupported) as raised:
        keywords.keyword(entry, build)
    assert raised.value.node_kind == "keyword:Harmonize.cost"
    assert build.casting == []

"""Phase's keyed casting costs and the condition that one was paid."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import amounts, keywords

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b6-keyed-costs-table.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def keyword_entry(card: str, name: str) -> object:
    """The card's `keywords` entry naming `name`: a bare string or a one-key object."""
    for entry in CARDS[card]["keywords"]:  # type: ignore[union-attr]
        if entry == name or (isinstance(entry, dict) and name in entry):
            return entry
    raise AssertionError((card, name))


def casting(card: str, name: str) -> list[str]:
    """What the keyword drafts to on the face's casting options."""
    entry = keyword_entry(card, name)
    text = str(CARDS[card]["oracle_text"])
    context = render_diff.context_of(card, [card], False)
    build = phase_draft.Build(
        oracle_lines=render_diff.strip_reminder_text(text, context).splitlines()
    )
    value = {name: None} if isinstance(entry, str) else entry
    assert keywords.keyword(value, build) is None
    return build.casting


def test_surge_is_a_keyed_option_with_its_mana_cost() -> None:
    assert casting("Crush of Tentacles", "Surge") == [
        'CastingOption::keyed(CostKeyword::Surge, mana("{3}{U}{U}"))'
    ]


def test_spectacle_is_a_keyed_option_with_its_mana_cost() -> None:
    assert casting("Light Up the Stage", "Spectacle") == [
        'CastingOption::keyed(CostKeyword::Spectacle, mana("{R}"))'
    ]


def test_web_slinging_is_a_keyed_option_with_its_mana_cost() -> None:
    assert casting("Spider-Man, Web-Slinger", "WebSlinging") == [
        'CastingOption::keyed(CostKeyword::WebSlinging, mana("{W}"))'
    ]


def test_sneak_is_a_keyed_option_with_its_mana_cost() -> None:
    assert casting("Leonardo, Leader in Blue", "Sneak") == [
        'CastingOption::keyed(CostKeyword::Sneak, mana("{3}{W}{W}"))'
    ]


def test_jump_start_is_a_bare_keyword_that_pays_the_mana_cost() -> None:
    assert casting("Chemister's Insight", "JumpStart") == [
        "CastingOption::keyed(CostKeyword::JumpStart, ManaCost::NONE)"
    ]


def test_a_sneak_paid_condition_reads_the_paid_kind() -> None:
    text = json.dumps(CARDS["Leonardo, Leader in Blue"])
    start = text.index('{"type": "CastVariantPaid"')
    node = json.JSONDecoder().raw_decode(text[start:])[0]
    assert amounts.condition(node, phase_draft.Build()) == (
        "Condition::Paid(CastingKind::Sneak)"
    )


def test_a_cast_variant_of_another_keyword_is_rejected() -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        amounts.condition(
            {"type": "CastVariantPaid", "variant": "Harmonize"}, phase_draft.Build()
        )
    assert raised.value.node_kind == "condition:CastVariantPaid:Harmonize"


def test_spectacle_with_a_cost_of_more_than_mana_is_rejected() -> None:
    # Light Up the Stage's spectacle with a part that is not mana added to its cost.
    entry = copy.deepcopy(keyword_entry("Light Up the Stage", "Spectacle"))
    entry["Spectacle"]["life"] = 2  # type: ignore[index]
    build = phase_draft.Build()
    with pytest.raises(phase_draft.Unsupported) as raised:
        keywords.keyword(entry, build)
    assert raised.value.node_kind == "keyword:Spectacle.cost"
    assert build.casting == []

"""Totals, sums and counts of a player's cards (`bridge/b14_aggregate.py`), fed Phase's
own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-aggregate.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())

YOUR_CREATURES = (
    "permanents(Filter::All(&[Filter::Types(Types::CREATURE), "
    "Filter::Whose(&Players::You)]))"
)


def draft(card: str, field: str, raw: dict[str, object] | None = None) -> str:
    raw = copy.deepcopy(raw or CARDS[card])
    name = str(raw["name"])
    lines = str(raw["oracle_text"]).split("\n")
    context = render_diff.context_of(name, [name], False)
    entry = shapes.card(raw, lines, context)
    node = cast(list[object], entry[field])[0]
    build = Build(oracle_lines=lines, card_type=entry["card_type"])
    if field == "triggers":
        return phase_draft.triggers.read(node, build)[-1].expression()
    return phase_draft.compose.ability(node, build).expression()


@pytest.mark.parametrize(
    ("card", "field", "expected"),
    [
        (
            "gaze of adamaro",
            "abilities",
            "amount: Amount::Count(&hand_of(&target_player()))",
        ),
        (
            "atarka beastbreaker",
            "abilities",
            f"Condition::Compare(Amount::Power({YOUR_CREATURES}), "
            "Comparison::AtLeast, Amount::Fixed(8))",
        ),
        (
            "sinuous benthisaur",
            "triggers",
            "Amount::Sum(&Amount::Count(&permanents(Filter::All(&["
            "Filter::Subtype(Subtype::Cave), Filter::Whose(&Players::You)]))), "
            "&Amount::Count(&cards_in(Zone::Graveyard, &Players::You, "
            "Filter::Subtype(Subtype::Cave))))",
        ),
        (
            "dreamborn muse",
            "triggers",
            "Effect::Mill { player: that_player(), "
            "count: Amount::Count(&hand_of(&Players::ThatPlayer)) }",
        ),
        (
            "explosive prodigy",
            "triggers",
            "Amount::Distinct(Quality::Color, "
            "&permanents(Filter::Whose(&Players::You)))",
        ),
        (
            "skemfar shadowsage",
            "triggers",
            f"Amount::GreatestSharingCreatureType(&{YOUR_CREATURES})",
        ),
        (
            "ivory tower",
            "triggers",
            "Amount::Difference(&Amount::Count(&hand_of(&Players::You)), "
            "&Amount::Fixed(4))",
        ),
        (
            "bulwark",
            "triggers",
            "Amount::Difference(&Amount::Count(&hand_of(&Players::You)), "
            "&Amount::Count(&hand_of(&target_player())))",
        ),
        (
            "anticognition",
            "abilities",
            "Amount::Most(Players::EachOpponent, "
            "&Amount::Count(&graveyard_of(&Players::You)))",
        ),
    ],
)
def test_totals_sums_and_counts_are_read(card: str, field: str, expected: str) -> None:
    assert expected in draft(card, field)


def test_names_in_common_are_refused() -> None:
    with pytest.raises(Unsupported) as refused:
        draft("mechanized production", "triggers")
    assert refused.value.node_kind == "qty:ObjectCountBySharedQuality.quality:Name"


def test_a_count_of_an_unknown_zone_is_refused() -> None:
    raw = json.loads(
        json.dumps(CARDS["gaze of adamaro"]).replace(
            '"zone": "Hand"', '"zone": "NoSuchKind"'
        )
    )
    with pytest.raises(Unsupported) as refused:
        draft("gaze of adamaro", "abilities", raw)
    assert refused.value.node_kind == "qty:TargetZoneCardCount.zone"

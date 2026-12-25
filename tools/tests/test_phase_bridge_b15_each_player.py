"""More instructions that each player carries out (`bridge/b15_each_player.py`), fed
Phase's own JSON for each card."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b15-each-player.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def draft(card: str, field: str = "abilities", index: int = 0) -> str:
    raw = CARDS[card]
    lines = str(raw["oracle_text"]).split("\n")
    context = render_diff.context_of(str(raw["name"]), [str(raw["name"])], False)
    entry = shapes.card(dict(raw), lines, context)
    node = cast(list[object], entry[field])[index]
    build = Build(oracle_lines=lines, card_type=entry["card_type"])
    if field == "triggers":
        return phase_draft.triggers.read(node, build)[-1].expression()
    return phase_draft.compose.ability(node, build).expression()


@pytest.mark.parametrize(
    ("card", "expected"),
    [
        (
            "time reversal",
            "shuffle_into(each_player(), Objects::CardsIn { players: &each_player(), "
            "zones: &[Zone::Hand, Zone::Graveyard] })",
        ),
        ("time reversal", "draw(each_player(), 7)"),
        ("wildfire", "sacrifice_chosen(each_player(), Filter::Types(Types::LAND), 4)"),
        (
            "roar of reclamation",
            "return_to_battlefield(cards_in(Zone::Graveyard, &each_player(), "
            "Filter::Types(Types::ARTIFACT)))",
        ),
    ],
)
def test_each_player_follows_the_instruction(card: str, expected: str) -> None:
    assert expected in draft(card)


def test_each_opponent_exiles_the_top_of_their_library() -> None:
    drafted = draft("fathom feeder", index=0)
    assert "exile(top_of_library(&each_opponent(), 1))" in drafted


def test_each_player_keeps_one_of_each_type() -> None:
    assert (
        "keep_by_type_sacrifice_rest(each_player(), Filter::Not(&Filter::Types("
        "Types::LAND)), &[Types::ARTIFACT, Types::CREATURE, Types::ENCHANTMENT, "
        "Types::PLANESWALKER])" in draft("cataclysmic gearhulk", "triggers")
    )


def test_a_later_move_that_may_be_a_target_is_refused() -> None:
    with pytest.raises(Unsupported) as refused:
        draft("halo-charged skaab", "triggers")
    assert refused.value.node_kind == (
        "ability.player_scope@then:PutAtLibraryPosition"
    )

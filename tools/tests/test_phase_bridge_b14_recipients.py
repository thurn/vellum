"""Effects whose recipient Phase leaves out (`bridge/b14_recipients.py`), fed Phase's own
JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.compose import ability
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.triggers import abilities

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-recipients.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def read(entry: Json, list_name: str, index: int = 0) -> str:
    """The ability drafted from one of the card's ability lists, after the drafter's
    normalization."""
    entry = copy.deepcopy(entry)
    name = str(entry["name"])
    context = render_diff.Context((name,))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(entry, lines.splitlines(), context)
    raw = cast(list[Json], entry[list_name])[index]
    build = Build(oracle_lines=lines.splitlines(), card_name=name)
    build.card_type = entry.get("card_type")
    if list_name == "triggers":
        return "\n".join(drafted.expression() for drafted in abilities(raw, build))
    return ability(raw, build).expression()


def test_damage_to_a_player_or_planeswalker_of_a_computed_amount() -> None:
    drafted = read(CARDS["leafkin avenger"], "abilities", 1)
    assert (
        "TargetKind::PermanentOrPlayer, Filter::Types(Types::PLANESWALKER)" in drafted
    )
    assert (
        "Effect::DealDamage { to: Recipients::target(SpecIx::new(0)), "
        "amount: Amount::Power(Objects::This) }"
    ) in drafted
    assert "Recipients::target(SpecIx::new(0))" in read(
        CARDS["exploding borders"], "abilities"
    )


def test_a_blight_without_a_recipient_is_the_controllers() -> None:
    assert (
        "Effect::Keyword(&KeywordEffect::Blight { player: Players::You, "
        "count: Amount::Fixed(1) })"
    ) in read(CARDS["sinister gnarlbark"], "triggers")


def test_the_target_opponents_creatures() -> None:
    drafted = read(CARDS["honorable scout"], "triggers")
    assert ".target(&TargetSpec::opponent())" in drafted
    assert "Filter::Whose(&target_player())" in drafted


def test_a_land_from_the_hand_after_a_targeted_sentence() -> None:
    assert (
        "may_choose_hidden(you(), cards_in(Zone::Hand, &you(), "
        "Filter::Types(Types::LAND))"
    ) in read(CARDS["broken bond"], "abilities")


def test_countering_the_spell_that_was_cast() -> None:
    assert "counter(Objects::TriggeredOn)" in read(
        CARDS["presence of the master"], "triggers"
    )


def test_the_target_player_loses() -> None:
    assert "lose_game(target_player())" in read(
        CARDS["door to nothingness"], "abilities"
    )


def test_a_mode_where_the_target_opponent_discards() -> None:
    assert (
        "Mode::new(&discard(target_player(), 2), &[TargetSpec::opponent()])"
    ) in read(CARDS["demonic pact"], "triggers")


def test_revealing_a_hand_and_discarding_its_nonland_cards() -> None:
    assert (
        "sequence(&[reveal(cards_in(Zone::Hand, &target_player(), Filter::Any)), "
        "Effect::DiscardCards(cards_in(Zone::Hand, &target_player(), "
        "Filter::Not(&Filter::Types(Types::LAND))))])"
    ) in read(CARDS["amnesia"], "abilities")


def test_an_unknown_recipient_is_refused() -> None:
    entry = copy.deepcopy(CARDS["leafkin avenger"])
    abilities_ = cast(list[Json], entry["abilities"])
    cast(Json, abilities_[1]["effect"])["target"] = {"type": "NoSuchKind"}
    with pytest.raises(Unsupported):
        read(entry, "abilities", 1)

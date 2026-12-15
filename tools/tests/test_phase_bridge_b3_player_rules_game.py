"""Translate the pinned Phase statics for players and shrouded permanents."""

import json
from pathlib import Path

import pytest

from vellum_tools import draft, phase_draft
from vellum_tools.phase_draft.build import Build

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b3_player_rules_game.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def static(name: str, **updates: object) -> str:
    return phase_draft.statics.static(CARDS[name] | updates, Build()).expression()


@pytest.mark.parametrize(
    "name,what",
    [
        ("Platinum Angel", "Player(PlayerRules::CANT_LOSE_GAME)"),
        ("True Believer", "Player(PlayerRules::SHROUD)"),
        ("Thought Devourer", "MaximumHandSize(HandSize::Plus(-4))"),
        ("Null Profusion", "MaximumHandSize(HandSize::Set(2))"),
    ],
)
def test_controller(name: str, what: str) -> None:
    assert static(name) == (
        "Ability::rule_change(&RuleChange { players: Players::You, "
        f"what: Governed::{what}, when: When::AsUsual }})"
    )


def test_opponents_share_the_sentence() -> None:
    assert static("Platinum Angel (opponents)") == (
        "Ability::rule_change(&RuleChange { players: Players::EachOpponent, "
        "what: Governed::Player(PlayerRules::CANT_WIN_GAME), "
        "when: When::AsUsual }).in_paragraph_before()"
    )


@pytest.mark.parametrize(
    "name,objects",
    [
        (
            "Fountain Watch",
            "permanents(Filter::AnyOf(&[Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]), Filter::All(&[Filter::Types(Types::ENCHANTMENT), Filter::Whose(&Players::You)])]))",
        ),
        (
            "Eladamri, Lord of Leaves",
            "Objects::Other(&permanents(Filter::Subtype(Subtype::Elf)))",
        ),
        ("Relic Ward", "Objects::AttachedTo"),
    ],
)
def test_permanent_shroud(name: str, objects: str) -> None:
    assert static(name) == (
        "Ability::static_ability(&LayerSpec { "
        f"affected: {objects}, condition: None, "
        "modifications: &[Modification::AddKeywords(Keywords::SHROUD)] })"
    )


@pytest.mark.parametrize(
    "name,kind",
    [
        ("Midnight Oil", "modification:EqualTo"),
        ("Cursed Rack", "affected:Player"),
    ],
)
def test_unread_count_or_chosen_player(name: str, kind: str) -> None:
    with pytest.raises(phase_draft.Unsupported) as error:
        static(name)
    assert error.value.node_kind == kind


def test_extra_field_is_not_discarded() -> None:
    with pytest.raises(phase_draft.Unsupported):
        static("True Believer", affected_zone="Hand")


def test_shroud_on_opponent_is_rejected() -> None:
    with pytest.raises(phase_draft.Unsupported) as error:
        static("True Believer", affected={"type": "Opponent"})
    assert error.value.node_kind == "affected:Opponent"


def test_both_game_restrictions_match_one_oracle_sentence() -> None:
    reading = draft.Reading(Build())
    for name in ("Platinum Angel", "Platinum Angel (opponents)"):
        raw = CARDS[name]
        reading.attempt(
            str(raw["description"]),
            lambda: [phase_draft.statics.static(raw, reading.build)],
        )
    assert reading.abilities == [
        draft.Candidate(
            "You can't lose the game and your opponents can't win the game.",
            draft.Ability(static("Platinum Angel")),
            following=(draft.Ability(static("Platinum Angel (opponents)")),),
        )
    ]
    assert reading.build.placed == 2

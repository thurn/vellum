"""Revealed library top: Phase's `RevealTopOfLibrary` static mode as
`Governed::Player(PlayerRules::TOP_CARD_REVEALED)`."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft.build import Build

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b3-player-rules.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def static(name: str, **changes: object) -> str:
    value = copy.deepcopy(CARDS[name])
    value.update(changes)
    return phase_draft.statics.static(value, Build()).expression()


def test_oracle_of_mul_daya_reveal_static() -> None:
    assert static("Oracle of Mul Daya") == (
        "Ability::rule_change(&RuleChange { players: Players::You, "
        "what: Governed::Player(PlayerRules::TOP_CARD_REVEALED), "
        "when: When::AsUsual })"
    )


def test_lantern_of_insight_all_players_reveal_static() -> None:
    assert static("Lantern of Insight") == (
        "Ability::rule_change(&RuleChange { players: Players::EachPlayer, "
        "what: Governed::Player(PlayerRules::TOP_CARD_REVEALED), "
        "when: When::AsUsual })"
    )


def test_courser_of_kruphix_reveal_static_reads_and_cast_from_zone_is_rejected() -> (
    None
):
    courser = copy.deepcopy(CARDS["Courser of Kruphix"])
    statics = cast(list[dict[str, object]], courser["static_abilities"])
    assert phase_draft.statics.static(statics[0], Build()).expression() == (
        "Ability::rule_change(&RuleChange { players: Players::You, "
        "what: Governed::Player(PlayerRules::TOP_CARD_REVEALED), "
        "when: When::AsUsual })"
    )
    abilities = cast(list[dict[str, object]], courser["abilities"])
    with pytest.raises(phase_draft.Unsupported):
        phase_draft.ability(abilities[0])


def test_unexpected_affected_target_is_rejected() -> None:
    with pytest.raises(phase_draft.Unsupported) as error:
        static("Oracle of Mul Daya", affected={"type": "Opponent"})
    assert error.value.node_kind == "affected:Opponent"

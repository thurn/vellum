"""Riot, unleash, ravenous and graft: Phase's keywords as Vellum's keyword abilities."""

import json
import re
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft.build import Build
from vellum_tools.phase_draft.node import Unsupported

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b6-entry-counters.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def build_of(name: str) -> Build:
    """The build of the card's face: its Oracle lines without reminder text, and whether its
    mana cost has {X}."""
    card = CARDS[name]
    text = card["oracle_text"]
    cost = card["mana_cost"]
    assert isinstance(text, str) and isinstance(cost, dict)
    lines = [re.sub(r" \(.*\)$", "", line) for line in text.splitlines()]
    return Build(oracle_lines=lines, has_x="X" in cost["shards"])


def keyword_of(name: str, keyword: str) -> object:
    keywords = CARDS[name]["keywords"]
    assert isinstance(keywords, list)
    for value in keywords:
        if value == keyword or (isinstance(value, dict) and keyword in value):
            return value if isinstance(value, dict) else {value: None}
    raise AssertionError(f"{name} has no {keyword}")


def read(
    name: str, keyword: str, build: Build | None = None
) -> tuple[str, list[str], str]:
    build = build or build_of(name)
    result = phase_draft.keywords.keyword(keyword_of(name, keyword), build)
    assert result is not None and not isinstance(result, str)
    return result.expression(), build.following, build.description


def test_riot_is_one_ability() -> None:
    assert read("Ghor-Clan Wrecker", "Riot") == ("Ability::riot()", [], "Riot")


def test_unleash_is_its_replacement_and_its_cant_block_rule() -> None:
    assert read("Dead Reveler", "Unleash") == (
        "Ability::UNLEASH[0]",
        ["Ability::UNLEASH[1]"],
        "Unleash",
    )


def test_ravenous_on_a_face_with_x() -> None:
    assert read("Jacked Rabbit", "Ravenous") == (
        "Ability::RAVENOUS[0]",
        ["Ability::RAVENOUS[1]"],
        "Ravenous",
    )


def test_ravenous_on_a_face_without_x_is_rejected() -> None:
    build = build_of("Jacked Rabbit")
    build.has_x = False
    with pytest.raises(Unsupported, match="without"):
        read("Jacked Rabbit", "Ravenous", build)


def test_graft_is_its_counters_and_its_move_trigger() -> None:
    assert read("Aquastrand Spider", "Graft") == (
        "Ability::graft(2)",
        ["Ability::graft_move()"],
        "Graft 2",
    )


def test_graft_beyond_vellums_largest_n_is_rejected() -> None:
    with pytest.raises(Unsupported, match="out of range"):
        phase_draft.keywords.keyword({"Graft": 11}, build_of("Aquastrand Spider"))


def test_riot_with_a_payload_is_rejected() -> None:
    with pytest.raises(Unsupported, match="payload"):
        phase_draft.keywords.keyword({"Riot": 1}, build_of("Ghor-Clan Wrecker"))

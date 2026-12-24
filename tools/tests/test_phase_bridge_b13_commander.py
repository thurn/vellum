"""The readers of abilities given to commander creatures (`bridge/b13_commander.py`), fed
Phase's own JSON for each card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-commander.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def entry_of(card: str) -> dict[str, object]:
    return copy.deepcopy(CARDS[card])


def build_of(entry: dict[str, object]) -> Build:
    return Build(
        oracle_lines=str(entry["oracle_text"]).split("\n"),
        card_type=entry["card_type"],
    )


def nodes(entry: dict[str, object], field: str) -> list[dict[str, object]]:
    value = entry[field]
    assert isinstance(value, list)
    return value


def static(card: str, index: int = 0) -> str:
    entry = entry_of(card)
    node = nodes(entry, "static_abilities")[index]
    return phase_draft.statics.static(node, build_of(entry)).expression()


def test_commander_creatures_you_own() -> None:
    drafted = static("bloodsworn steward")
    assert "Filter::Commander" in drafted
    assert drafted.startswith(
        "Ability::static_ability(&LayerSpec { affected: permanents(Filter::All(&["
        "Filter::Types(Types::CREATURE), Filter::Whose(&Players::You), "
        "Filter::Commander]))"
    )


def test_a_quoted_static_ability_is_granted() -> None:
    # The drafter reshapes Phase's nodes before any reader sees them.
    raw = entry_of("criminal past")
    lines = str(raw["oracle_text"]).split("\n")
    entry = shapes.card(raw, lines, render_diff.Context(()))
    build = build_of(raw)
    drafted = phase_draft.statics.static(nodes(entry, "static_abilities")[0], build)
    assert "Modification::grant(0)" in drafted.expression()
    assert len(build.grants) == 1


def test_an_unknown_zone_filter_is_refused() -> None:
    entry = entry_of("bloodsworn steward")
    node = copy.deepcopy(nodes(entry, "static_abilities")[0])
    affected = node["affected"]
    assert isinstance(affected, dict)
    affected["properties"] = [{"type": "IsRingBearer"}]
    with pytest.raises(Unsupported):
        phase_draft.statics.static(node, build_of(entry))

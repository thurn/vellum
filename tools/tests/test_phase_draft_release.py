"""Phase's published card shapes and the expressions their printed clauses require."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft

Json = card_store.Json

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-draft-release.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text())


def proposal(name: str, entry: Json) -> draft.Draft:
    face = {
        "name": name,
        "type_line": CARDS[name]["type_line"],
        "oracle_text": entry["oracle_text"],
    }
    record: Json = {"name": name, "layout": "normal", "faces": [face]}
    return draft.compose(record, entry, tuple)


@pytest.mark.parametrize("name", CARDS)
def test_release_expression(name: str) -> None:
    case = CARDS[name]
    result = proposal(name, cast(Json, case["phase"]))
    assert result.complete, result.unresolved
    assert result.expression == case["expression"]


@pytest.mark.parametrize(
    "name,field",
    [
        ("Lurching Rotbeast", "keywords"),
        ("Neurok Hoversail", "abilities"),
        ("Scarwood Treefolk", "replacements"),
        ("Stone Calendar", "static_abilities"),
        ("Slith Predator", "triggers"),
        ("Brute Suit", "keywords"),
    ],
)
def test_extra_field_still_blocks_the_draft(name: str, field: str) -> None:
    entry = cast(Json, CARDS[name]["phase"])
    nodes = cast(list[Json], entry[field])
    changed = [
        {**node, "unknown_restriction": True} if isinstance(node, dict) else node
        for node in nodes
    ]
    assert not proposal(name, {**entry, field: changed}).complete


def test_a_crew_limit_cannot_be_lost() -> None:
    name = "Brute Suit"
    entry = cast(Json, CARDS[name]["phase"])
    limited = {"Crew": {"power": 1, "once_per_turn": True}}
    assert not proposal(name, {**entry, "keywords": ["Vigilance", limited]}).complete


def test_the_stat_must_belong_to_the_target() -> None:
    name = "Soul's Might"
    entry = cast(Json, CARDS[name]["phase"])
    spell = cast(list[Json], entry["abilities"])[0]
    effect = cast(Json, spell["effect"])
    count = {"type": "Ref", "qty": {"type": "Power", "scope": {"type": "Source"}}}
    changed = {**spell, "effect": {**effect, "count": count}}
    assert not proposal(name, {**entry, "abilities": [changed]}).complete

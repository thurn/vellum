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


def test_combat_roles_with_different_restrictions_do_not_merge() -> None:
    name = "Puncturing Light"
    entry = cast(Json, CARDS[name]["phase"])
    spell = cast(list[Json], entry["abilities"])[0]
    effect = cast(Json, spell["effect"])
    target = cast(Json, effect["target"])
    first, second = cast(list[Json], target["filters"])
    changed = {**target, "filters": [first, {**second, "controller": "You"}]}
    altered = {**spell, "effect": {**effect, "target": changed}}
    assert not proposal(name, {**entry, "abilities": [altered]}).complete


def test_colorless_requires_zero_colors() -> None:
    name = "Kozilek's Sentinel"
    entry = cast(Json, CARDS[name]["phase"])
    trigger = cast(list[Json], entry["triggers"])[0]
    spell = cast(Json, trigger["valid_card"])
    one = {"type": "ColorCount", "comparator": "EQ", "count": 1}
    changed = {**trigger, "valid_card": {**spell, "properties": [one]}}
    assert not proposal(name, {**entry, "triggers": [changed]}).complete


def test_loyalty_timing_does_not_hide_an_extra_limit() -> None:
    name = "Kiora, Behemoth Beckoner"
    entry = cast(Json, CARDS[name]["phase"])
    ability = cast(list[Json], entry["abilities"])[0]
    limits = [{"type": "AsSorcery"}, {"type": "UnknownRestriction"}]
    changed = {**ability, "activation_restrictions": limits}
    assert not proposal(name, {**entry, "abilities": [changed]}).complete

"""Decayed and enlist, read from Phase's JSON for Jadar, Ghoulcaller of Nephalia,
Coalition Skyknight and Rot-Curse Rakshasa."""

import json
import re
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, phase_draft
from vellum_tools.phase_draft.build import Ability, Build
from vellum_tools.phase_draft.effects import effect
from vellum_tools.phase_draft.keywords import keyword
from vellum_tools.phase_draft.node import Node
from vellum_tools.phase_draft.registry import KEYWORDS, PROPERTIES
from vellum_tools.phase_draft.targets import filter_of

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b6_decayed_enlist.json"
)


@pytest.fixture
def phase() -> dict[str, card_store.Json]:
    return cast(dict[str, card_store.Json], json.loads(FIXTURE.read_text()))


def printed(card: card_store.Json) -> Build:
    """A build of the card's Oracle lines without reminder text, as `draft` makes one."""
    text = cast(str, card["oracle_text"])
    return Build(
        oracle_lines=[re.sub(r"\s*\(.*\)", "", line) for line in text.splitlines()]
    )


def entry(card: card_store.Json, name: str) -> object:
    return next(
        k
        for k in cast(list[object], card["keywords"])
        if k == name or isinstance(k, dict) and name in k
    )


def test_keywords_and_property_are_registered() -> None:
    assert "Decayed" in KEYWORDS and "Enlist" in KEYWORDS
    assert "WithKeyword" in PROPERTIES and "WithoutKeyword" in PROPERTIES


def test_coalition_skyknight_has_enlist(phase: dict[str, card_store.Json]) -> None:
    skyknight = phase["coalition_skyknight"]
    build = printed(skyknight)
    drafted = keyword(entry(skyknight, "Enlist"), build)
    assert isinstance(drafted, Ability)
    assert drafted.expression() == "Ability::enlist()"
    assert build.description == "Enlist"


def test_rot_curse_rakshasa_has_decayed_flag_and_triggers(
    phase: dict[str, card_store.Json],
) -> None:
    rakshasa = phase["rot_curse_rakshasa"]
    build = printed(rakshasa)
    drafted = keyword(entry(rakshasa, "Decayed"), build)
    assert build.flags == ["Keywords::DECAYED"]
    assert isinstance(drafted, Ability)
    assert drafted.expression() == "Ability::decayed(1)"
    assert build.following == ["Ability::decayed_sacrifice()"]
    assert build.description == "Decayed"


def test_decayed_links_to_the_sacrifice_after_other_abilities() -> None:
    build = Build(oracle_lines=["Decayed"], placed=2)
    drafted = keyword("Decayed", build)
    assert isinstance(drafted, Ability)
    assert drafted.expression() == "Ability::decayed(3)"
    assert build.following == ["Ability::decayed_sacrifice()"]
    with pytest.raises(phase_draft.Unsupported) as raised:
        keyword("Decayed", Build(oracle_lines=["Decayed"], placed=7))
    assert raised.value.node_kind == "keyword:Decayed"


def test_jadar_with_keyword_decayed_filter(phase: dict[str, card_store.Json]) -> None:
    jadar = phase["jadar"]
    trigger = cast(list[card_store.Json], jadar["triggers"])[0]
    execute = cast(card_store.Json, trigger["execute"])
    condition = cast(card_store.Json, execute["condition"])
    lhs = cast(card_store.Json, condition["lhs"])
    qty = cast(card_store.Json, lhs["qty"])
    node = Node(qty["filter"], "filter")
    assert node.take("type") == "Typed"
    assert filter_of(node, Build()) == (
        "Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Whose(&Players::You), Filter::Keywords(Keywords::DECAYED)])"
    )
    node.finish()


def test_jadar_creates_decayed_zombie_token(phase: dict[str, card_store.Json]) -> None:
    jadar = phase["jadar"]
    trigger = cast(list[card_store.Json], jadar["triggers"])[0]
    execute = cast(card_store.Json, trigger["execute"])
    build = Build(description=cast(str, trigger["description"]))
    assert (
        effect(Node(execute["effect"], "effect"), build, None)
        == "create_tokens(you(), &ZOMBIE_DECAYED, 1)"
    )
    assert "use crate::tokens::ZOMBIE_DECAYED;" in build.uses
    assert "&ZOMBIE_DECAYED" in build.creating


def test_enlist_with_a_parameter_is_rejected() -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        keyword({"Enlist": 1}, Build(oracle_lines=["Enlist"]))
    assert raised.value.node_kind == "keyword:Enlist"


def test_decayed_with_a_parameter_is_rejected() -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        keyword({"Decayed": 1}, Build(oracle_lines=["Decayed"]))
    assert raised.value.node_kind == "keyword:Decayed"


def target_filter(card: card_store.Json) -> Node:
    ability = cast(list[card_store.Json], card["abilities"])[0]
    effect_json = cast(card_store.Json, ability["effect"])
    node = Node(effect_json["target"], "filter")
    assert node.take("type") == "Typed"
    return node


def test_pierce_the_sky_target_with_flying(phase: dict[str, card_store.Json]) -> None:
    assert filter_of(target_filter(phase["pierce_the_sky"]), Build()) == (
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Keywords(Keywords::FLYING)])"
    )


def test_roast_target_without_flying(phase: dict[str, card_store.Json]) -> None:
    assert filter_of(target_filter(phase["roast"]), Build()) == (
        "Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Not(&Filter::Keywords(Keywords::FLYING))])"
    )


def keyword_filter(kind: str, value: object) -> Node:
    node = Node(
        {
            "type": "Typed",
            "type_filters": ["Creature"],
            "controller": "You",
            "properties": [{"type": kind, "value": value}],
        },
        "filter",
    )
    assert node.take("type") == "Typed"
    return node


@pytest.mark.parametrize(
    ("value", "constant"),
    [
        ("Horsemanship", "HORSEMANSHIP"),
        ("Defender", "DEFENDER"),
        ("FirstStrike", "FIRST_STRIKE"),
        ({"Landwalk": "Island"}, "ISLANDWALK"),
    ],
)
def test_keyword_names_map_to_constants(value: object, constant: str) -> None:
    drafted = filter_of(keyword_filter("WithKeyword", value), Build())
    assert drafted.endswith(f"Filter::Keywords(Keywords::{constant})])")


@pytest.mark.parametrize(
    ("kind", "value"),
    [
        ("WithKeyword", "Cascade"),
        ("WithoutKeyword", "Cascade"),
        ("WithKeyword", {"Partner": {"type": "DoctorsCompanion"}}),
        ("WithoutKeyword", {"Landwalk": "Wastes"}),
    ],
)
def test_keyword_without_constant_is_rejected(kind: str, value: object) -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        filter_of(keyword_filter(kind, value), Build())
    assert raised.value.node_kind == f"target_property:{kind}.value"


def test_decayed_zombie_with_wrong_stats_is_rejected() -> None:
    with pytest.raises(phase_draft.Unsupported):
        effect(
            Node(
                {
                    "type": "Token",
                    "name": "Zombie",
                    "power": {"type": "Fixed", "value": 3},
                    "toughness": {"type": "Fixed", "value": 3},
                    "types": ["Creature", "Zombie"],
                    "colors": ["Black"],
                    "keywords": ["Decayed"],
                    "tapped": False,
                    "count": {"type": "Fixed", "value": 1},
                    "owner": {"type": "Controller"},
                    "enters_attacking": False,
                },
                "effect",
            ),
            Build(),
            None,
        )

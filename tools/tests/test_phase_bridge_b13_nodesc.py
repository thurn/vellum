"""Drop the abilities Phase lists without text beside the keyword that stands for them."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-nodesc.json"


@pytest.fixture(scope="module")
def phase() -> dict[str, Json]:
    return cast(dict[str, Json], json.loads(FIXTURE.read_text(encoding="utf-8")))


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], False)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    return draft.phase_candidates(entry, oracle, context, set())


def missing(drafted: draft.PhaseCandidates) -> list[str]:
    return [
        clause.reason
        for clause in drafted.rejected
        if "missing description" in clause.reason
    ]


def keyword_abilities(entry: Json) -> list[str]:
    return [
        ability.builder
        for candidate in candidates(entry).abilities
        if candidate.keyword
        for ability in (candidate.ability, *candidate.following)
    ]


@pytest.mark.parametrize(
    ("card", "abilities"),
    (
        (
            "archfiend of sorrows",
            [
                'Ability::unearth(mana("{3}{B}{B}"), $INDEX)',
                "Ability::unearth_exile()",
            ],
        ),
        (
            "durkwood baloth",
            [
                'Ability::suspend(5, mana("{G}"))',
                "SUSPEND_UPKEEP",
                "SUSPEND_CAST",
            ],
        ),
        (
            "briarblade adept",
            [
                'Ability::encore(mana("{3}{B}"), &for_each_player(each_opponent(), '
                "&sequence(&Ability::encore_steps($INDEX))))",
                "Ability::encore_sacrifice()",
            ],
        ),
        (
            "leech gauntlet",
            [
                'Ability::reconfigure_attach(mana("{4}"))',
                'Ability::reconfigure_unattach(mana("{4}"))',
            ],
        ),
    ),
)
def test_the_keyword_writes_the_ability_phase_lists_again(
    phase: dict[str, Json], card: str, abilities: list[str]
) -> None:
    drafted = candidates(phase[card])
    assert missing(drafted) == []
    assert keyword_abilities(phase[card]) == abilities


def test_changeling_drops_its_static(phase: dict[str, Json]) -> None:
    drafted = candidates(phase["firdoch core"])
    assert missing(drafted) == []
    assert "changeling" in drafted.keywords


@pytest.mark.parametrize(
    "card",
    ("archfiend of sorrows", "durkwood baloth", "briarblade adept"),
)
def test_a_node_that_differs_from_its_keyword_stays(
    phase: dict[str, Json], card: str
) -> None:
    entry = phase[card]
    abilities = cast(list[Json], entry["abilities"])
    changed = [
        (
            {**ability, "activation_zone": "Battlefield"}
            if ability.get("description") is None
            else ability
        )
        for ability in abilities
    ]
    assert missing(candidates({**entry, "abilities": changed}))

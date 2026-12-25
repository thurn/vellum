"""A color or type chosen as an ability resolves (`bridge/b15_set_chosen.py`), fed Phase's
own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b15-set-chosen.json"
LAND = "Filter::Types(Types::LAND)"
YOUR_LAND = f"Filter::All(&[{LAND}, Filter::Whose(&Players::You)])"


@pytest.fixture
def cards() -> dict[str, Json]:
    return cast(dict[str, Json], json.loads(FIXTURE.read_text(encoding="utf-8")))


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], False)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    return draft.phase_candidates(copy.deepcopy(entry), oracle, context, set())


def refusals(entry: Json) -> list[str]:
    return [clause.node_kind or clause.reason for clause in candidates(entry).rejected]


def chosen(kind: str, replaces: str) -> str:
    return f"Modification::Chosen {{ kind: ChosenKind::{kind}, set: {replaces} }}"


@pytest.mark.parametrize(
    ("card", "expected"),
    (
        (
            "distorting lens",
            f"modify(target(), &[{chosen('Color', 'true')}], Duration::EndOfTurn)",
        ),
        (
            "mistform dreamer",
            f"modify(this(), &[{chosen('CreatureType', 'true')}], Duration::EndOfTurn)",
        ),
        (
            "grixis illusionist",
            f"modify(target(), &[{chosen('BasicLandType', 'true')}], "
            "Duration::EndOfTurn)",
        ),
        (
            "navigator's compass",
            f"modify(target(), &[{chosen('BasicLandType', 'false')}], "
            "Duration::EndOfTurn)",
        ),
        (
            "proteus machine",
            f"modify(this(), &[{chosen('CreatureType', 'true')}], "
            "Duration::Indefinite)",
        ),
        (
            "terraformer",
            "sequence(&[choose_value(you(), ChosenKind::BasicLandType), "
            f"modify(permanents({YOUR_LAND}), "
            f"&[{chosen('BasicLandType', 'true')}], Duration::EndOfTurn)])",
        ),
        (
            "puca's eye",
            "draw(you(), 1) choose_value(you(), ChosenKind::Color) "
            f"modify(this(), &[{chosen('Color', 'true')}], Duration::Indefinite)",
        ),
    ),
)
def test_a_value_chosen_on_resolution(
    cards: dict[str, Json], card: str, expected: str
) -> None:
    assert refusals(cards[card]) == []
    drafted = [" ".join(a.ability.effects) for a in candidates(cards[card]).abilities]
    assert expected in drafted


def test_a_granted_ability_adds_the_chosen_type(cards: dict[str, Json]) -> None:
    entry = cards["mistform sliver"]
    assert refusals(entry) == []
    assert chosen("CreatureType", "false") in repr(candidates(entry))


@pytest.mark.parametrize(
    ("card", "node_kind"),
    (
        # A spell on the stack has no color that changes until end of turn.
        ("blind seer", "modification:AddChosenColor@spell"),
        # "The color or colors of your choice" is a choice of several.
        ("swirling spriggan", "modification:AddChosenColor"),
    ),
)
def test_a_neighbouring_shape_is_refused(
    cards: dict[str, Json], card: str, node_kind: str
) -> None:
    assert node_kind in refusals(cards[card])


def test_a_choice_that_an_unknown_link_reads_is_refused(cards: dict[str, Json]) -> None:
    entry = copy.deepcopy(cards["distorting lens"])
    ability = cast(list[Json], entry["abilities"])[0]
    change = cast(Json, cast(Json, ability["sub_ability"])["effect"])
    static = cast(list[Json], change["static_abilities"])[0]
    cast(list[Json], static["modifications"])[0]["type"] = "NoSuchKind"
    assert refusals(entry) != []

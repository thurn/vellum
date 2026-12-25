"""A target that is chosen first and used later (`bridge/b15_choose_target.py`), fed
Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b15-choose-target.json"
)
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], False)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    return draft.phase_candidates(copy.deepcopy(entry), oracle, context, set())


def refusals(entry: Json) -> list[str]:
    return [clause.node_kind or clause.reason for clause in candidates(entry).rejected]


def last_ability(card: str) -> tuple[tuple[str, ...], tuple[str, ...]]:
    """The targets and effects of the card's `TargetOnly` ability."""
    assert refusals(CARDS[card]) == []
    changes = ("destroy(", "modify(target(), &[Modification::ModifyPt")
    for each in candidates(CARDS[card]).abilities:
        words = " ".join(each.ability.effects)
        if each.ability.targets and not words.startswith(changes):
            return each.ability.targets, each.ability.effects
    raise AssertionError(card)


@pytest.mark.parametrize(
    ("card", "targets", "effects"),
    (
        (
            "loran of the third path",
            ("TargetSpec::opponent()",),
            ("draw(you(), 1)", "draw(target_player(), 1)"),
        ),
        (
            "golem artisan",
            (
                "TargetSpec::one(TargetKind::Permanent, Filter::All(&["
                "Filter::Types(Types::ARTIFACT), Filter::Types(Types::CREATURE)]))",
            ),
            (
                "modify_by_choice(target(), &["
                "Modification::AddKeywords(Keywords::FLYING), "
                "Modification::AddKeywords(Keywords::TRAMPLE), "
                "Modification::AddKeywords(Keywords::HASTE)], Duration::EndOfTurn)",
            ),
        ),
        (
            "cauldron haze",
            ("TargetSpec::creature().range(0, u8::MAX)",),
            ("modify(target(), &[Modification::grant(0)], Duration::EndOfTurn)",),
        ),
        (
            "nature's panoply",
            ("TargetSpec::creature().range(0, u8::MAX)",),
            ("add_counters(target(), CounterKind::PlusOne, 1)",),
        ),
    ),
)
def test_the_readers_say_the_vocabulary(
    card: str, targets: tuple[str, ...], effects: tuple[str, ...]
) -> None:
    assert last_ability(card) == (targets, effects)


def test_a_choice_of_an_unknown_kind_is_refused() -> None:
    entry = copy.deepcopy(CARDS["golem artisan"])
    ability = cast(list[Json], entry["abilities"])[1]
    choice = cast(Json, cast(Json, ability["sub_ability"])["effect"])
    branch = cast(Json, cast(list[Json], choice["branches"])[0]["effect"])
    static = cast(list[Json], branch["static_abilities"])[0]
    cast(list[Json], static["modifications"])[0]["type"] = "NoSuchKind"
    assert refusals(entry) != []

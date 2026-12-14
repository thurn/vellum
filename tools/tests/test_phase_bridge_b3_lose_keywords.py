"""Losing keywords: Phase's `RemoveKeyword` as `Modification::LoseKeywords`, and the
"can't have or gain" Phase drops as `Modification::CantHaveKeywords`."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools.phase_draft import registry, statics
from vellum_tools.phase_draft.build import Build
from vellum_tools.phase_draft.node import Node, Unsupported

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b3_lose_keywords.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())

LOSE_FIRST_STRIKE = "Modification::LoseKeywords(Keywords::FIRST_STRIKE)"


def effect_of(name: str) -> dict[str, object]:
    """The `GenericEffect` of the card's first activated ability."""
    abilities = CARDS[name]["abilities"]
    assert isinstance(abilities, list)
    return copy.deepcopy(abilities[0]["effect"])


def grant_of(effect: dict[str, object]) -> dict[str, object]:
    statics_ = effect["static_abilities"]
    assert isinstance(statics_, list)
    return statics_[0]


def folded(grant: dict[str, object]) -> list[str]:
    """The modifications of a continuous effect, folded with its description."""
    modifications = grant["modifications"]
    description = grant["description"]
    assert isinstance(modifications, list) and isinstance(description, str)
    return statics.modifications(copy.deepcopy(modifications), Build(), description)


def test_shadowspear_loses_hexproof_and_indestructible_as_one_part() -> None:
    assert folded(grant_of(effect_of("Shadowspear"))) == [
        "Modification::LoseKeywords(Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE))"
    ]


def test_shadowspear_draws_a_modify_until_end_of_turn() -> None:
    effect = effect_of("Shadowspear")
    drafted = statics.generic_effect(
        Node({"static_abilities": effect["static_abilities"]}, "effect"),
        Build(),
        effect["duration"],
    )
    assert drafted.startswith("modify(")
    assert "LoseKeywords(Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE))" in drafted
    assert "CantHaveKeywords" not in drafted


def test_archetype_loses_first_strike_and_cant_have_it() -> None:
    statics_ = CARDS["Archetype of Courage"]["static_abilities"]
    assert isinstance(statics_, list)
    assert folded(statics_[1]) == [
        LOSE_FIRST_STRIKE,
        "Modification::CantHaveKeywords(Keywords::FIRST_STRIKE)",
    ]


def test_only_the_exact_wording_adds_cant_have() -> None:
    statics_ = CARDS["Archetype of Courage"]["static_abilities"]
    assert isinstance(statics_, list)
    grant = copy.deepcopy(statics_[1])
    grant["description"] = (
        "Creatures your opponents control lose first strike and can't have or gain flying."
    )
    assert folded(grant) == [LOSE_FIRST_STRIKE]


def test_other_modifications_keep_their_places() -> None:
    assert registry.MODIFICATION_FOLDS
    for fold in registry.MODIFICATION_FOLDS:
        assert fold(["A", LOSE_FIRST_STRIKE, "B"], "") == ["A", LOSE_FIRST_STRIKE, "B"]
        assert fold(["A", "B"], "") == ["A", "B"]


def test_losing_protection_from_a_color_is_refused() -> None:
    grant = grant_of(effect_of("Cephalid Snitch"))
    with pytest.raises(Unsupported) as refused:
        folded(grant)
    assert refused.value.node_kind == "RemoveKeyword:Protection"

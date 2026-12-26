"""The spellings that the card table refuses, rewritten on the assembled face
(`phase_draft.engine_forms`)."""

from __future__ import annotations

import pytest

from vellum_tools.phase_draft.delayed import placed
from vellum_tools.phase_draft.engine_forms import respelled


@pytest.mark.parametrize(
    ("written", "read"),
    [
        (
            "destroy(permanents(Filter::All(&[Filter::Types(Types::LAND), "
            "Filter::Whose(&target_player())])))",
            "destroy(permanents_controlled_by(&target_player(), "
            "Filter::Types(Types::LAND)))",
        ),
        (
            "permanents(Filter::Whose(&Players::ThatPlayer))",
            "permanents_controlled_by(&Players::ThatPlayer, Filter::Any)",
        ),
        (
            "Amount::Times(2, &Amount::Count(&permanents(Filter::All(&["
            "Filter::Types(Types::CREATURE), Filter::Whose(&nth_target_player(1)), "
            "Filter::Not(&Filter::Types(Types::ARTIFACT))]))))",
            "Amount::Times(2, &Amount::Count(&permanents_controlled_by("
            "&nth_target_player(1), Filter::All(&[Filter::Types(Types::CREATURE), "
            "Filter::Not(&Filter::Types(Types::ARTIFACT))]))))",
        ),
    ],
)
def test_the_permanents_a_resolution_names_the_player_of(
    written: str, read: str
) -> None:
    assert respelled(written) == read
    assert placed([written], []) == [read]


@pytest.mark.parametrize(
    "expression",
    [
        # A player known outside a resolution.
        "permanents(Filter::All(&[Filter::Types(Types::LAND), "
        "Filter::Whose(&Players::You)]))",
        # A target's filter, which is read with the player the trigger carries.
        "TargetSpec::one(TargetKind::Permanent, Filter::Whose(&Players::ThatPlayer))",
        # One of two alternatives, which no set of one player's permanents says.
        "permanents(Filter::AnyOf(&[Filter::Types(Types::LAND), "
        "Filter::Whose(&target_player())]))",
        "permanents_controlled_by(&target_player(), Filter::Types(Types::LAND))",
    ],
)
def test_other_sets_keep_their_spelling(expression: str) -> None:
    assert respelled(expression) == expression

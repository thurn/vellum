"""Blocking restrictions: Phase's `CantBeBlockedBy` and `CantBeBlockedExceptBy` static modes
as `Governed::BlockedBy` rule changes."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft.build import Build

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b3-blocked-by.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def static(name: str, **changes: object) -> str:
    value = copy.deepcopy(CARDS[name])
    value.update(changes)
    return phase_draft.statics.static(value, Build()).expression()


def test_juggernaut_cant_be_blocked_by_walls() -> None:
    assert static("Juggernaut") == (
        "Ability::rule_change(&blocked_by(Objects::This, "
        "BlockedBy::Matching(&Filter::Subtype(Subtype::Wall))))"
    )


def test_questing_beast_cant_be_blocked_by_power_two_or_less() -> None:
    assert static("Questing Beast") == (
        "Ability::rule_change(&blocked_by(Objects::This, "
        "BlockedBy::Matching(&Filter::PowerAtMost(2))))"
    )


def test_charging_rhino_reads_its_count_from_the_description() -> None:
    assert static("Charging Rhino") == (
        "Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtMost(1)))"
    )


def test_an_empty_filter_with_other_words_is_rejected() -> None:
    with pytest.raises(phase_draft.Unsupported) as error:
        static("Charging Rhino", description="~ can't be blocked by more creatures.")
    assert error.value.node_kind == "CantBeBlockedBy:empty-filter"


def test_except_by_reads_whitelisted_free_text() -> None:
    rangers = CARDS["Treetop Rangers"]["effect"]["static_abilities"][0]  # type: ignore[index]
    value = copy.deepcopy(rangers)
    assert phase_draft.statics.static(value, Build()).expression() == (
        "Ability::rule_change(&blocked_by(Objects::This, "
        "BlockedBy::OnlyMatching(&Filter::Keywords(Keywords::FLYING))))"
    )
    value = copy.deepcopy(rangers)
    value["mode"] = {"CantBeBlockedExceptBy": {"filter": "three or more creatures"}}
    assert phase_draft.statics.static(value, Build()).expression() == (
        "Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtLeast(3)))"
    )
    value = copy.deepcopy(rangers)
    value["mode"] = {"CantBeBlockedExceptBy": {"filter": "Walls"}}
    with pytest.raises(phase_draft.Unsupported) as error:
        phase_draft.statics.static(value, Build())
    assert error.value.node_kind == "CantBeBlockedExceptBy:free-text"


def test_treetop_rangers_spell_wrapped_shape_stays_rejected() -> None:
    with pytest.raises(phase_draft.Unsupported):
        phase_draft.ability(copy.deepcopy(CARDS["Treetop Rangers"]))

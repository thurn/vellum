"""The reader of a play permission that lasts until the end of its controller's next turn
(`bridge/b8_next_turn.py`), fed Phase's own JSON for Alania's Pathmaker."""

import copy
import json
from pathlib import Path
from typing import Any, cast

import pytest

from vellum_tools import phase_draft

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b8-next-turn.json"


def trigger(card: str) -> dict[str, Any]:
    """A copy of the card's one triggered ability."""
    cards = cast(dict[str, dict[str, Any]], json.loads(FIXTURE.read_text()))
    return copy.deepcopy(cards[card]["triggers"][0])


def test_reads_a_permission_until_the_end_of_your_next_turn() -> None:
    drafted = phase_draft.triggered(trigger("alania's pathmaker")).expression()
    assert drafted == (
        "when_enters(&sequence(&[exile(top_of_library(&you(), 1)), "
        "permit_cast(you(), those(), Duration::EndOfYourNextTurn, "
        "CastTerms::PLAIN.played())]))"
    )


def test_rejects_the_tag_on_a_permission_that_ends_as_the_turn_begins() -> None:
    value = trigger("alania's pathmaker")
    value["description"] = (
        "When this creature enters, exile the top card of your library. "
        "Until your next turn, you may play that card."
    )
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.triggered(value)
    assert raised.value.node_kind == "GrantCastingPermission.duration"


def test_rejects_a_scope_that_ends_with_this_turn() -> None:
    value = trigger("alania's pathmaker")
    value["execute"]["sub_ability"]["duration"] = "UntilEndOfTurn"
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.triggered(value)
    assert raised.value.node_kind == "GrantCastingPermission.duration"

"""Phase's `MayChooseNotToUntap` static mode as the rule change `MAY_STAY_TAPPED`."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft.build import Build

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b3_keep_tapped.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def static(name: str) -> str:
    value = copy.deepcopy(CARDS[name])
    return phase_draft.statics.static(value, Build()).expression()


@pytest.mark.parametrize("name", ["Amber Prison", "Rubinia Soulsinger"])
def test_the_permanent_itself_may_stay_tapped(name: str) -> None:
    assert static(name) == "Ability::rule_change(&MAY_STAY_TAPPED)"


def test_each_artifact_you_control_is_rejected() -> None:
    with pytest.raises(phase_draft.Unsupported) as error:
        static("Each artifact you control")
    assert error.value.node_kind == "MayChooseNotToUntap:affected:Typed"

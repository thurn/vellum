"""The `agree` step of `just card ingest` rejects a draft whose ability differs in value from
an audited card's ability with the same text, with `vellum_scenario same` faked."""

from __future__ import annotations

import json
import subprocess
from pathlib import Path

import pytest

from vellum_tools import card_check, draft, paths
from vellum_tools.card_ingest.driver import Card
from vellum_tools.card_ingest.report import Report
from vellum_tools.card_ingest.steps import agree

# The drafts whose first ability the fake `same` says differs from the audited one.
DIFFERENT = {("Wrong Elf", 0)}


def card(name: str, *audits: draft.Audit) -> Card:
    return Card(
        name,
        Path(f"{name}.rs"),
        "cards_1993",
        draft.Draft("Printed::Elf.card()", audits=audits),
        {"name": name},
    )


@pytest.fixture
def ran(monkeypatch: pytest.MonkeyPatch) -> list[list[card_check.Json]]:
    """Each list of pairs the fake `same` was given."""
    given: list[list[card_check.Json]] = []

    def same(
        args: list[str], cwd: Path = paths.ENGINE
    ) -> subprocess.CompletedProcess[str]:
        assert args[-2] == "same"
        pairs = json.loads(Path(args[-1]).read_text())
        given.append(pairs)
        out = "".join(
            json.dumps(
                {
                    **pair,
                    "same": (pair["card"], pair["ability"]) not in DIFFERENT,
                    "draft_debug": "Ability { cost: 1 }",
                    "audited_debug": "Ability { cost: 2 }",
                }
            )
            + "\n"
            for pair in pairs
        )
        return subprocess.CompletedProcess[str](args, 0, out, "")

    monkeypatch.setattr(card_check, "command", same)
    return given


TAP = "{t}: add {g}."


def test_a_draft_that_disagrees_with_an_audited_card_is_rejected(
    ran: list[list[card_check.Json]],
) -> None:
    right = card("Right Elf", draft.Audit(0, "Llanowar Elves", TAP))
    wrong = card("Wrong Elf", draft.Audit(0, "Llanowar Elves", TAP))
    plain = card("Plain Elf")
    report = Report(["cards_1993"])
    passed = agree.STEP.run([right, wrong, plain], report, measure=False)
    assert passed == [right, plain]
    # Every pair goes to one process.
    assert ran == [
        [
            {"card": "Right Elf", "ability": 0, "audited": "Llanowar Elves"},
            {"card": "Wrong Elf", "ability": 0, "audited": "Llanowar Elves"},
        ]
    ]
    (failure,) = report.failures["Wrong Elf"]
    assert failure["outcome"] == "disagrees"
    assert failure["bucket"] == f"disagrees:{TAP}"
    assert "Ability { cost: 1 }" in str(failure["detail"])
    assert "Llanowar Elves: Ability { cost: 2 }" in str(failure["detail"])


def test_no_audits_runs_nothing(ran: list[list[card_check.Json]]) -> None:
    plain = card("Plain Elf")
    assert agree.STEP.run([plain], Report(["cards_1993"]), measure=False) == [plain]
    assert ran == []


def test_a_contextual_clause_is_not_compared(
    ran: list[list[card_check.Json]], monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setitem(agree.CONTEXTUAL, TAP, "names a different object per card")
    wrong = card("Wrong Elf", draft.Audit(0, "Llanowar Elves", TAP))
    assert agree.STEP.run([wrong], Report(["cards_1993"]), measure=False) == [wrong]
    assert ran == []

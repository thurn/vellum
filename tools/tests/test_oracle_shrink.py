"""The shrinker keeps only edits that reproduce the original disagreement."""

from __future__ import annotations

import pytest

from vellum_tools import oracle_shrink as shrink
from vellum_tools.oracle_shrink_command import Check, parse_check


def test_keeps_one_permanent_and_one_action() -> None:
    batches: list[list[shrink.Edit]] = []

    def play(edits: list[shrink.Edit]) -> list[shrink.Verdict]:
        batches.append(edits)
        return [
            (
                shrink.Verdict("disagreement", "wrong life", signature="life")
                if edit.actions >= 1 and 17 not in edit.omitted[0]
                else shrink.Verdict("pass", "matched")
            )
            for edit in edits
        ]

    edit, verdict = shrink.shrink(24, [40, 22, 10], play, 256)

    assert edit.actions == 1
    assert set(range(40)).difference(edit.omitted[0]) == {17}
    assert list(map(len, edit.omitted[1:])) == [22, 10]
    assert verdict.message == "wrong life"
    assert len(batches) <= 5
    assert len(batches[0]) == 25


def test_uses_at_most_twelve_oracle_rounds() -> None:
    rounds = 0

    def play(edits: list[shrink.Edit]) -> list[shrink.Verdict]:
        nonlocal rounds
        rounds += 1
        return [
            (
                shrink.Verdict("disagreement", "wrong life", signature="life")
                if len(edit.omitted[0]) == rounds - 1
                else shrink.Verdict("pass", "matched")
            )
            for edit in edits
        ]

    edit, _ = shrink.shrink(0, [40, 0, 0], play, 256)

    assert rounds == 12
    assert len(edit.omitted[0]) == 11


def test_rejects_script_faults_and_other_disagreements() -> None:
    def play(edits: list[shrink.Edit]) -> list[shrink.Verdict]:
        verdicts = []
        for edit in edits:
            if edit.actions < 2 or edit.omitted[0]:
                verdicts.append(
                    shrink.Verdict("script", "wrong life", signature="life")
                )
            elif edit.omitted[1]:
                verdicts.append(
                    shrink.Verdict("disagreement", "wrong hand size", signature="hand")
                )
            else:
                verdicts.append(
                    shrink.Verdict("disagreement", "wrong life", signature="life")
                )
        return verdicts

    edit, _ = shrink.shrink(2, [1, 1, 1], play, 256)

    assert edit == shrink.Edit(2, ((), (), (0,)))


def test_requires_a_reproducible_disagreement() -> None:
    with pytest.raises(ValueError, match="original scenario gives script"):
        shrink.shrink(
            0, [1, 1, 1], lambda _: [shrink.Verdict("script", "missing choice")], 256
        )


@pytest.mark.parametrize(
    ("name", "expected"),
    [
        (
            "1048577/forge",
            Check(
                "Generated",
                "Generated 1048577",
                "forge",
                ("--generated", "1", "--seed", "1048577"),
            ),
        ),
        (
            "pair-2/xmage",
            Check("Generated", "Pair 2", "xmage", ("--pairs", "1", "--seed", "2")),
        ),
        (
            "window-3/xmage",
            Check("Generated", "Window 3", "xmage", ("--windows", "1", "--seed", "3")),
        ),
        (
            "card-Fire+%2F%2F+Ice/Fire+deals+damage/forge",
            Check("Fire // Ice", "Fire deals damage", "forge"),
        ),
    ],
)
def test_decodes_exploration_check(name: str, expected: Check) -> None:
    assert parse_check(f"oracle-generated:{name}") == expected


@pytest.mark.parametrize(
    "name", ["oracle:1/forge", "oracle-generated:1/fake", "oracle-generated:-1/forge"]
)
def test_rejects_other_checks(name: str) -> None:
    with pytest.raises(ValueError, match="expected an oracle-generated check name"):
        parse_check(name)

"""What a failing `just set check` run skips, and the commands it suggests to run again, on the
fake store and card tree of `test_set_check`.
"""

from __future__ import annotations

import shlex
from pathlib import Path

import pytest

from vellum_tools import card, draft, set_check
from vellum_tools.card_ingest import marker
from vellum_tools.card_ingest.report import Report
from vellum_tools.card_ingest.steps import build

from .test_card_ingest import KEPT, OLD, WEAK, commands, sources
from .test_set_check import LOSING, HandCommands, check, tree

__all__ = ["commands", "sources", "tree"]  # fixtures


def test_a_card_that_only_its_file_or_proof_fails_skips_the_costly_steps(
    sources: card.Sources,
    tree: HandCommands,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    # KEPT is an edited draft, WEAK had passed before and is now unproven, and OLD passes.
    edited: Path = tree.path(KEPT)
    edited.write_text(marker.stamp(edited.read_text()) + "// edited\n")
    monkeypatch.setattr(
        set_check, "at_base", lambda paths, base: dict.fromkeys(paths, ())
    )
    assert check(sources, KEPT, WEAK, OLD, mark=True) == 1
    printed = capsys.readouterr().out
    assert "marker:edited draft" in printed and "play:unproven" in printed
    assert f"having failed first: {KEPT}, {WEAK}." in printed
    [oracle] = [args for args in tree.ran if "oracle" in args]
    assert OLD in oracle and KEPT not in oracle and WEAK not in oracle
    both = f"'{KEPT}' '{WEAK}'"
    assert f"just set check --fast {both}\n" in printed
    assert f"Then, once that passes: just set check --mark {both}" in printed

    # With no card left to pass, neither step runs, nor is the command line client built.
    tree.ran.clear()
    assert check(sources, KEPT, WEAK) == 1
    assert build.COMMAND not in tree.ran
    assert not any("oracle" in args for args in tree.ran)


def test_retry_hint_suggests_fast_for_early_failures_and_keeps_mark_for_late_ones() -> (
    None
):
    one = set_check.HandCard(KEPT, Path(KEPT), "cards", draft.Draft(""), {"name": KEPT})
    two = set_check.HandCard(
        LOSING, Path(LOSING), "cards", draft.Draft(""), {"name": LOSING}
    )

    early = set_check.Verdicts(Report([]))
    early.report.reject(one, "play", "life 18, not 20", "play:failed")
    assert (
        set_check.retry_command([one], early, fast=True, mark=False, moments=False)
        == f"just set check --fast '{KEPT}'"
    )
    assert set_check.retry_command(
        [one], early, fast=False, mark=True, moments=True
    ) == (
        f"just set check --fast '{KEPT}'\n"
        f"Then, once that passes: just set check --mark --moments '{KEPT}'"
    )

    late = set_check.Verdicts(Report([]))
    late.report.add(one.name)
    late.report.reject(two, "oracle", "xmage differed", "oracle:diverged")
    assert (
        set_check.retry_command([two], late, fast=False, mark=True, moments=False)
        == f"just set check --mark '{LOSING}'"
    )
    assert (
        set_check.retry_command([two], late, fast=False, mark=True, moments=True)
        == f"just set check --mark --moments '{LOSING}'"
    )
    # `--fast` cannot show a late failure, so it does not take that card.
    early.report.reject(two, "oracle", "xmage differed", "oracle:diverged")
    assert set_check.retry_command(
        [one, two], early, fast=False, mark=False, moments=False
    ) == (
        f"just set check --fast '{KEPT}'\n"
        f"Then, once that passes: just set check '{KEPT}' '{LOSING}'"
    )

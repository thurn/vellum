"""What a failing `just set check` run skips, and the commands it suggests to run again, on the
fake store and card tree of `test_set_check`.
"""

from __future__ import annotations

import json
import subprocess
from collections.abc import Callable
from pathlib import Path

import pytest

from vellum_tools import (
    card,
    card_check,
    card_store,
    draft,
    nearest,
    paths,
    provisional,
    set_check,
)
from vellum_tools.card_ingest import marker
from vellum_tools.card_ingest.report import Report
from vellum_tools.card_ingest.steps import build, ui

from .test_card_ingest import BROKEN, FAILING, KEPT, OLD, WEAK, commands, sources
from .test_set_check import LONELY, LOSING, HandCommands, check, tree, written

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
    # The edited draft is not rendered or played. The others are, whatever they then fail.
    [rendered] = [a for a in tree.ran if "render" in a]
    [played] = [a for a in tree.ran if a[:2] == [*build.COMMAND_RUN, "check"]]
    for args in (rendered, played):
        assert KEPT not in args and WEAK in args and OLD in args
    assert f"Not rendered or played, being edited drafts: {KEPT}." in printed
    [oracle] = [args for args in tree.ran if "oracle" in args]
    assert OLD in oracle and KEPT not in oracle and WEAK not in oracle
    both = f"'{KEPT}' '{WEAK}'"
    assert f"just set check --fast {both}\n" in printed
    assert f"Then, once that passes: just set check --mark {both}" in printed

    # With no card left to pass, neither step runs, and nothing is built again for them.
    tree.ran.clear()
    assert check(sources, KEPT, WEAK) == 1
    assert [a for a in tree.ran if a[:2] == ["cargo", "build"]] == [build.COMMAND]
    assert not any("oracle" in args for args in tree.ran)


@pytest.mark.parametrize("fast", [False, True])
def test_an_edited_draft_costs_a_clean_card_nothing_and_cannot_qualify(
    sources: card.Sources,
    tree: HandCommands,
    capsys: pytest.CaptureFixture[str],
    fast: bool,
) -> None:
    def operations() -> list[list[str]]:
        """The commands after the build that name cards, which the oracles may repeat."""
        found = [a for a in tree.ran if a[:2] != ["cargo", "build"]]
        tree.ran.clear()
        return found

    def named(commands: list[list[str]], name: str) -> int:
        return sum(name in args for args in commands)

    edited: Path = tree.path(KEPT)
    edited.write_text(marker.stamp(edited.read_text()) + "// edited\n")
    before = edited.read_text()
    clean = tree.path(OLD).read_text()
    assert check(sources, OLD, fast=fast, mark=not fast) == 0
    alone = operations()
    marked = tree.path(OLD).read_text()
    capsys.readouterr()

    tree.path(OLD).write_text(clean)
    assert check(sources, KEPT, OLD, fast=fast, mark=not fast) == 1
    mixed = operations()
    assert named(mixed, KEPT) == 0, "no step after the build takes the edited draft"
    assert named(mixed, OLD) == named(alone, OLD) > 0
    assert tree.path(OLD).read_text() == marked, "the same debts as alone"
    assert edited.read_text() == before, "not marked"
    printed = capsys.readouterr().out
    assert f"FAIL  {KEPT}" in printed and f"pass  {OLD}" in printed
    assert "marker:edited draft" in printed and "1 of 2 cards pass" in printed
    assert f"just set check --fast '{KEPT}'" in printed


def test_an_edited_draft_that_does_not_build_is_still_reported_and_restored(
    sources: card.Sources, tree: HandCommands, capsys: pytest.CaptureFixture[str]
) -> None:
    broken = BROKEN[0]
    path: Path = tree.path(broken)
    path.write_text(marker.stamp(written(broken)) + "// edited\n")
    before = path.read_text()
    assert check(sources, broken, OLD, fast=True) == 1
    printed = capsys.readouterr().out
    assert "marker:edited draft" in printed and "\n      build\n" not in printed
    assert f"FAIL  {broken}" in printed and f"pass  {OLD}" in printed
    assert path.read_text() == before


def test_a_batch_of_only_edited_drafts_runs_no_step_and_marks_nothing(
    sources: card.Sources, tree: HandCommands, capsys: pytest.CaptureFixture[str]
) -> None:
    edited = {name: tree.path(name) for name in (KEPT, OLD)}
    for path in edited.values():
        path.write_text(marker.stamp(path.read_text()) + "// edited\n")
    before = {name: path.read_text() for name, path in edited.items()}
    assert check(sources, KEPT, OLD, mark=True) == 1
    assert tree.ran == [], "nothing was built, rendered or played"
    printed = capsys.readouterr().out
    for name in edited:
        assert f"FAIL  {name}\n      marker:edited draft" in printed
        assert f"just set read '{name}'" in printed
        assert edited[name].read_text() == before[name], "not marked"
    assert f"having failed first: {KEPT}, {OLD}." in printed
    both = f"'{KEPT}' '{OLD}'"
    assert f"just set check --fast {both}\n" in printed
    assert f"Then, once that passes: just set check --mark {both}" in printed


def test_an_xmage_failure_skips_ui_until_the_corrected_retry(
    sources: card.Sources,
    tree: HandCommands,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    # As in the set batch that needed an XMage exporter fix, this card passes
    # Vellum play but XMage rejects a scenario. Its neighbor still owes debts.
    path: Path = tree.path(FAILING)
    before: str = path.read_text()
    original_played: Callable[[str, str], list[card_store.Json]] = tree.played
    original_listed: Callable[[list[str]], list[str]] = ui.listed
    ui_batches: list[list[str]] = []

    def played(name: str, engine: str) -> list[card_store.Json]:
        if name == FAILING and path.read_text() != before:
            return [{**s, "card": name} for s in original_played(KEPT, engine)]
        return original_played(name, engine)

    def listed(slugs: list[str]) -> list[str]:
        ui_batches.append(slugs)
        return original_listed(slugs)

    monkeypatch.setattr(tree, "played", played)
    monkeypatch.setattr(ui, "listed", listed)

    assert check(sources, OLD, FAILING, mark=True) == 1
    report = capsys.readouterr().out
    assert f"pass  {OLD}" in report and f"FAIL  {FAILING}" in report
    assert "oracle:xmage:failed" in report
    assert f"Skipped UI after oracle or text failure: {FAILING}." in report
    assert f"After fixing them: just set check --mark '{FAILING}'" in report
    assert path.read_text() == before
    assert provisional.read(tree.path(OLD)) == ("oracle-gap", "rulings", "ui")

    assert check(sources, FAILING, mark=True) == 1
    assert "oracle:xmage:failed" in capsys.readouterr().out
    assert path.read_text() == before

    path.write_text(before + "// Exporter correction\n")
    assert check(sources, FAILING, mark=True) == 0
    assert f"pass  {FAILING}" in capsys.readouterr().out
    assert provisional.read(path) == ("ui",)
    assert provisional.read(tree.path(OLD)) == ("oracle-gap", "rulings", "ui")
    assert sum("oracle" in args for args in tree.ran) == 3
    # One build for each of the three runs, and the UI only for the cards that passed.
    assert (tree.ran.count(build.COMMAND), ui_batches) == (
        3,
        [[nearest.slug(OLD)], [nearest.slug(FAILING)]],
    )


def test_a_play_crash_is_not_run_twice_on_the_same_cards(
    sources: card.Sources,
    tree: HandCommands,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    # The binary prints the verdicts of the cards before the last, then panics on the last.
    *clean, broken = sorted((KEPT, OLD, WEAK, LONELY), key=tree.path)
    panics: list[str] = [broken]
    plays: list[list[str]] = []

    def command(
        args: list[str], cwd: Path = paths.ENGINE
    ) -> subprocess.CompletedProcess[str]:
        if args[:2] != [*build.COMMAND_RUN, "check"]:
            return tree(args, cwd)
        names = [args[i + 1] for i, a in enumerate(args) if a == "--card"]
        plays.append(names)
        out = "".join(
            json.dumps({"card": n, "failures": [], "unproven": []}) + "\n"
            for n in names
            if n not in panics
        )
        crashed = any(n in panics for n in names)
        error = "thread 'main' panicked at play.rs:1:\nboom\n" if crashed else ""
        return subprocess.CompletedProcess[str](args, int(crashed), out, error)

    monkeypatch.setattr(card_check, "command", command)
    before = tree.path(broken).read_text()
    assert check(sources, *clean, broken, mark=True) == 1
    printed = capsys.readouterr().out
    assert plays == [[*clean, broken], [broken]]
    assert f"FAIL  {broken}" in printed and "play:crashed" in printed
    assert "boom" in printed and all(f"pass  {n}" in printed for n in clean)
    assert tree.path(broken).read_text() == before, "not marked"
    [oracle] = [args for args in tree.ran if "oracle" in args]
    assert set(clean) <= set(oracle) and broken not in oracle

    panics.clear()
    plays.clear()
    tree.ran.clear()
    assert check(sources, broken, mark=True) == 0
    assert plays == [[broken]]
    assert any("render" in args for args in tree.ran)
    assert any("oracle" in args for args in tree.ran)
    assert build.COMMAND in tree.ran


def test_a_play_crash_reruns_only_halves_of_the_cards_without_a_verdict(
    sources: card.Sources,
    tree: HandCommands,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    # The binary prints the verdicts of the cards before the third, then dies on it.
    ordered: list[str] = sorted((KEPT, OLD, WEAK, LOSING, LONELY), key=tree.path)
    broken: str = ordered[2]
    first, second, later = ordered[0], ordered[1], ordered[3:]
    plays: list[list[str]] = []

    def command(
        args: list[str], cwd: Path = paths.ENGINE
    ) -> subprocess.CompletedProcess[str]:
        if args[:2] != [*build.COMMAND_RUN, "check"]:
            return tree(args, cwd)
        names = [args[i + 1] for i, a in enumerate(args) if a == "--card"]
        plays.append(names)
        done = names[: names.index(broken)] if broken in names else names
        out = "".join(
            json.dumps({"card": n, "failures": [], "unproven": []}) + "\n" for n in done
        )
        error = "thread 'main' panicked at play.rs:1:\nboom\n"
        crashed = broken in names
        return subprocess.CompletedProcess[str](
            args, int(crashed), out, error if crashed else ""
        )

    monkeypatch.setattr(card_check, "command", command)
    assert check(sources, first, second, broken, *later) == 1
    assert plays == [[first, second, broken, *later], [broken], later]
    printed = capsys.readouterr().out
    assert f"FAIL  {broken}" in printed and "play:crashed" in printed
    assert "boom" in printed and "4 of 5 cards pass" in printed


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

"""A card file that someone edits or removes while `just set check` runs, on the fake store and
card tree of `test_set_check`: the run's results are about the old text, so they mark nothing.
"""

from __future__ import annotations

import json
from collections.abc import Callable
from pathlib import Path

import pytest

from vellum_tools import card, card_store, card_text, provisional, set_check

from .test_card_ingest import KEPT, WEAK, commands, sources
from .test_set_check import HandCommands, check, tree, written

__all__ = ["commands", "sources", "tree"]  # fixtures

PIN: card_store.Json = {"reason": "wording", "note": "n", "diff": []}


def during_ui(monkeypatch: pytest.MonkeyPatch, edit: Callable[[], object]) -> None:
    """Run `edit` in the last step, after every other step has read the card files."""

    def look(*_: object) -> None:
        edit()

    monkeypatch.setattr(set_check, "look", look)


@pytest.mark.parametrize("mark", [True, False])
@pytest.mark.parametrize(
    "new",
    [
        written(KEPT) + "// a later edit\n",
        written(KEPT).replace("= x;", "= y;"),  # as long as the old text
        None,
    ],
    ids=["longer", "same-length", "removed"],
)
def test_a_file_changed_during_the_run_keeps_its_text_and_its_entry(
    sources: card.Sources,
    tree: HandCommands,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    new: str | None,
    mark: bool,
) -> None:
    path: Path = tree.path(KEPT)
    old, other = path.read_text(), tree.path(WEAK).read_text()
    assert new != old
    # The old text of both cards needs no entry.
    entries = {KEPT: PIN, WEAK: PIN}
    card_text.ALLOWLIST.write_text(json.dumps(entries), encoding="utf-8")
    during_ui(monkeypatch, lambda: path.write_text(new) if new else path.unlink())

    assert check(sources, KEPT, WEAK, mark=mark) == 1
    assert (path.read_text() if path.exists() else None) == new
    printed = capsys.readouterr().out
    event = "changed" if new else "removed"
    assert f"FAIL  {KEPT}\n      marker:{event} during the check" in printed
    assert f"marked {KEPT}" not in printed
    assert f"{KEPT} now matches" not in printed
    rerun = f"just set check --mark '{KEPT}'" if mark else f"just set check '{KEPT}'"
    assert rerun in printed

    # The card whose file stayed the same is marked, and only its entry goes.
    assert f"pass  {WEAK}" in printed
    kept = card_text.load(card_text.ALLOWLIST)
    if mark:
        assert provisional.read(tree.path(WEAK)) == ("proof", "ui")
        assert kept == {KEPT: PIN}
    else:
        assert tree.path(WEAK).read_text() == other
        assert kept == entries


def test_a_file_written_again_with_the_same_text_is_marked(
    sources: card.Sources, tree: HandCommands, monkeypatch: pytest.MonkeyPatch
) -> None:
    path: Path = tree.path(KEPT)
    text = path.read_text()
    during_ui(monkeypatch, lambda: path.write_text(text))
    assert check(sources, KEPT, WEAK, mark=True) == 0
    assert provisional.read(path) == ("ui",)
    assert provisional.read(tree.path(WEAK)) == ("proof", "ui")

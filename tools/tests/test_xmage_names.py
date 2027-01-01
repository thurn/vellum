"""The names of the cards that XMage's set files list."""

from __future__ import annotations

from collections.abc import Callable
from pathlib import Path

import pytest

from vellum_tools import xmage_classes


def test_a_card_with_quotation_marks_in_its_name_is_found(tmp_path: Path) -> None:
    """Java escapes the marks, and a card the reader misses is played by Forge alone."""
    mage = tmp_path / "Mage.Sets" / "src" / "mage"
    (mage / "sets").mkdir(parents=True)
    (mage / "cards" / "h").mkdir(parents=True)
    source = mage / "cards" / "h" / "HenzieToolboxTorre.java"
    _ = source.write_text("class HenzieToolboxTorre {}")
    _ = (mage / "sets" / "NewCapennaCommander.java").write_text(
        r'cards.add(new SetCardInfo("Henzie \"Toolbox\" Torre", 102, Rarity.MYTHIC, '
        "mage.cards.h.HenzieToolboxTorre.class));\n"
    )
    name = 'Henzie "Toolbox" Torre'
    assert xmage_classes.xmage_cards(tmp_path) == {name}
    assert xmage_classes.card_source(name, tmp_path) == source


def test_many_names_without_a_class_read_the_set_files_once(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """An export asks for hundreds of names XMage has no class for, such as a token's. When
    each one read every set file, a listing of all the scenarios took over an hour."""
    sets = tmp_path / "Mage.Sets" / "src" / "mage" / "sets"
    sets.mkdir(parents=True)
    _ = (sets / "Alpha.java").write_text("class Alpha {}")
    reads: list[Path] = []
    original: Callable[..., str] = Path.read_text

    def counted(path: Path, *args: str | None, **kwargs: str | None) -> str:
        reads.append(path)
        return original(path, *args, **kwargs)

    monkeypatch.setattr(Path, "read_text", counted)
    for name in ("Treasure", "Clue", "Food"):
        assert xmage_classes.card_source(name, tmp_path) is None
    assert reads == [sets / "Alpha.java"]

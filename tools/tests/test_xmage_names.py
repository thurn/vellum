"""The names of the cards that XMage's set files list."""

from __future__ import annotations

from pathlib import Path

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

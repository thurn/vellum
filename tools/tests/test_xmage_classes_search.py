"""Whether XMage asks a yes or no before a card's search puts a card onto the battlefield."""

from pathlib import Path

import pytest

from vellum_tools import xmage_classes

SEARCH = "addEffect(new SearchLibraryPutInPlayEffect(target, true));"


@pytest.mark.parametrize(
    ("text", "skips"),
    [
        (SEARCH, True),
        # `TriggeredAbilityImpl.setDoOnlyOnceEachTurn` makes the trigger optional.
        (SEARCH + "new Trigger().setDoOnlyOnceEachTurn(true)", False),
        ("new SearchLibraryPutInPlayEffect(target, true, true, true)", False),
        (SEARCH + "player.chooseUse(outcome, text, source, game)", False),
    ],
)
def test_a_search_skips_the_may_only_where_nothing_asks_first(
    text: str,
    skips: bool,  # noqa: FBT001
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    source = tmp_path / "Card.java"
    source.write_text(text)
    monkeypatch.setattr(xmage_classes, "card_source", lambda *_: source)
    assert xmage_classes.search_put_in_play_skips_may("Card") is skips

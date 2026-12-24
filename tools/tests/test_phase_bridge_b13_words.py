"""Ability words (`bridge/b13_words.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

from vellum_tools import draft
from vellum_tools.phase_draft.bridge import b13_words
from vellum_tools.phase_draft.build import Ability

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-words.json"
CARDS: dict[str, dict[str, draft.Json]] = json.loads(FIXTURE.read_text())


def drafted(card: str, find: str = "", replace: str = "") -> draft.Draft:
    """The card's draft, with `find` replaced in the Oracle text of the card and of
    Phase's entry."""
    record = copy.deepcopy(CARDS[card]["record"])
    entry = copy.deepcopy(CARDS[card]["phase"])
    face = cast(list[draft.Json], record["faces"])[0]
    if find:
        face["oracle_text"] = str(face["oracle_text"]).replace(find, replace)
        entry["oracle_text"] = str(entry["oracle_text"]).replace(find, replace)
    return draft.compose(record, entry, lambda: (), audit=False)


def test_a_word_with_a_designation_uses_its_builder() -> None:
    result = drafted("Steppe Lynx")
    assert not result.unresolved
    assert ".landfall()" in result.expression
    assert "flavor_words" not in result.expression


def test_any_other_word_is_a_flavor_word_of_the_face() -> None:
    result = drafted("Setessan Skirmisher")
    assert result.expression == (
        "Printed::SetessanSkirmisher.abilities(&[\n"
        "    Ability::triggered(&TRIGGER_0).effect(&modify(this(), "
        "&[Modification::ModifyPt(1, 1)], Duration::EndOfTurn)),\n"
        ']).flavor_words(&[FlavorWord::new(0, "Constellation")]).card()'
    )


def test_a_static_ability_keeps_its_word() -> None:
    result = drafted("Ardent Recruit")
    assert not result.unresolved
    assert result.expression.endswith(
        'modifications: &[Modification::ModifyPt(2, 2)] }),\n]).flavor_words(&['
        'FlavorWord::new(0, "Metalcraft")]).card()'
    )


def test_a_word_does_not_hide_a_difference_in_the_ability() -> None:
    # The card says a creature, and Phase's ability says a land.
    record = copy.deepcopy(CARDS["Steppe Lynx"]["record"])
    face = cast(list[draft.Json], record["faces"])[0]
    face["oracle_text"] = str(face["oracle_text"]).replace("a land", "a creature")
    entry = copy.deepcopy(CARDS["Steppe Lynx"]["phase"])
    entry["oracle_text"] = face["oracle_text"]
    result = draft.compose(record, entry, lambda: (), audit=False)
    assert [clause.reason for clause in result.unresolved] == [
        "Translated ability text differs"
    ]


def test_a_keyword_ability_printed_like_a_word_is_not_split_off() -> None:
    # "Exhaust — " adds a limit that the text after it does not say.
    result = drafted("Steppe Lynx", "Landfall — ", "Exhaust — ")
    assert result.unresolved
    assert not result.expression


def test_only_words_are_read() -> None:
    printed = b13_words.printed(
        "Council's dilemma — Draw a card.\nI, II — Draw a card.\n"
        "Ward—Pay 2 life.\nChoose one — Draw a card; or draw two cards.\n"
        "Max speed — Draw a card."
    )
    assert printed == {"council's dilemma": "Council's dilemma"}


def test_a_word_is_not_written_twice() -> None:
    ability = Ability("Ability::triggered(&TRIGGER_0).heroic()")
    assert b13_words.worded(ability, "Heroic") == ability

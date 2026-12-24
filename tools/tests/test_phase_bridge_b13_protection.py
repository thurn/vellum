"""Read the protection a card prints as its own keyword from the pinned Phase entries."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-protection.json"


@pytest.fixture(scope="module")
def phase() -> dict[str, Json]:
    return cast(dict[str, Json], json.loads(FIXTURE.read_text(encoding="utf-8")))


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], False)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    return draft.phase_candidates(entry, oracle, context, set())


def protection(source: str) -> str:
    return (
        "Ability::static_ability(&LayerSpec { affected: this(), condition: None, "
        f"modifications: &[Modification::AddProtection({source})] }})"
    )


def written(entry: Json) -> list[tuple[str, str]]:
    return [
        (candidate.text, candidate.ability.expression())
        for candidate in candidates(entry).abilities
        if "protection" in candidate.text.lower()
    ]


@pytest.mark.parametrize(
    ("card", "line", "source"),
    (
        (
            "akroma, angel of fury",
            "protection from white and from blue",
            "Protection::Colors(Colors::WHITE.union(Colors::BLUE))",
        ),
        (
            "bloated toad",
            "Protection from blue",
            "Protection::Colors(Colors::BLUE)",
        ),
        (
            "beloved chaplain",
            "Protection from creatures",
            "Protection::From(SourceClass::Creatures)",
        ),
        (
            "foothill guide",
            "Protection from Goblins",
            "Protection::From(SourceClass::Subtype(Subtype::Goblin))",
        ),
    ),
)
def test_one_line_is_one_static_ability(
    phase: dict[str, Json], card: str, line: str, source: str
) -> None:
    assert written(phase[card]) == [(line, protection(source))]


def test_each_subtype_of_a_line_is_one_modification(
    phase: dict[str, Json],
) -> None:
    demons, dragons = (
        f"Protection::From(SourceClass::Subtype(Subtype::{name}))"
        for name in ("Demon", "Dragon")
    )
    assert written(phase["baneslayer angel"]) == [
        (
            "protection from Demons and from Dragons",
            protection(f"{demons}), Modification::AddProtection({dragons}"),
        )
    ]


@pytest.mark.parametrize(
    ("card", "kind"),
    (
        ("phyrexian crusader", "order"),
        ("kitsune riftwalker", "quality"),
        ("iridescent angel", "each"),
        ("ronom hulk", "Filter"),
    ),
)
def test_unsayable_protection_is_refused(
    phase: dict[str, Json], card: str, kind: str
) -> None:
    drafted = candidates(phase[card])
    assert written(phase[card]) == []
    assert [clause.node_kind for clause in drafted.rejected] == [
        f"keyword:Protection.{kind}"
    ]


@pytest.mark.parametrize(
    "keywords",
    (
        # Phase's data says less, or something else, than the Oracle line.
        [{"Protection": {"Color": "White"}}],
        [{"Protection": {"Color": "White"}}, {"Protection": {"Color": "Red"}}],
    ),
)
def test_data_that_disagrees_with_the_words_matches_nothing(
    phase: dict[str, Json], keywords: list[object]
) -> None:
    entry = {**phase["akroma, angel of fury"], "keywords": keywords}
    assert written(entry) == []
    assert "keyword:Protection.line" in [
        clause.node_kind for clause in candidates(entry).rejected
    ]

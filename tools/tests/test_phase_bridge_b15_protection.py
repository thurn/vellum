"""Read protection from any quality (`bridge/b15_protection.py`), printed as a keyword or given
by an effect, from the pinned Phase entries."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b15-protection.json"
CARDS: dict[str, Json] = cast(
    dict[str, Json], json.loads(FIXTURE.read_text(encoding="utf-8"))
)
ENCHANTED = "Ability::static_ability(&LayerSpec { affected: Objects::AttachedTo, "


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], False)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    return draft.phase_candidates(copy.deepcopy(entry), oracle, context, set())


def written(entry: Json) -> list[str]:
    """The expressions of the abilities that give protection."""
    found = (c.ability.expression() for c in candidates(entry).abilities)
    return [expression for expression in found if "AddProtection" in expression]


def given(affected: str, *qualities: str) -> str:
    said = ", ".join(f"Modification::AddProtection({q})" for q in qualities)
    return (
        f"Ability::static_ability(&LayerSpec {{ affected: {affected}, "
        f"condition: None, modifications: &[{said}] }})"
    )


def subtype(name: str) -> str:
    return f"Protection::From(&Filter::Subtype(Subtype::{name}))"


@pytest.mark.parametrize(
    ("card", "qualities"),
    (
        ("guardian of the guildpact", ("Protection::MONOCOLORED",)),
        ("stonecoil serpent", ("Protection::MULTICOLORED",)),
        ("mistmeadow skulk", ("Protection::From(&mana_value_at_least(3))",)),
        ("kitsune riftwalker", (subtype("Spirit"), subtype("Arcane"))),
        ("iridescent angel", ("Protection::Colors(Colors::ALL)",)),
        ("knights of thorn", ("Protection::Colors(Colors::RED)",)),
        (
            "ronom hulk",
            ("Protection::From(&Filter::Supertypes(Supertypes::SNOW))",),
        ),
        (
            "elite inquisitor",
            (subtype("Vampire"), subtype("Werewolf"), subtype("Zombie")),
        ),
    ),
)
def test_a_printed_quality_is_one_static_ability(
    card: str, qualities: tuple[str, ...]
) -> None:
    assert written(CARDS[card]) == [given("this()", *qualities)]


@pytest.mark.parametrize(
    ("card", "quality"),
    (
        ("true-name nemesis", "Protection::CHOSEN_PLAYER"),
        ("voice of all", "Protection::ChosenColor"),
    ),
)
def test_a_static_ability_reads_what_its_permanent_chose(
    card: str, quality: str
) -> None:
    assert written(CARDS[card]) == [given("Objects::This", quality)]


def test_an_effect_gives_protection_from_players_and_from_the_colors_of_its_target() -> (
    None
):
    (rescued,) = written(CARDS["cliffside rescuer"])
    assert (
        "modify(target(), &[Modification::AddProtection(Protection::YOUR_OPPONENTS)], "
        "Duration::EndOfTurn)"
    ) in rescued
    (elder,) = written(CARDS["samite elder"])
    assert "Modification::AddProtection(Protection::ColorsOf(&target()))" in elder


def test_a_level_symbol_gives_protection() -> None:
    low, high = written(CARDS["hexdrinker"])
    assert "Protection::From(&Filter::Types(Types::INSTANT))" in low
    assert "Protection::EVERYTHING" in high


@pytest.mark.parametrize(
    ("card", "source"),
    (
        (
            "tattoo ward",
            "Protection::Sparing(&Protection::From(&Filter::Types(Types::ENCHANTMENT)), "
            "SparedAuras::This)",
        ),
        (
            "spectra ward",
            "Protection::Sparing(&Protection::Colors(Colors::ALL), SparedAuras::All)",
        ),
        (
            "pledge of loyalty",
            "Protection::Sparing(&Protection::ColorsOf(&permanents(Filter::Whose("
            "&Players::You))), SparedAuras::This)",
        ),
    ),
)
def test_an_aura_that_its_effect_doesnt_remove(card: str, source: str) -> None:
    (expression,) = written(CARDS[card])
    assert expression.startswith(ENCHANTED)
    assert f"Modification::AddProtection({source})]" in expression


def rejected(entry: Json) -> list[str | None]:
    assert written(entry) == []
    return [clause.node_kind for clause in candidates(entry).rejected]


def test_a_quality_phase_did_not_parse_is_refused() -> None:
    entry = copy.deepcopy(CARDS["guardian of the guildpact"])
    entry["keywords"] = [{"Protection": {"Quality": "NoSuchKind"}}]
    assert rejected(entry) == ["keyword:Protection.line"]


def test_auras_the_text_does_not_name_are_refused() -> None:
    entry = copy.deepcopy(CARDS["tattoo ward"])
    static = cast(list[Json], entry["static_abilities"])[0]
    static["protection_does_not_remove"] = "Auras"
    assert "static.protection_does_not_remove" in rejected(entry)

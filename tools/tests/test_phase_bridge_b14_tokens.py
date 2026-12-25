"""Tokens with keywords of their own, printed records that lack one, and the predefined
tokens that have colors or keywords."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools.phase_draft import compose, triggers
from vellum_tools.phase_draft.build import Build
from vellum_tools.phase_draft.node import Json, Unsupported

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-tokens.json"


def cards() -> dict[str, Json]:
    return json.loads(FIXTURE.read_text())


def drafted(name: str, entry: Json | None = None) -> tuple[str, Build]:
    """The expression of the card's first ability or trigger that creates a token."""
    entry = entry or cards()[name]
    records = cast(list[Json], entry["records"])
    build = Build(made_tokens=lambda: records)
    for field in ("triggers", "abilities"):
        for node in cast(list[Json], entry.get(field, [])):
            if '"Token"' not in json.dumps(node):
                continue
            if field == "triggers":
                return triggers.triggered(node, build).expression(), build
            return compose.ability(node, build).expression(), build
    raise AssertionError(f"{name} has no token")


def test_a_keyword_the_printed_token_lacks_is_added() -> None:
    result, build = drafted("Akroan Crusader")
    assert result.endswith(".effect(&create_tokens(you(), &SOLDIER, 1))")
    assert build.statics == [
        "static SOLDIER: CardDef = Token::SoldierToken.keywords(Keywords::HASTE).card();"
    ]


def test_prowess_is_an_ability_of_the_token() -> None:
    result, build = drafted("Goblin Wizardry")
    assert result.endswith("create_tokens(you(), &GOBLIN_WIZARD, 2))")
    assert build.statics == [
        "static GOBLIN_WIZARD: CardDef = "
        "Token::GoblinWizardToken.abilities(&[Ability::prowess()]).card();"
    ]


def test_toxic_and_a_quoted_ability_together() -> None:
    _, build = drafted("Basilica Shepherd")
    [static] = build.statics
    assert static.startswith(
        "static PHYREXIAN_MITE: CardDef = Token::PhyrexianMiteToken.abilities("
        "&[Ability::toxic(1), "
    )


def test_a_legendary_token_named_other_than_its_types() -> None:
    _, build = drafted("Tolsimir Wolfblood")
    assert build.statics == ["static VOJA: CardDef = Token::Voja.card();"]


def test_an_equip_cost_of_a_token() -> None:
    _, build = drafted("Iron Hills Blacksmith")
    [static] = build.statics
    assert static.endswith("Ability::equip(ManaCost::generic(2))]).card();")


def test_a_power_and_toughness_the_token_counts() -> None:
    result, build = drafted("Kalonian Twingrove")
    assert "&TREEFOLK_WARRIOR" in result
    [static] = build.statics
    assert static.startswith(
        "static TREEFOLK_WARRIOR: CardDef = Token::TreefolkWarriorToken.abilities(&["
    )


def test_a_heartwood_token_is_the_predefined_one() -> None:
    result, build = drafted("Hungering Puppetbeast")
    assert "create_tokens(you(), &HEARTWOOD, 1)" in result
    assert "use crate::tokens::HEARTWOOD;" in build.uses


def test_a_vibranium_token_is_the_predefined_one() -> None:
    result, _ = drafted("Dora Milaje Elite")
    assert "create_tapped_tokens(you(), &VIBRANIUM, 1)" in result


def test_a_royal_role_has_a_shared_static() -> None:
    result, _ = drafted("Charmed Clothier")
    assert "create_role(&ROYAL_ROLE, target())" in result


def test_a_token_with_no_record_and_an_unreadable_owner_is_refused() -> None:
    text = json.dumps(cards()["Monkey Cage"]).replace('"Controller"}', '"NoSuchKind"}')
    with pytest.raises(Unsupported) as error:
        drafted("Monkey Cage", json.loads(text))
    assert error.value.node_kind == "effect:Token.record"


def test_an_unknown_keyword_is_refused() -> None:
    entry = cards()["Akroan Crusader"]
    text = json.dumps(entry).replace('"Haste"', '"NoSuchKind"')
    with pytest.raises(Unsupported) as error:
        drafted("Akroan Crusader", json.loads(text))
    assert error.value.node_kind == "effect:Token.keywords"

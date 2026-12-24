"""Phase's `CreateEmblem`, `BecomeMonarch` and `WinTheGame`."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-emblem.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def draft(card: str, field: str, index: int = 0) -> tuple[str, Build]:
    """The expression of the card's `index`th trigger or ability, and its build."""
    raw = CARDS[card]
    lines = str(raw["oracle_text"]).split("\n")
    context = render_diff.context_of(card, [card], False)
    entry = shapes.card(dict(raw), lines, context)
    node = cast(list[object], entry[field])[index]
    build = Build(oracle_lines=lines, card_type=entry["card_type"], card_name=card)
    if field == "triggers":
        return phase_draft.triggers.read(node, build)[-1].expression(), build
    return phase_draft.compose.ability(node, build).expression(), build


def rejected(card: str, field: str, index: int = 0) -> str:
    with pytest.raises(Unsupported) as raised:
        draft(card, field, index)
    return raised.value.node_kind


def emblem(card: str, abilities: str) -> str:
    return (
        f'pub static EMBLEM: CardDef = card("{card} Emblem", '
        f"&[Face::EMPTY.abilities(&[\n    {abilities},\n])]);"
    )


def layer(objects: str, modification: str) -> str:
    return (
        "Ability::static_ability(&LayerSpec { "
        f"affected: permanents({objects}), condition: None, "
        f"modifications: &[{modification}] }})"
    )


def test_an_emblem_with_a_static_ability() -> None:
    card = "Gideon, Ally of Zendikar"
    expression, build = draft(card, "abilities", 2)
    assert (
        expression
        == "Ability::activated(Cost::loyalty(-4)).effect(&get_emblem(you(), &EMBLEM))"
    )
    assert build.statics == [
        emblem(
            card,
            layer(
                "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)])",
                "Modification::ModifyPt(1, 1)",
            ),
        )
    ]
    assert build.creating == ["&EMBLEM"]


def test_an_emblem_that_grants_an_ability() -> None:
    _, build = draft("Koth of the Hammer", "abilities", 2)
    assert build.statics == [
        'pub static EMBLEM: CardDef = card("Koth of the Hammer Emblem", '
        "&[Face::EMPTY.abilities(&[\n    "
        + layer(
            "Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You), "
            "Filter::Subtype(Subtype::Mountain)])",
            "Modification::grant(0)",
        )
        + ",\n]).grants(&[Ability::activated(Cost::TAP).target(&TargetSpec::any_target())"
        ".effect(&deal_damage_to_any_target(1))])]);"
    ]


def test_you_become_the_monarch() -> None:
    expression, build = draft("Court of Grace", "triggers")
    assert expression == "when_enters(&become_monarch(you()))"
    assert build.creating == ["&crate::designations::THE_MONARCH"]


def test_a_target_player_becomes_the_monarch() -> None:
    expression, _ = draft("Denethor, Stone Seer", "abilities")
    assert "become_monarch(target_player())" in expression


def test_winning_the_game() -> None:
    expression, _ = draft("Felidar Sovereign", "triggers")
    assert expression.endswith(".effect(&win_game(you()))")


def test_no_maximum_hand_size_is_no_emblem() -> None:
    assert rejected("Praetor's Counsel", "abilities") == "effect:CreateEmblem@scope"


def test_an_unknown_emblem_ability_is_refused() -> None:
    raw = json.loads(json.dumps(CARDS["Gideon, Ally of Zendikar"]))
    raw["abilities"][2]["effect"]["statics"][0]["mode"] = "NoSuchKind"
    CARDS["invented"] = raw
    assert rejected("invented", "abilities", 2) == "static:NoSuchKind"

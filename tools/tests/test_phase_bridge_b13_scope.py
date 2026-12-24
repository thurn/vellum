"""Instructions that each opponent or each player follows (`bridge/b13_scope.py`), fed
Phase's own JSON for each card."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-scope.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def draft(card: str, field: str = "abilities", index: int = 0) -> str:
    raw = CARDS[card]
    lines = str(raw["oracle_text"]).split("\n")
    context = render_diff.context_of(str(raw["name"]), [str(raw["name"])], False)
    entry = shapes.card(dict(raw), lines, context)
    node = cast(list[object], entry[field])[index]
    build = Build(oracle_lines=lines, card_type=entry["card_type"])
    if field == "triggers":
        return phase_draft.triggers.read(node, build)[-1].expression()
    return phase_draft.compose.ability(node, build).expression()


@pytest.mark.parametrize(
    ("card", "field", "effect"),
    [
        (
            "siege rhino",
            "triggers",
            "when_enters(&sequence(&[lose_life(each_opponent(), 3), "
            "gain_life(you(), 3)]))",
        ),
        (
            "abyssal gatekeeper",
            "triggers",
            "Ability::triggered(&Trigger::DIES).effect("
            "&sacrifice_chosen(each_player(), Filter::Types(Types::CREATURE), 1))",
        ),
        (
            "merchant of venom",
            "triggers",
            "when_enters(&sacrifice_chosen(each_player(), "
            "Filter::Types(Types::CREATURE), 1))",
        ),
        (
            "clip wings",
            "abilities",
            "Ability::spell().effect(&sacrifice_chosen(each_opponent(), "
            "Filter::All(&[Filter::Types(Types::CREATURE), "
            "Filter::Keywords(Keywords::FLYING)]), 1))",
        ),
        (
            "psychic corrosion",
            "triggers",
            "Ability::triggered(&const { Trigger::draws(Players::You) })"
            ".effect(&mill(each_opponent(), 2))",
        ),
    ],
)
def test_each_of_them_follows_the_instruction(
    card: str, field: str, effect: str
) -> None:
    assert draft(card, field) == effect


def test_each_player_draws_then_discards() -> None:
    assert draft("burning inquiry") == (
        "Ability::spell().effect(&sequence(&[draw(each_player(), 3), "
        "discard_at_random(each_player(), Amount::Fixed(3))]))"
    )


def test_each_player_discards_their_own_hand() -> None:
    assert "discard_cards(hand_of(&each_player()))" in draft("dragon mage", "triggers")


def test_each_player_creates_their_own_token() -> None:
    assert "create_tokens(each_player(), &LANDER, 1)" in draft("edge rover", "triggers")


@pytest.mark.parametrize(
    ("card", "field", "kind"),
    [
        # "Each other player" is not one of the two scopes.
        ("grave pact", "triggers", "ability.player_scope:AllExcept"),
        # Each of them would choose a card to return, in turn.
        ("deadly brew", "abilities", "ability.player_scope@then:ChangeZone"),
        ("polygraph orb", "abilities", "ability.unless_pay@player_scope"),
        # "Draws cards equal to the greatest number discarded this way".
        ("windfall", "abilities", "effect:Draw@theirs"),
    ],
)
def test_what_differs_by_player_is_refused(card: str, field: str, kind: str) -> None:
    with pytest.raises(Unsupported) as raised:
        draft(card, field)
    assert raised.value.node_kind == kind


def test_a_scope_the_text_does_not_name_is_refused() -> None:
    with pytest.raises(Unsupported) as raised:
        phase_draft.ability(
            {
                "kind": "Spell",
                "effect": {"type": "LoseLife", "amount": {"type": "Fixed", "value": 2}},
                "player_scope": {"type": "Opponent"},
                "description": "Each opponent who controls no creatures loses 2 life.",
            }
        )
    assert raised.value.node_kind == "ability.player_scope@wording"

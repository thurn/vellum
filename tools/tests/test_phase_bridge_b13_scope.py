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
    build = Build(
        oracle_lines=lines,
        card_type=entry["card_type"],
        is_spell=cast("dict[str, object]", node).get("kind") == "Spell",
        has_x="X" in json.dumps(entry.get("mana_cost", "")),
    )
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
        # You may return a card only if you sacrificed one this way.
        ("deadly brew", "abilities", "ability.player_scope@then_condition"),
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


def test_each_player_sacrifices_all_or_half_matching_permanents() -> None:
    assert draft("all is dust") == (
        "Ability::spell().effect(&for_each_player(each_player(), "
        "&sacrifice(permanents_controlled_by(&Players::ThatPlayer, Filter::Colored))))"
    )
    assert (
        "for_each_player(each_player(), &sacrifice_half(that_player(), "
        "Filter::Types(Types::CREATURE), "
        "&Amount::Count(&permanents_controlled_by(&Players::ThatPlayer, "
        "Filter::Types(Types::CREATURE))), true))"
    ) in draft("fraying omnipotence")
    assert (
        "for_each_player(each_player(), &sacrifice_half(that_player(), "
        "Filter::Any, "
        "&Amount::Count(&permanents_controlled_by(&Players::ThatPlayer, Filter::Any)), "
        "false))"
    ) in draft("pox plague")


def test_each_player_loses_life_and_discards_half_by_player() -> None:
    assert (
        "for_each_player(each_player(), &Effect::LoseLife { player: that_player(), "
        "amount: Amount::Half { of: &Amount::Life(Players::ThatPlayer), round_up: true } })"
    ) in draft("fraying omnipotence")
    assert (
        "for_each_player(each_player(), &Effect::Discard { player: that_player(), "
        "count: Amount::Half { of: &Amount::Count(&hand_of(&Players::ThatPlayer)), "
        "round_up: false } })"
    ) in draft("pox plague")
    assert draft("stern judge") == (
        "Ability::activated(Cost::TAP).effect(&for_each_player(each_player(), "
        "&Effect::LoseLife { player: that_player(), "
        "amount: Amount::Count(&permanents(Filter::All(&[Filter::Subtype(Subtype::Swamp), "
        "Filter::Whose(&Players::ThatPlayer)]))) }))"
    )
    assert draft("angrath, the flame-chained", index=2) == (
        "Ability::activated(Cost::loyalty(-8)).effect(&for_each_player(each_opponent(), "
        "&Effect::LoseLife { player: that_player(), "
        "amount: Amount::Count(&cards_in(Zone::Graveyard, &Players::ThatPlayer, Filter::Any)) }))"
    )
    assert draft("wound reflection", "triggers") == (
        "Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))"
        ".effect(&for_each_player(each_opponent(), &Effect::LoseLife { "
        "player: that_player(), "
        "amount: Amount::Tally(Players::ThatPlayer, Tally::LifeLost, Span::ThisTurn) }))"
    )


def test_global_amounts_under_a_scope_are_read() -> None:
    assert draft("death cloud") == (
        "Ability::spell().effect(&sequence(&["
        "Effect::LoseLife { player: each_player(), amount: Amount::X }, "
        "Effect::Discard { player: each_player(), count: Amount::X }, "
        "Effect::SacrificeChosen { player: each_player(), "
        "filter: Filter::Types(Types::CREATURE), count: Amount::X, "
        "distinct_types: Types::NONE, other: false }, "
        "Effect::SacrificeChosen { player: each_player(), "
        "filter: Filter::Types(Types::LAND), count: Amount::X, "
        "distinct_types: Types::NONE, other: false }]))"
    )
    assert draft("thoughts of ruin") == (
        "Ability::spell().effect(&Effect::SacrificeChosen { player: each_player(), "
        "filter: Filter::Types(Types::LAND), "
        "count: Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)), "
        "distinct_types: Types::NONE, other: false })"
    )


def test_unknown_per_player_sacrifice_count_is_refused() -> None:
    import copy

    raw = copy.deepcopy(CARDS["all is dust"])
    ability = cast("list[dict[str, object]]", raw["abilities"])[0]
    effect = cast("dict[str, object]", ability["effect"])
    count = cast("dict[str, object]", effect["count"])
    count["qty"] = {"type": "NoSuchKind"}
    with pytest.raises(Unsupported) as raised:
        lines = str(raw["oracle_text"]).split("\n")
        context = render_diff.context_of(str(raw["name"]), [str(raw["name"])], False)
        entry = shapes.card(raw, lines, context)
        node = cast(list[object], entry["abilities"])[0]
        build = Build(
            oracle_lines=lines,
            card_type=entry["card_type"],
            is_spell=cast("dict[str, object]", node).get("kind") == "Spell",
            has_x="X" in json.dumps(entry.get("mana_cost", "")),
        )
        phase_draft.compose.ability(node, build)
    assert raised.value.node_kind == "effect:Sacrifice@theirs"

"""The costs and choices both oracle exporters write: chosen taps, shared costs, mana
abilities, payment plans, Phyrexian symbols and tokens that start on the battlefield."""

from __future__ import annotations

from collections.abc import Mapping
from types import SimpleNamespace
from typing import Any, cast

import pytest

from vellum_tools import card_store, forge
from vellum_tools.card_facts import Cards, Unsupported
from vellum_tools.forge_abilities import activate_step, ability_selector
from vellum_tools.forge_payment import record_payment_pick, refuse_unexported_pick
from vellum_tools.mana_symbols import priced_ability_text
from vellum_tools.oracle_tokens import token_script, xmage_token
from vellum_tools.xmage_mana_choice import tapped_as_cost

Json = dict[str, object]

TAP_CHOSEN: Mapping[str, object] = {
    "action": "Tap",
    "of": "Chosen",
    "zone": "Battlefield",
    "count": 1,
}


def cards(name: str, oracle: str, *abilities: Json) -> Cards:
    """The facts of the card `name`, whose abilities are `abilities` in printed order."""
    listed = [{"index": f"Own {i}", **a} for i, a in enumerate(abilities)]
    face = {"name": name, "abilities": listed}
    return Cards({name: {"shape": "Single", "faces": [face]}}, {name: oracle})


def activated(
    mana: str | None = None, *parts: Mapping[str, object], kind: str = "Activated"
) -> Json:
    cost: dict[str, object] = {}
    if parts:
        cost["parts"] = list(parts)
    if mana is not None:
        cost["mana"] = mana
    return {"kind": kind, "cost": cost}


def both(facts: Cards, name: str, index: int = 0) -> tuple[str | None, str]:
    """XMage's and Forge's text for the ability."""
    return (
        facts.ability_text(name, "Own", index),
        ability_selector(facts, name, "Own", index),
    )


def test_a_cost_that_taps_chosen_permanents() -> None:
    name = "Azami, Lady of Scrolls"
    facts = cards(
        name,
        "Tap an untapped Wizard you control: Draw a card.",
        activated(None, TAP_CHOSEN),
    )
    xmage, selector = both(facts, name)
    assert xmage is not None and xmage.startswith("Tap")
    assert selector == "Draw a card"
    step = activate_step(facts, {"player": 0, "card": name, "ability": {"Own": 0}})
    assert step["taps_chosen"] is True
    step["op"] = "activate"
    step["taps"] = ["Fugitive Wizard"]
    answer: Json = {
        "action": "Answer",
        "player": 0,
        "kind": "ChooseObject",
        "pick": {"pick": "Card", "card": "Fugitive Wizard"},
    }
    assert record_payment_pick(step, answer, "choose")
    assert step["tap-chosen"] == [answer["pick"]]
    assert step["taps"] == []


def test_a_cost_of_nothing() -> None:
    name = "Blinking Spirit"
    facts = cards(name, "{0}: Return this creature to its owner's hand.", activated())
    xmage, selector = both(facts, name)
    assert xmage is not None and xmage.startswith("{0}:")
    assert selector == "Return"


def test_abilities_of_one_cost_told_apart_where_the_effect_names_the_card() -> None:
    name = "Darkling Stalker"
    facts = cards(
        name,
        "{B}: Regenerate this creature.\n"
        "{B}: This creature gets +1/+1 until end of turn.",
        activated("{B}"),
        activated("{B}"),
    )
    xmage, selector = both(facts, name, 1)
    assert xmage == "{B}: {this} gets +1/+1"
    assert selector == "gets +1/+1 until"


def test_ninjutsu_and_paired_typecycling_are_named_by_their_keywords() -> None:
    ninja = activated(
        "{1}{U}",
        {"action": "Reveal", "of": "This"},
        {"action": "ReturnToHand", "of": "Chosen", "count": 1},
    )
    facts = cards("Ninja of the Deep Hours", "Ninjutsu {1}{U}", ninja)
    assert both(facts, "Ninja of the Deep Hours") == ("Ninjutsu {1}{U}", "Ninjutsu")

    cycling = activated("{2}", {"action": "Discard", "of": "This"})
    first = {**cycling, "instructions": [{"kind": "Search", "of": "Island"}]}
    second = {**cycling, "instructions": [{"kind": "Search", "of": "Swamp"}]}
    name = "Jhessian Zombies"
    facts = cards(name, "Islandcycling {2}, swampcycling {2}", first, second)
    assert both(facts, name, 1) == ("Swampcycling {2}", "Swampcycling")


@pytest.mark.parametrize(
    "name, parts, paragraph, prefix",
    [
        (
            "Blood Pet",
            [{"action": "Sacrifice", "of": "This"}],
            "Sacrifice this creature: Add {B}.",
            "Sacrifice",
        ),
        (
            "Seton, Krosan Protector",
            [TAP_CHOSEN],
            "Tap an untapped Druid you control: Add {G}.",
            "Tap",
        ),
    ],
)
def test_a_mana_ability_that_does_not_tap_its_source_alone(
    name: str, parts: list[Mapping[str, object]], paragraph: str, prefix: str
) -> None:
    ability = activated(None, *parts, kind="Mana")
    ability["produces"] = {"colors": ["Black"], "amount": 1}
    assert priced_ability_text(ability, [paragraph]) == prefix


def test_xmage_is_told_what_a_mana_ability_taps() -> None:
    name = "Saruli Caretaker"
    ability = activated(None, {"action": "Tap", "of": "This"}, TAP_CHOSEN, kind="Mana")
    facts = cards(name, "", ability)
    actions: list[Json] = [
        {"action": "Activate"},
        {"action": "Answer"},
        {"action": "Assert"},
    ]
    taken: set[int] = set()
    exporter = SimpleNamespace(
        cards=facts,
        index=0,
        taken=taken,
        actions=actions,
        trace=[
            SimpleNamespace(taps=[]),
            SimpleNamespace(taps=[], purpose="choose"),
            SimpleNamespace(taps=[name, "Grizzly Bears"]),
        ],
    )
    assert tapped_as_cost(cast(Any, exporter), "playerA", name, (name, "Own", 0)) == [
        'setChoice(playerA, "Grizzly Bears");'
    ]
    # The answer that picked it is spent, so the exporter does not queue it a second time.
    assert taken == {id(actions[1])}


def test_the_sources_tapped_choose_a_payment_plan() -> None:
    answer: Json = {
        "action": "Answer",
        "player": 0,
        "kind": "PaymentPlan",
        "pick": {"pick": "Plan", "i": 9},
    }
    assert forge.step(answer, cards("Etched Oracle", "")) is None


def test_only_phyrexian_symbols_all_paid_with_mana_reach_forge() -> None:
    def answer(n: int) -> Json:
        pick = {"pick": "Number", "n": n}
        return {"action": "Answer", "player": 0, "kind": "Mode", "pick": pick}

    facts = cards("Gut Shot", "")
    refuse_unexported_pick(None, answer(0), "phyrexian-cost")
    assert forge.step(answer(0), facts, "phyrexian-cost") is None
    with pytest.raises(Unsupported):
        refuse_unexported_pick(None, answer(1), "phyrexian-cost")


def test_a_token_is_placed_as_the_one_the_scenarios_cards_make() -> None:
    store = card_store.STORE
    abomination = token_script(store, "Zombie Token", ["Falcon Abomination"])
    assert abomination == "b_2_2_zombie_decayed"
    overseer = ["Overseer of the Damned"]
    assert token_script(store, "Zombie Token", overseer) == "b_2_2_zombie"
    assert xmage_token("Zombie Token", overseer) == "ZombieToken"
    assert xmage_token("Treasure Token", []) == "TreasureToken"
    assert xmage_token("Goblin Token", ["Glimmer Bairn"]) is None
    assert (
        forge.permanent_text(
            {
                "card": "Zombie Token",
                "tapped": True,
                "face": 0,
                "token": True,
                "counters": None,
            },
            {},
            store,
            overseer,
        )
        == "T:b_2_2_zombie|NoETBTrigs|Tapped"
    )

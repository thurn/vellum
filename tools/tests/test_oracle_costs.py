"""The costs and choices both oracle exporters write: chosen taps, shared costs, mana
abilities, payment plans, Phyrexian symbols and tokens that start on the battlefield."""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import replace
from pathlib import Path
from types import SimpleNamespace
from typing import Any, cast

import pytest

from vellum_tools import card_store, forge, oracle_exports, xmage_java, xmage_waterbend
from vellum_tools.card_facts import Cards, Unsupported
from vellum_tools.forge_abilities import activate_step, ability_selector
from vellum_tools.forge_payment import record_payment_pick, refuse_unexported_pick
from vellum_tools.mana_symbols import priced_ability_text
from vellum_tools.oracle_tokens import token_script, xmage_token
from vellum_tools.xmage import Exporter
from vellum_tools.xmage_costs import phyrexian_life
from vellum_tools.xmage_guards import has_tapped_for_mana_trigger
from vellum_tools.xmage_mana_choice import tapped_as_cost
from vellum_tools.xmage_payment import Payments
from vellum_tools.xmage_tap_order import feeding_prices
from vellum_tools.xmage_trace import (
    ObjectPayment,
    Position,
    resolution_skips,
    waterbend_payment,
)

Json = dict[str, object]

TAP_SELF: Json = {"action": "Tap", "of": "This"}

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


def test_a_card_put_into_a_library_or_revealed_from_a_hand_names_its_cost() -> None:
    name = "Timestream Navigator"
    line = (
        "{2}{U}{U}, {T}, Put this creature on the bottom of its owner's library: Take an "
        "extra turn after this one."
    )
    tap = {"action": "Tap", "of": "This"}
    ability = activated("{2}{U}{U}", tap, {"action": "Bottom", "of": "This"})
    named = both(cards(name, line, ability), name)
    assert named == ("{2}{U}{U}, {T}, Put", "Take an extra")

    name = "Tetzimoc, Primal Death"
    line = (
        "{B}, Reveal this card from your hand: Put a prey counter on target creature."
    )
    ability = activated("{B}", {"action": "Reveal", "of": "This"})
    named = both(cards(name, line, ability), name)
    assert named == ("{B}, Reveal", "Put a prey")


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


def test_a_jace_token_starts_with_its_loyalty_in_both_oracles() -> None:
    store = card_store.STORE
    jace: Json = {
        "card": "Jace Token",
        "tapped": False,
        "face": 0,
        "token": True,
        "counters": {"kind": "Loyalty", "count": 2},
    }
    placed = forge.permanent_text(jace, {}, store, [])
    assert placed == "T:u_empower_jace|NoETBTrigs|Counters:LOYALTY=2"
    faces = cast(xmage_java.Faces, SimpleNamespace(back={}))
    exported = xmage_java.battlefield_card(
        faces, cards("Any", ""), "playerA", jace, "PrecombatMain", 0
    )
    assert exported == [
        "tokenAtStart(playerA, PhaseStep.PRECOMBAT_MAIN, "
        '"JacePlaneswalkerToken", false, CounterType.LOYALTY, 2);'
    ]


def test_learn_is_declined_only_for_the_ability_that_learns() -> None:
    # A decline queued as the other ability resolves would answer the real learn's questions.
    gain: Json = {"kind": "Activated", "instructions": [{"kind": "GainLife"}]}
    learn: Json = {"kind": "Activated", "instructions": [{"kind": "Learn"}]}
    arch: Cards = cards("Arch", "", gain, learn)
    top: Json = {"name": "Arch", "spell": False, "controller": 0}
    before: Position = cast(Position, SimpleNamespace(stack=[top]))

    def declines(own: int) -> list[str]:
        earlier: list[Json] = [
            {"action": "Activate", "card": "Arch", "ability": {"Own": own}}
        ]
        exporter = cast(
            Exporter,
            SimpleNamespace(
                cards=arch,
                actions=earlier,
                trace=[],
                index=len(earlier),
                at=lambda _: "1",
                player=lambda _: "playerA",
            ),
        )
        return list(resolution_skips(exporter, before))

    assert declines(0) == []
    assert len(declines(1)) == 2


def test_a_waterbend_abilitys_mana_is_tapped_by_name() -> None:
    # Left to XMage, the mana paid beside the permanent picked could come from any land.
    def position(taps: list[str], purpose: str) -> Position:
        return Position(
            1, "PrecombatMain", 0, None, purpose, [], [], taps, [], [], [], []
        )

    pick: Json = {
        "action": "Answer",
        "kind": "ManaPayment",
        "pick": {"pick": "Card", "card": "Sub"},
    }
    done: Json = {"action": "Answer", "kind": "ManaPayment", "pick": {"pick": "Done"}}
    paid = waterbend_payment(
        [{"action": "Activate"}, pick, done],
        [
            position([], "priority"),
            position([], "waterbend"),
            position(["Sub"], "waterbend"),
            position(["Island"], "priority"),
        ],
        0,
    )
    assert paid is not None and paid.taps == ["Island"]


@pytest.mark.parametrize("scripted", [True, False])
def test_waterbend_waits_for_a_recorded_choice_after_x(scripted: bool) -> None:
    position = Position(
        1, "PrecombatMain", 0, "Priority", "priority", [], [], [], [], [], [], []
    )
    activate: Json = {"action": "Activate"}
    choose_x: Json = {
        "action": "Answer",
        "kind": "X",
        "pick": {"pick": "Number", "n": 1},
    }
    choose_permanent: Json = {
        "action": "Answer",
        "kind": "ManaPayment",
        "pick": {"pick": "Card", "card": "Cathartic Adept"},
    }
    if scripted:
        actions = [activate, choose_x, choose_permanent]
        trace = [
            position,
            replace(position, kind="X", purpose="x"),
            replace(position, kind="ManaPayment", purpose="waterbend"),
        ]
    else:
        forced = [
            choose_x | {"purpose": "x"},
            choose_permanent | {"purpose": "waterbend"},
        ]
        actions = [activate, {"action": "Resolve"}]
        trace = [position, replace(position, forced=forced)]
    exporter = cast(Any, SimpleNamespace(actions=actions, trace=trace, index=0))
    assert xmage_waterbend.picks_next(exporter)


def test_a_cast_keeps_a_mana_tap_trigger_above_the_spell() -> None:
    source = "Noxious Newt"
    mana_ability = activated(None, {"action": "Tap", "of": "This"}, kind="Mana")
    mana_ability["produces"] = {"colors": ["Green"], "amount": 1}
    trigger_ability: Json = {"kind": "Triggered"}
    facts = cards(
        source,
        "{T}: Add {G}.\nWhenever a creature an opponent controls becomes tapped, draw a card.",
        mana_ability,
        trigger_ability,
    )
    payments = Payments(facts)
    before = Position(
        1, "PrecombatMain", 0, "Priority", "priority", [], [], [], [], [], [], []
    )
    spell: Json = {"name": "Azorius Signet", "spell": True}
    trigger: Json = {"name": "Gideon's Avenger", "spell": False}
    mana: Json = {"source": source, "color": "Green", "amount": 1, "restricted": False}
    paid = replace(before, stack=[spell], taps=[source], mana=[mana])
    assert payments.for_triggering_cast("playerA", before, paid) is None
    assert payments.for_triggering_cast(
        "playerA", before, replace(paid, stack=[spell, trigger])
    ) == (
        'setCastPayment(playerA, "Mana", new ManaTap[] '
        '{new ManaTap("Noxious Newt", "{T}: Add {G}", "Green", 1, false)}, new ObjectTap[] {});'
    )


def test_a_creature_tapped_for_mana_sets_off_a_tap_trigger() -> None:
    text = "Whenever a creature an opponent controls becomes tapped, draw a card."
    trigger: Json = {"kind": "Triggered"}
    avenger = cards("Avenger", text, trigger)
    assert has_tapped_for_mana_trigger(avenger, ["Newt"])


def test_damage_dealt_while_making_mana_keeps_its_trigger_above_the_spell() -> None:
    source = "Llanowar Wastes"
    free = activated(None, TAP_SELF, kind="Mana")
    free["produces"] = {"colors": ["Colorless"], "amount": 1}
    pain = activated(None, TAP_SELF, kind="Mana")
    pain["produces"] = {"colors": ["Black", "Green"], "amount": 1}
    pain["instructions"] = [{"kind": "DealDamage", "player": "You", "count": 1}]
    payments = Payments(
        cards(
            source,
            "{T}: Add {C}.\n{T}: Add {B} or {G}. This land deals 1 damage to you.",
            free,
            pain,
        )
    )
    before = Position(
        1, "PrecombatMain", 0, "Priority", "priority", [], [], [], [], [], [], []
    )
    spell: Json = {"name": "Plumb the Forbidden", "spell": True}
    trigger: Json = {"name": "Chandra's Spitfire", "spell": False}
    mana: Json = {"source": source, "color": "Black", "amount": 1, "restricted": False}
    paid = replace(before, stack=[spell, trigger], taps=[source], mana=[mana])
    assert payments.for_triggering_cast("playerA", before, paid) == (
        'setCastPayment(playerA, "Mana", new ManaTap[] '
        '{new ManaTap("Llanowar Wastes", "{T}: Add {B}", "Black", 1, false)}, '
        "new ObjectTap[] {});"
    )
    assert (
        payments.for_triggering_cast(
            "playerA", before, replace(paid, mana=[{**mana, "color": "Colorless"}])
        )
        is None
    )


def test_a_payment_names_the_taps_of_cradle_and_caverns() -> None:
    tap: Json = {"parts": [{"action": "Tap", "of": "This"}]}
    green: Json = {"colors": ["Green"], "amount": 1}
    made: Json = {"color": "Green", "amount": 1, "restricted": False}

    def lines(facts: Cards, source: str, color: str) -> list[str]:
        mana: list[Json] = [{**made, "source": source, "color": color}]
        return Payments(facts).as_made_taps("playerA", "X", [source], mana)

    # A gained Forest type's ability also starts Gaea's Cradle's own, so the period ends it.
    counted: Json = {"kind": "Mana", "cost": tap, "produces": green}
    changer: Json = {"kind": "Static", "changes_land_types": True}
    cradle = cards(
        "Cradle", "{T}: Add {G} for each creature you control.", counted, changer
    )
    assert 'tapSource(X, playerA, "Cradle", "{T}: Add {G}.");' in lines(
        cradle, "Cradle", "Green"
    )
    # Without its counter XMage asks no color of Gemstone Caverns.
    text = "{T}: Add {C}. If Caverns has a luck counter on it, instead add one mana of any color."
    nothing: Json = {"colors": [], "amount": 0}
    either: Json = {"kind": "Mana", "cost": tap, "produces": nothing}
    caverns = cards("Caverns", text, either)
    said = lines(caverns, "Caverns", "Colorless")
    assert len(said) == 1 and "{T}: Add {C}. If Caverns" in said[0]


def test_an_opponents_grant_does_not_rename_a_lands_own_mana_ability() -> None:
    # Named by the grant's text, Reflecting Pool has no such ability in XMage.
    tap: Json = {"parts": [{"action": "Tap", "of": "This"}]}
    colors = ["White", "Blue", "Black", "Red", "Green"]
    grant: Json = {
        "kind": "Mana",
        "cost": tap,
        "produces": {"colors": colors, "amount": 1},
    }
    facts = Cards(
        {
            "Pool": {"faces": [{"name": "Pool", "abilities": []}]},
            "Guide": {"faces": [{"name": "Guide", "abilities": [], "grants": [grant]}]},
        },
        {
            "Pool": "{T}: Add one mana of any type that a land you control could produce."
        },
    )
    mana: list[Json] = [
        {"source": "Pool", "color": "Green", "amount": 1, "restricted": False}
    ]
    lines = Payments(facts).as_made_taps("playerA", "X", ["Pool"], mana)
    assert lines == [
        'tapReflectedMana(X, playerA, "Pool", '
        '"{T}: Add one mana of any type that a land you control could produce", "Green");'
    ]


def test_an_ability_naming_a_legend_by_its_short_name_is_selected_past_it() -> None:
    oracle = (
        "{W}: If Frodo is a Citizen, it becomes a Scout.\n"
        "{B}: If Frodo is a Scout, it becomes a Rogue."
    )
    facts = cards("Frodo, Sauron's Bane", oracle, activated("{W}"), activated("{B}"))
    assert ability_selector(facts, "Frodo, Sauron's Bane", "Own", 0) == "is a Citizen"


def test_a_permanents_own_tap_trigger_needs_its_own_tap() -> None:
    text = "Corrupted \u2014 Whenever this artifact becomes tapped, each opponent loses 1 life."
    trigger: Json = {"kind": "Triggered"}
    atlas = cards("Atlas", text, trigger)
    assert has_tapped_for_mana_trigger(atlas, ["Atlas"])
    assert not has_tapped_for_mana_trigger(atlas, ["Isle"])


def mana_ability(colors: list[str], mana: str | None = None, amount: int = 1) -> Json:
    ability = activated(mana, {"action": "Tap", "of": "This"}, kind="Mana")
    return ability | {"produces": {"colors": colors, "amount": amount}}


@pytest.mark.parametrize(
    ("oracle", "abilities", "color", "text"),
    [
        (
            "{T}: Add {C}.\n{T}: Add one mana of any type that a Gate you control could produce.",
            [mana_ability(["Colorless"]), mana_ability([], amount=0)],
            "Colorless",
            "{T}: Add {C}",
        ),
        (
            "{T}: Add {B}.\n{2}, {T}: Add {B} for each black creature card in your graveyard.",
            [mana_ability(["Black"]), mana_ability(["Black"], "{2}", 0)],
            "Black",
            "{T}: Add {B}",
        ),
    ],
)
def test_a_tap_nothing_paid_for_uses_the_lands_plain_mana_ability(
    oracle: str, abilities: list[Json], color: str, text: str
) -> None:
    facts = cards("Land", oracle, *abilities)
    mana: Json = {"source": "Land", "color": color, "amount": 1, "restricted": False}
    lines = Payments(facts).as_made_taps("playerA", "X", ["Land"], [mana])
    assert lines == [f'tapSource(X, playerA, "Land", "{text}");']


def test_a_price_is_paid_from_a_source_that_is_not_snow() -> None:
    # Frostwalk Bastion's "{1}{S}" needs the snow mana that a filter land's {1} could spend.
    def made(source: str, color: str, **more: object) -> Json:
        return {"source": source, "color": color, "restricted": False} | more

    taps = ["Bastion", "Lair", "Valley"]
    mana = [
        made("Bastion", "Colorless"),
        made("Lair", "Colorless"),
        made("Valley", "Red", spent=[0, 0, 0, 0, 0, 1]),
    ]
    ordered = [name for name, _ in feeding_prices(taps, mana, {"Bastion"})]
    assert ordered == ["Lair", "Valley", "Bastion"]


def test_chained_prices_name_the_colors_that_pay_them() -> None:
    # A first filter land's black would otherwise pay the second's {1}, being
    # ahead of blue in the order XMage pays generic mana from the pool.
    tap: Json = {"parts": [{"action": "Tap", "of": "This"}]}
    fixed: Json = {"colors": ["Blue"], "amount": 1}
    any_color: Json = {"colors": ["White", "Blue", "Black"], "amount": 1}
    ability: Json = {
        "kind": "Mana",
        "cost": {"mana": "{1}", **tap},
        "produces": any_color,
    }
    text = "{1}, {T}: Add one mana of any color."
    facts = Cards(
        {
            name: {
                "shape": "Single",
                "faces": [{"name": name, "abilities": [{"index": "Own 0", **a}]}],
            }
            for name, a in [
                ("Grotto", ability),
                ("Cave", ability),
                ("Isle", {"kind": "Mana", "cost": tap, "produces": fixed}),
            ]
        },
        {"Grotto": text, "Cave": text, "Isle": "{T}: Add {U}."},
    )

    def made(source: str, color: str, **more: object) -> Json:
        return {
            "source": source,
            "color": color,
            "amount": 1,
            "restricted": False,
        } | more

    mana = [
        made("Isle", "Blue"),
        made("Isle", "Blue"),
        made("Grotto", "Black", spent=[0, 1, 0, 0, 0, 0]),
        made("Cave", "Black", spent=[0, 1, 0, 0, 0, 0]),
    ]
    taps = ["Isle", "Isle", "Grotto", "Cave"]
    lines = Payments(facts).as_made_taps("playerA", "X", taps, mana)
    for name in ("Grotto", "Cave"):
        assert f'tapSource(X, playerA, "{name}", "{text[:-1]}", "Blue");' in lines


def test_setup_untaps_either_players_land_and_names_a_caverns_type() -> None:
    cavern = (
        "As this land enters, choose a creature type.\n"
        "{T}: Add one mana of any color. Spend this mana only to cast a creature spell "
        "of the chosen type."
    )
    facts: Cards = Cards({}, {"Cavern": cavern, "Thicket": "This land enters tapped."})
    faces: xmage_java.Faces = cast(
        xmage_java.Faces,
        SimpleNamespace(back={}, sagas={}, defense={}, loyalty={}, oracle={}),
    )

    def setup(card: str) -> str:
        permanent: Json = {"card": card, "tapped": False, "face": 0, "counters": None}
        return "\n".join(
            xmage_java.battlefield_card(
                faces, facts, "playerA", permanent, "PrecombatMain", 0
            )
        )

    assert 'setChoice(playerA, "Kithkin");' in setup("Cavern")
    assert "untapAtStart(playerA, playerA" in setup("Thicket")


def test_a_payment_names_unrestricted_pay_life_mana_abilities() -> None:
    pay_life: Json = {
        "kind": "Mana",
        "cost": {
            "parts": [
                {"action": "Tap", "of": "This"},
                {"action": "Life", "amount": 1},
            ]
        },
        "produces": {"colors": ["Black"], "amount": 1},
    }
    facts = cards("Ifnir Deadlands", "{T}, Pay 1 life: Add {B}.", pay_life)
    mana: list[Json] = [
        {
            "source": "Ifnir Deadlands",
            "color": "Black",
            "amount": 1,
            "restricted": False,
        }
    ]
    lines = Payments(facts).as_made_taps("playerA", "X", ["Ifnir Deadlands"], mana)
    assert (
        'tapSource(X, playerA, "Ifnir Deadlands", "{T}, Pay 1 life: Add {B}");' in lines
    )


def test_payment_position_steps_past_discard_cost_choice() -> None:
    from vellum_tools.payment_trace import paying_position

    actions: list[Json] = [
        {"action": "Activate", "player": 0, "card": "Stalking Bloodsucker"},
        {"action": "Answer", "player": 0, "kind": "ChooseObject"},
        {"action": "Resolve"},
    ]
    trace: list[Json] = [
        {"taps": [], "paying_objects": False},
        {"taps": [], "paying_objects": True},
        {"taps": ["Gateway Plaza", "Caves of Koilos"], "paying_objects": False},
    ]
    found = paying_position(actions, trace, 0)
    assert found is not None
    assert found[0] == 2
    assert found[1]["taps"] == ["Gateway Plaza", "Caves of Koilos"]


@pytest.mark.parametrize(
    ("count", "written"),
    [(5, "Pay {E}{E}{E}{E}{E}"), (6, "Pay six {E}"), (8, "Pay eight {E}")],
)
def test_an_energy_cost_of_six_or_more_is_spelled_as_a_number(
    count: int, written: str
) -> None:
    ability: Json = {
        "kind": "Activated",
        "cost": {
            "parts": [{"action": "PayCounters", "counter": "Energy", "count": count}]
        },
        "instructions": [{"kind": "Draw"}],
    }
    source = cards("Energy Source", f"{written}: Draw three cards.", ability)
    text = source.ability_text("Energy Source", "Own", 0)
    assert text is not None
    assert text.startswith(f"{written}:")
    assert ability_selector(source, "Energy Source", "Own", 0) == "Draw three cards"


def test_both_oracles_export_a_changed_snapshot_on_the_same_decklists(
    tmp_path: Path,
) -> None:
    def exported(life: int) -> oracle_exports.Exports:
        player: Json = {
            "life": 20,
            "library": ["Plains"],
            "hand": [],
            "battlefield": [],
            "graveyard": [],
            "exile": [],
        }
        entry: Json = {
            "card": "Plains",
            "name": "starting life",
            "setup": {
                "seed": 0,
                "turn": 1,
                "step": "PrecombatMain",
                "active": 0,
                "players": [{**player, "life": life}, player],
            },
            "snapshot": 0,
            "actions": [
                {
                    "action": "Assert",
                    "assertion": {"assert": "Life", "player": 0, "life": life},
                }
            ],
            "trace": [
                {
                    "turn": 1,
                    "step": "PrecombatMain",
                    "active": 0,
                    "decider": 0,
                    "kind": "Priority",
                    "stack": [],
                    "flips": [],
                    "forced": [],
                    "taps": [],
                }
            ],
        }
        return oracle_exports.Exports.prepare([entry], tmp_path, cards={"Plains"})

    original, changed = exported(20), exported(16)
    for exports in (original, changed):
        assert exports.xmage[0].unsupported is None
        assert len(exports.forge) == 1
        assert exports.skipped == []
    assert original.xmage[0].body != changed.xmage[0].body
    assert original.forge[0]["steps"] != changed.forge[0]["steps"]
    assert original.keys() != changed.keys()


def test_a_reflected_mana_choice_is_attached_to_its_tap() -> None:
    text = (
        "{T}: Add one mana of any color that a land an opponent controls could produce"
    )
    orchard = cards("Exotic Orchard", text + ".")
    made: list[Json] = [
        {"source": "Exotic Orchard", "color": "Black", "amount": 1, "restricted": False}
    ]
    assert Payments(orchard).pay(
        "playerA", "X", False, ["Exotic Orchard"], made, None
    ) == [f'tapReflectedMana(X, playerA, "Exotic Orchard", "{text}", "Black");']


def test_replays_the_complete_product_of_one_tap_after_a_land_type_change() -> None:
    changer: Json = {"kind": "Static", "changes_land_types": True}
    tap: Json = {
        "kind": "Mana",
        "cost": {"parts": [TAP_SELF]},
        "produces": {"colors": [], "amount": 0},
    }
    oracle_cards = cards(
        "Everglades",
        "{T}: Add {C}{B}.\nEach land is a Swamp in addition to its other land types.",
        tap,
        changer,
    )
    made: list[Json] = [
        dict[str, object](source="Everglades", color=color, amount=1, restricted=False)
        for color in ("Black", "Colorless")
    ]
    assert Payments(oracle_cards).as_made_taps(
        "playerA", "X", ["Everglades"], made
    ) == ['tapSource(X, playerA, "Everglades", "{T}: Add {C}{B}");']


def test_replays_gained_swamp_mana_without_removing_storage_counters() -> None:
    tap: Json = {
        "kind": "Mana",
        "cost": {
            "parts": [
                TAP_SELF,
                {
                    "action": "RemoveCounters",
                    "of": "This",
                    "counter": "Storage",
                    "counted": "any number of",
                },
            ]
        },
        "produces": {"colors": [], "amount": 0},
    }
    oracle_cards = cards(
        "Bottomless Vault",
        "{T}, Remove any number of storage counters from this land: Add {B} for each storage counter removed this way.\n"
        "Each land is a Swamp in addition to its other land types.",
        tap,
        dict[str, object](kind="Static", changes_land_types=True),
    )
    made: list[Json] = [
        {
            "source": "Bottomless Vault",
            "color": "Black",
            "amount": 1,
            "restricted": False,
        }
    ]
    assert Payments(oracle_cards).as_made_taps(
        "playerA", "X", ["Bottomless Vault"], made
    ) == ['tapSource(X, playerA, "Bottomless Vault", "{T}: Add {B}");']


def test_a_land_with_every_basic_type_replays_the_color_it_made() -> None:
    tap: Json = {
        "kind": "Mana",
        "cost": {"parts": [TAP_SELF]},
        "produces": {"colors": ["Green", "White"], "amount": 1},
    }
    oracle_cards = cards(
        "Arctic Flats",
        "{T}: Add {G} or {W}.\nLands you control are every basic land type in addition to their other types.",
        tap,
        dict[str, object](kind="Static", changes_land_types=True),
    )
    made: list[Json] = [
        {"source": "Arctic Flats", "color": "Green", "amount": 1, "restricted": False}
    ]
    assert Payments(oracle_cards).as_made_taps(
        "playerA", "X", ["Arctic Flats"], made
    ) == ['tapChangedMana(X, playerA, "Arctic Flats", "{G}", "Green", "");']


def test_a_cast_payment_marks_a_multi_mana_taps_color_as_a_choice() -> None:
    text = "{T}: Add three mana of any one color"
    tap: Json = {
        "kind": "Mana",
        "cost": {"parts": [TAP_SELF]},
        "produces": {
            "colors": ["White", "Blue", "Black", "Red", "Green"],
            "amount": 3,
        },
    }
    oracle_cards = cards("Lotus Field", text + ".", tap)
    made: list[Json] = [
        {"source": "Lotus Field", "color": "Green", "amount": 3, "restricted": False}
    ]
    command = Payments(oracle_cards).for_cast(
        "playerA", ObjectPayment("convoke", [], [], ["Lotus Field"], made)
    )
    assert f'new ManaTap("Lotus Field", "{text}", "Green", 3, true)' in command


def test_phyrexian_life_choice_waits_for_the_spells_x_prompt() -> None:
    lines: list[str] = []
    answer = {"action": "Answer", "kind": "Mode", "pick": {"n": 1}}
    fake = SimpleNamespace(
        index=0,
        trace=[
            SimpleNamespace(forced=[]),
            SimpleNamespace(forced=[], purpose="phyrexian-cost"),
        ],
        actions=[{"action": "Cast"}, answer],
        emit=lines.append,
        at=lambda p: "1, PhaseStep.PRECOMBAT_MAIN",
    )
    phyrexian_life(cast(Exporter, fake), "playerA", "{X}{G/P}")
    assert lines == ['setOptionalChoice(playerA, 1, PhaseStep.PRECOMBAT_MAIN, "Yes");']

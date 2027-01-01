"""The XMage exporter's rules over the dump's card descriptions, on made-up cards: each rule
stands for a difference between Vellum's questions and XMage's, read from what a card does.
"""

import pytest

from vellum_tools.card_facts import Cards, Json, Unsupported, payment_position
from vellum_tools.forge_abilities import ability_selector
from vellum_tools.trigger_facts import (
    first_trigger_text,
    forge_trigger_pick,
    is_batched_trigger,
    trigger_selector,
    xmage_trigger_text,
)
from vellum_tools.xmage_java import trigger_order_choice
from vellum_tools.xmage_cast_choices import cast_answers
from vellum_tools import xmage_classes, xmage_costs
from vellum_tools.xmage_take import hidden_pick_directly
from vellum_tools.xmage_choice_kinds import choose_as_targets

TAP: Json = {"action": "Tap", "of": "This"}
SACRIFICE: Json = {"action": "Sacrifice", "of": "This"}


def card(*abilities: Json, **face: object) -> Json:
    return {"faces": [{"name": "Gadget", "abilities": list(abilities), **face}]}


def ability(i: int, kind: str, *instructions: Json, **rest: object) -> Json:
    return {
        "index": f"Own {i}",
        "kind": kind,
        "instructions": list(instructions),
        **rest,
    }


def does(kind: str, **rest: object) -> Json:
    return {"kind": kind, **rest}


def mana(
    i: int, *colors: str, amount: int = 1, parts: list[Json] | None = None
) -> Json:
    cost = {"parts": parts if parts is not None else [TAP]}
    produces = {"colors": list(colors), "amount": amount}
    return ability(i, "Mana", does("AddMana"), cost=cost, produces=produces)


def gadget(*abilities: Json, **face: object) -> Cards:
    return Cards({"Gadget": card(*abilities, **face)})


def loyalty(i: int, amount: int) -> Json:
    return ability(
        i, "Loyalty", cost={"parts": [{"action": "Loyalty", "amount": amount}]}
    )


def test_a_loyalty_abilitys_text_is_its_loyalty_change_and_first_words() -> None:
    # Another planeswalker's "+2:" would match a bare "+2:" too. The Oracle text writes a
    # minus sign where XMage writes a hyphen.
    oracle = "+2: Draw a card.\n0: Scry two.\n\u22123: Exile target creature."
    described: Json = {
        "Gadget": card(loyalty(0, 2), loyalty(1, 0), loyalty(2, -3)),
    }
    cards = Cards(described, {"Gadget": oracle})
    texts = [cards.ability_text("Gadget", "Own", i) for i in range(3)]
    assert texts == ["+2: Draw a card.", "0: Scry two.", "-3: Exile target creature."]
    assert Cards(described, {}).ability_text("Gadget", "Own", 0) is None


def test_an_ability_that_starts_with_the_cards_name_is_told_from_its_twin() -> None:
    # Chandra, Heart of Fire's second "+1:" starts "Chandra deals". Named by its cost alone, it
    # would be XMage's first "+1:", which discards the player's hand.
    oracle = "+1: Discard your hand.\n+1: Gadget deals 2 damage to any target."
    described: Json = {"Gadget": card(loyalty(0, 1), loyalty(1, 1))}
    cards = Cards(described, {"Gadget": oracle})
    texts = [cards.ability_text("Gadget", "Own", i) for i in range(2)]
    assert texts == ["+1: Discard your hand.", "+1: {this} deals 2"]


def test_adding_mana_and_drawing_have_the_same_loyalty_cost() -> None:
    oracle = "+1: Add {R}{R}{R}. Spend this mana only to cast spells.\n+1: Draw a card.\n-3: Scry two."
    described: Json = {"Gadget": card(loyalty(0, 1), loyalty(1, 1), loyalty(2, -3))}
    cards = Cards(described, {"Gadget": oracle})
    assert cards.ability_text("Gadget", "Own", 0) == "+1: Add {R}{R}{R}"
    assert cards.ability_text("Gadget", "Own", 1) == "+1: Draw a card."


def test_an_activated_abilitys_text_is_its_cost_in_xmages_order() -> None:
    sacrifice = {"mana": "{1}", "parts": [TAP, SACRIFICE]}
    counter = {"action": "RemoveCounter", "counter": "Story", "of": "This"}
    story = {"mana": "{W}", "parts": [TAP, counter]}
    cards = gadget(
        ability(0, "Activated", does("Destroy"), cost=sacrifice),
        ability(1, "Activated", does("Draw"), cost=story),
    )
    texts = [cards.ability_text("Gadget", "Own", i) for i in range(2)]
    assert texts == ["{1}, {T}, Sacrifice", "{W}, {T}, Remove a story counter"]


def test_a_cost_that_removes_several_counters_spells_out_how_many() -> None:
    # Experiment One's "Remove two +1/+1 counters from this creature: Regenerate it."
    two = {"action": "RemoveCounters", "counter": "PlusOne", "count": 2, "of": "This"}
    cards = gadget(ability(0, "Activated", does("Regenerate"), cost={"parts": [two]}))
    assert cards.ability_text("Gadget", "Own", 0) == "Remove two +1/+1 counters"


def test_a_cost_that_takes_one_counter_from_a_chosen_object_says_a() -> None:
    # Rift Elemental's "Remove a time counter from a permanent you control or suspended card".
    one = {"action": "RemoveCounter", "counter": "Time", "count": 1, "of": "Chosen"}
    cost = {"mana": "{1}{R}", "parts": [one]}
    cards = gadget(ability(0, "Activated", does("Modify"), cost=cost))
    text = "{1}{R}, Remove a time counter from"
    assert cards.ability_text("Gadget", "Own", 0) == text


def test_a_full_cost_goes_on_with_the_first_words_of_its_oracle_text() -> None:
    # A land's "{T}: Add" would match a bare "{T}:" too.
    oracle = "{T}: Add {U}.\n{2}, {T}: Draw a card, then discard a card."
    described: Json = {
        "Gadget": card(
            ability(0, "Activated", does("Draw"), cost={"mana": "{2}", "parts": [TAP]})
        )
    }
    cards = Cards(described, {"Gadget": oracle})
    assert cards.ability_text("Gadget", "Own", 0) == "{2}, {T}: Draw a card,"
    assert Cards(described, {}).ability_text("Gadget", "Own", 0) is None


def test_a_single_dynamic_tap_mana_ability_uses_its_prefix() -> None:
    dynamic = mana(0, amount=0)
    oracle = {"Gadget": "{T}: Add one mana of any of the exiled card's colors."}
    assert (
        Cards({"Gadget": card(dynamic)}, oracle).tap_mana_text("Gadget", "Own", 0)
        == "{T}: Add"
    )
    assert (
        Cards({"Gadget": card(dynamic, mana(1, "Blue"))}, oracle).tap_mana_text(
            "Gadget", "Own", 0
        )
        is None
    )


def test_keyword_costs_are_written_as_their_keyword() -> None:
    discard = {"mana": "{2}", "parts": [{"action": "Discard", "of": "This"}]}
    bend = {"action": "Tap", "of": "Chosen", "for_generic": 4}
    cards = gadget(
        ability(0, "Activated", does("Draw", count=1), cost=discard),
        ability(1, "Activated", does("Scry"), cost={"mana": "{4}", "parts": [bend]}),
    )
    assert cards.ability_text("Gadget", "Own", 0) == "Cycling"
    assert cards.ability_text("Gadget", "Own", 1) == "waterbend {4}"
    exhausted = ability(
        0,
        "Activated",
        does("Scry"),
        cost={"mana": "{4}", "parts": [bend]},
        limit="Exhaust",
    )
    assert (
        gadget(exhausted).ability_text("Gadget", "Own", 0)
        == "Exhaust &mdash; waterbend {4}"
    )


def test_a_granted_ability_is_found_on_the_one_card_that_grants() -> None:
    crew = {"action": "Tap", "of": "Chosen", "other": True, "total_power": 3}
    grant: Json = {"index": "Grant 0", "kind": "Activated", "cost": {"parts": [crew]}}
    granter = {"faces": [{"name": "Rigger", "abilities": [], "grants": [grant]}]}
    cards = Cards({"Gadget": card(), "Rigger": granter})
    assert cards.ability_text("Gadget", "Granted", 0) == "Crew 3"
    both = Cards({"Gadget": card(), "Rigger": granter, "Other": granter})
    assert both.ability_text("Gadget", "Granted", 0) is None


def test_a_granted_abilitys_text_is_read_on_the_card_that_grants_it() -> None:
    # A copy of an Island keeps the copier's ability, written on the copier.
    cost = {"mana": "{2}", "parts": [TAP]}
    grant: Json = {"index": "Grant 0", "kind": "Activated", "cost": cost}
    stage = {"faces": [{"name": "Stage", "abilities": [], "grants": [grant]}]}
    oracle = "{T}: Add {C}.\n{2}, {T}: This land becomes a copy of target land."
    cards = Cards({"Island": card(), "Stage": stage}, {"Stage": oracle})
    assert cards.written_on("Island", "Granted") == "Stage"
    assert cards.written_on("Island", "Own") == "Island"
    # XMage writes the card's name where the text says "This land": the cost alone.
    assert cards.ability_text("Island", "Granted", 0) == "{2}, {T}:"


def test_a_source_with_one_mana_ability_taps_by_its_text() -> None:
    assert (
        gadget(mana(0, "Colorless", amount=2)).mana_text("Gadget") == "{T}: Add {C}{C}"
    )
    assert not gadget(mana(0, "Colorless")).mana_choice("Gadget")


def test_a_source_of_several_kinds_of_mana_is_left_to_xmage() -> None:
    dual = gadget(mana(0, "White"), mana(1, "Blue"))
    assert dual.mana_text("Gadget") is None
    assert dual.mana_choice("Gadget")
    back = {"name": "Spring", "abilities": [mana(0, "Blue")]}
    modal = Cards({"Gadget": {"faces": [{"name": "Gadget", "abilities": []}, back]}})
    assert modal.mana_choice("Spring")
    assert modal.mana_text("Spring") is None


def test_a_source_sacrificed_for_any_color_cannot_be_replayed() -> None:
    treasure = mana(0, "White", "Blue", parts=[TAP, SACRIFICE])
    assert gadget(treasure).sacrificed_for_mana_of_any_color("Gadget")
    assert not gadget(mana(0, "White")).sacrificed_for_mana_of_any_color("Gadget")


def test_a_source_of_restricted_mana_taps_by_the_ability_that_made_it() -> None:
    # A land like Cavern of Souls: {C}, or restricted mana of any color.
    restricted = mana(1, "White", "Blue", "Black", "Red", "Green")
    cavern = gadget(mana(0, "Colorless"), {**restricted, "restricted": True})
    assert cavern.restricted_mana("Gadget")
    made: Json = {"source": "Gadget", "color": "Blue", "restricted": True}
    assert cavern.made_text("Gadget", made) == "{T}: Add one mana of any color"
    made = {"source": "Gadget", "color": "Colorless", "restricted": False}
    assert cavern.made_text("Gadget", made) == "{T}: Add {C}"
    made = {"source": "Gadget", "color": "Blue", "restricted": False}
    assert cavern.made_text("Gadget", made) is None


def test_a_granted_ability_that_costs_life_taps_for_what_the_free_one_cannot_make() -> (
    None
):
    life: Json = {"action": "Life", "amount": 1}
    grant = mana(0, "White", "Blue", "Black", "Red", "Green", parts=[TAP, life])
    granter = {"faces": [{"name": "Granter", "abilities": [], "grants": [grant]}]}
    cards = Cards({"Gadget": card(mana(0, "Colorless")), "Granter": granter})
    made: Json = {"source": "Gadget", "color": "Colorless", "restricted": False}
    assert cards.made_text("Gadget", made) == "{T}: Add {C}"
    made = {"source": "Gadget", "color": "Red", "restricted": False}
    text = cards.made_text("Gadget", made)
    assert text == "{T}, Pay 1 life: Add one mana of any color"
    assert cards.made_text("Gadget", {**made, "restricted": True}) is None


def test_a_grant_can_be_replayed_when_a_land_type_change_removes_printed_mana() -> None:
    grant = mana(0, "White", "Blue", "Black", "Red", "Green")
    cards = Cards(
        {
            "Gadget": card(mana(0, "White")),
            "Granter": {
                "faces": [{"name": "Granter", "abilities": [], "grants": [grant]}]
            },
        }
    )
    made: Json = {"source": "Gadget", "color": "White", "restricted": False}
    assert cards.made_text("Gadget", made) == "{T}: Add {W}"
    assert (
        cards.made_text("Gadget", made, grants_first=True)
        == "{T}: Add one mana of any color"
    )


def test_a_grant_of_three_mana_is_named_in_the_words_its_granter_quotes() -> None:
    grant = mana(0, "White", "Blue", "Black", "Red", "Green", amount=3)
    text = "{T}: Add three mana of any one color"
    granter = {"faces": [{"name": "Granter", "abilities": [], "grants": [grant]}]}
    cards = Cards(
        {"Gadget": card(mana(0, "Blue")), "Granter": granter},
        {"Gadget": "({T}: Add {U}.)", "Granter": f'Lands you control have "{text}."'},
    )
    made: Json = {"source": "Gadget", "color": "White", "restricted": False}
    assert cards.made_text("Gadget", {**made, "amount": 3}) == text
    assert cards.made_text("Gadget", made) is None


def test_select_the_sacrifice_ability_even_when_both_can_make_white() -> None:
    tap = mana(0, "White")
    spend = mana(1, "White", "Blue", "Black", "Red", "Green", parts=[TAP, SACRIFICE])
    text = "{T}, Sacrifice this land: Add one mana of any color"
    cards = Cards(
        {"Gadget": card(tap, spend)}, {"Gadget": f"{{T}}: Add {{W}}.\n{text}."}
    )
    assert cards.priced_activation_text("Gadget", "Own", 1) == "{T}, Sacrifice"
    made: Json = {"source": "Gadget", "color": "White", "restricted": False}
    assert cards.priced_made_text("Gadget", [made]) is None


def test_a_paid_price_selects_the_ability_a_station_symbol_gives() -> None:
    own = mana(0, "Green")
    granted: Json = {
        "index": "Grant 0",
        "kind": "Mana",
        "cost": {"mana": "{G}", "parts": [TAP]},
        "produces": {"colors": [], "amount": 0},
    }
    cards = Cards(
        {"Gadget": card(own, grants=[granted])},
        {
            "Gadget": "{T}: Add {G}.\n"
            "12+ | {G}, {T}: Add {G} for each creature you control."
        },
    )
    made: Json = {"source": "Gadget", "color": "Green", "restricted": False}
    priced = "{G}, {T}: Add {G} for each creature you control"
    assert cards.priced_made_text("Gadget", [made], paid=True) == priced
    assert cards.priced_made_text("Gadget", [made]) is None


def test_made_text_distinguishes_mana_amount() -> None:
    # A depletion land like Svyelunite Temple makes {U} on {T} or {U}{U} on {T}, Sacrifice:
    # made_text matches only the {T} ability when amount is 1, and None when amount is 2.
    temple = gadget(
        mana(0, "Blue"),
        mana(1, "Blue", amount=2, parts=[TAP, SACRIFICE]),
    )
    assert (
        temple.made_text(
            "Gadget",
            {"source": "Gadget", "color": "Blue", "amount": 1, "restricted": False},
        )
        == "{T}: Add {U}"
    )
    assert (
        temple.made_text(
            "Gadget",
            {"source": "Gadget", "color": "Blue", "amount": 2, "restricted": False},
        )
        is None
    )


def test_a_payment_comes_after_the_choices_made_while_casting() -> None:
    cast: Json = {"action": "Cast", "card": "Elk"}
    asked: Json = {"action": "Assert", "assertion": {"assert": "Decision"}}
    plan: Json = {"action": "Answer", "kind": "PaymentPlan"}
    actions: list[Json] = [cast, asked, plan, asked, {"action": "Resolve"}]
    # Past the assertion that a plan is asked and the plan's answer.
    trace: list[Json] = [{}, {}, {}, {"taps": ["Island"]}, {}]
    assert payment_position(actions, trace, 0) == 3


def test_casting_options_are_asked_by_their_kind_and_cost() -> None:
    impending: Json = {"bit": 0, "alternative": True, "keyword": "Impending"}
    impending["cost"] = {"mana": "{2}"}
    evoke: Json = {"bit": 1, "alternative": True, "keyword": "Evoke"}
    evoke["cost"] = {"parts": [{"action": "Exile", "of": "Chosen", "zone": "Hand"}]}
    kicker = {
        "bit": 2,
        "alternative": False,
        "keyword": "Kicker",
        "cost": {"mana": "{1}"},
    }
    cards = gadget(casting=[kicker, evoke, impending])
    assert cast_answers(cards, "Gadget") == [
        ("Cast with Impending", "Cast with no"),
        ("Cast with Evoke", "Cast with no"),
        ("Yes", "No"),
    ]
    assert cards.casting_bit("Gadget", "Overload") is None
    overload = {"bit": 0, "alternative": True, "keyword": "Overload", "cost": {}}
    assert gadget(casting=[overload]).casting_bit("Gadget", "Overload") == 0


def test_zone_permissions_leave_the_following_cost_at_its_printed_bit() -> None:
    cards = gadget(
        casting=[
            {"bit": 0, "alternative": False, "keyword": "FromGraveyard"},
            {"bit": 1, "alternative": False, "keyword": "FromExile"},
            {"bit": 2, "alternative": False, "keyword": "Kicker"},
        ]
    )
    assert cast_answers(cards, "Gadget") == [("", None), ("", None), ("Yes", "No")]


def test_what_resolving_a_card_does_picks_the_questions_xmage_asks() -> None:
    target: Json = {"kind": "SpellOrPermanent", "count": 1}
    pays = does("Unless", cost={"mana": "{2}"}, player="ControllerOf Target 0")
    cards = gadget(
        ability(0, "Spell", pays, does("Counter"), targets=[target]),
        ability(1, "Triggered", does("Scry", count=1), trigger="Enters"),
    )
    assert cards.targets_in_cast("Gadget")
    assert cards.unless_pays("Gadget")
    upkeep = gadget(ability(0, "Triggered", pays, trigger="Step(Upkeep)"))
    assert not upkeep.unless_pays("Gadget")
    assert cards.scries("Gadget")
    assert not cards.untaps_up_to("Gadget")
    assert cards.may_choose("Gadget") is None
    assert cards.takes("Gadget") is None
    assert not cards.choices_as_targets("Gadget")


def test_what_an_unless_asks_its_player_to_do_is_read_from_its_cost() -> None:
    tap: Json = {"parts": [{"action": "Tap", "of": "Chosen", "zone": "Battlefield"}]}
    cards = gadget(ability(0, "Triggered", does("Unless", cost=tap), trigger="Enters"))
    assert cards.unless("Gadget", "Tap")
    assert not cards.unless("Gadget", "Sacrifice")


def test_choices_among_cards_go_to_the_queue_their_instruction_says() -> None:
    choose = gadget(ability(0, "Triggered", does("Choose", optional=True)))
    assert choose.may_choose("Gadget") == (False, "setChoice")
    assert not choose.hidden_pick("Gadget")
    hidden = gadget(ability(0, "Spell", does("Choose", optional=True, hidden=True)))
    assert hidden.hidden_pick("Gadget")
    assert not hidden_pick_directly(hidden, "Gadget")
    for objects in ("LookedAt", "HandOrGraveyard"):
        direct = gadget(
            ability(
                0, "Spell", does("Choose", optional=True, hidden=True, objects=objects)
            )
        )
        assert hidden_pick_directly(direct, "Gadget")
    swap = gadget(ability(0, "Activated", does("AuraSwap")))
    assert hidden_pick_directly(swap, "Gadget")
    reveal = gadget(ability(0, "Triggered", does("Dig", count=4, take="MayReveal")))
    assert reveal.may_choose("Gadget") == (True, "addTarget")
    assert reveal.takes("Gadget") is None
    take = gadget(ability(0, "Spell", does("Dig", count=5, take=2)))
    assert take.takes("Gadget") == 2
    cloaked: Json = {"count": 2, "up_to": False, "to": "BattlefieldFaceDown(Cloak)"}
    cloak = gadget(ability(0, "Spell", does("Dig", count=5, take=cloaked)))
    assert cloak.takes("Gadget") == 2
    put_back = gadget(ability(0, "Loyalty", does("PutBack", count=2)))
    assert put_back.choices_as_targets("Gadget")
    assert not choose_as_targets(put_back, "Gadget")
    bolster = gadget(ability(0, "Triggered", does("Bolster")))
    assert bolster.choices_as_targets("Gadget")
    assert choose_as_targets(bolster, "Gadget")
    search = gadget(ability(0, "Spell", does("Search", player="You", count=2)))
    assert search.choices_as_targets("Gadget")
    assert not choose_as_targets(search, "Gadget")


def test_permanents_chosen_to_exile_are_targets_where_xmages_class_asks_for_them(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    exiles = gadget(
        ability(0, "Spell", does("ChooseCards"), does("Exile", objects="Those"))
    )
    monkeypatch.setattr(
        xmage_classes, "uses", lambda _card, name: "chooseTarget" in name
    )
    assert choose_as_targets(exiles, "Gadget")
    monkeypatch.setattr(xmage_classes, "uses", lambda _card, _name: False)
    assert not choose_as_targets(exiles, "Gadget")


def test_linked_exile_from_hand_uses_xmages_optional_or_mandatory_queue() -> None:
    choose = does("Choose", player="You", objects="InZoneOf Hand")
    exile = does("ExileLinked", objects="Those")
    mandatory = gadget(ability(0, "Loyalty", choose, exile))
    assert mandatory.choices_as_targets("Gadget")
    assert mandatory.may_choose("Gadget") is None

    optional = gadget(ability(0, "Triggered", choose | {"optional": True}, exile))
    assert not optional.choices_as_targets("Gadget")
    assert optional.may_choose("Gadget") == (True, "setChoice")


def test_searches_are_told_apart_by_who_searches_and_whether_they_may() -> None:
    may = gadget(
        ability(0, "Triggered", does("Search", may=True, player="You", count=1))
    )
    assert may.may_search("Gadget")
    assert may.choices_as_targets("Gadget")
    assert not may.search_by_each_player("Gadget")
    each = does("Search", player="EachPlayer", count="ThoseOf")
    losers = gadget(ability(0, "Spell", does("Exile"), each))
    assert losers.search_by_each_player("Gadget")
    assert not losers.may_search("Gadget")


def test_two_triggers_on_one_event_are_told_apart_by_the_written_ones_text() -> None:
    oracle = "Flying\nWhen this creature enters, tap target creature.\nEvoke {1}"
    evoke = {"bit": 0, "alternative": True, "keyword": "Evoke", "cost": {"mana": "{1}"}}
    written = ability(0, "Triggered", does("Tap"), trigger="Enters")
    keyword = ability(
        1, "Triggered", does("Sacrifice"), trigger="Enters", trigger_if_paid="Evoke"
    )
    described: Json = {"Gadget": card(written, keyword, casting=[evoke])}
    cards = Cards(described, {"Gadget": oracle})
    assert first_trigger_text(cards, "Gadget") == "When {this} enters, tap"
    # Vellum's first is the keyword's trigger: the card's name answers.
    first: Json = {"Gadget": card(keyword, written, casting=[evoke])}
    assert first_trigger_text(Cards(first, {"Gadget": oracle}), "Gadget") is None
    # One trigger per event needs no text; two with no written one cannot be told apart.
    assert first_trigger_text(Cards({"Gadget": card(written)}, {}), "Gadget") is None
    with pytest.raises(Unsupported):
        first_trigger_text(Cards({"Gadget": card(written, written)}, {}), "Gadget")


def test_a_name_of_two_words_is_all_replaced_in_the_first_trigger() -> None:
    """Soulbond gives two enters triggers with no paragraph, and the written one names the card
    before and after its comma."""
    name = "Donna Noble"
    soulbond = [ability(i, "Triggered", does("Pair"), trigger="Enters") for i in (0, 1)]
    written = ability(2, "Triggered", does("DealDamage"), trigger="IsDealtDamage")
    described: Json = {
        name: {"faces": [{"name": name, "abilities": [*soulbond, written]}]}
    }
    start = "a creature it's paired with is dealt damage,"
    oracle = f"Soulbond\nWhenever {name} or {start} {name} deals that much damage."
    cards = Cards(described, {name: oracle})
    assert first_trigger_text(cards, name) == f"Whenever {{this}} or {start}"


def test_same_source_triggers_are_selected_by_ability_number() -> None:
    written = ability(2, "Triggered", does("Tap"), trigger="Enters")
    evoke = ability(1, "Triggered", does("Sacrifice"), trigger="Enters")
    evoke["trigger_if_paid"] = "Evoke"
    other = ability(3, "Triggered", does("Tap"), trigger="Enters")
    oracle = (
        "When this creature enters, tap target creature.\n"
        "Evoke {1}\n"
        "When this creature enters, tap each creature."
    )
    cards = Cards({"Gadget": card(evoke, written, other)}, {"Gadget": oracle})
    assert trigger_selector(cards, "Gadget", 1) == ("Evoke", True)
    assert trigger_selector(cards, "Gadget", 2) == (
        "When this creature enters, tap target",
        False,
    )
    assert trigger_selector(cards, "Gadget", 3) == (
        "When this creature enters, tap each",
        False,
    )


def test_a_trigger_after_a_flavor_word_is_selected_by_its_own_text() -> None:
    first = ability(0, "Triggered", does("Tap"), trigger="Enters")
    flavored = ability(1, "Triggered", does("Tap"), trigger="Enters")
    oracle = (
        "Whenever this creature attacks, tap it.\n"
        "Three Autostubs — Whenever this creature blocks, tap it."
    )
    cards = Cards({"Gadget": card(first, flavored)}, {"Gadget": oracle})
    assert trigger_selector(cards, "Gadget", 0) == (
        "Whenever this creature attacks, tap",
        False,
    )
    assert trigger_selector(cards, "Gadget", 1) == (
        "Whenever this creature blocks, tap",
        False,
    )


def test_ward_has_no_paragraph_among_the_printed_triggers() -> None:
    ward = ability(0, "Triggered", does("Ward"), trigger="BecomesTarget")
    printed = ability(1, "Triggered", does("Tap"), trigger="Enters")
    oracle = "Ward {2}\nWhenever this creature attacks, tap it."
    cards = Cards({"Gadget": card(ward, printed)}, {"Gadget": oracle})
    assert trigger_selector(cards, "Gadget", 1) == (
        "Whenever this creature attacks, tap",
        False,
    )


def test_squad_and_printed_enters_triggers_are_selected_by_ability_number() -> None:
    squad = ability(
        0, "Triggered", does("CreateCopies"), trigger="Enters", trigger_if_paid="Squad"
    )
    written = ability(1, "Triggered", does("Destroy"), trigger="Enters")
    oracle = "Squad {2}\nWhen this creature enters, destroy up to one target artifact."
    cards = Cards({"Gadget": card(squad, written)}, {"Gadget": oracle})
    assert trigger_selector(cards, "Gadget", 0) == ("Squad", True)
    assert trigger_selector(cards, "Gadget", 1) == (
        "When this creature enters, destroy",
        False,
    )
    assert first_trigger_text(cards, "Gadget") is None
    assert (
        forge_trigger_pick(cards, {"card": "Gadget", "ability": 0})["keyword"]
        == "Squad"
    )
    assert (
        trigger_order_choice("Gadget", "Squad", keyword=True, batched=False)
        == "vellum-trigger\tGadget\tpaid\tits squad cost was paid"
    )


def test_the_draw_of_ravenous_is_not_taken_for_a_written_trigger() -> None:
    draw = ability(0, "Triggered", does("Draw"), trigger="Enters")
    written = ability(1, "Triggered", does("ChangeRule"), trigger="Enters")
    oracle = "Ravenous (Reminder.)\nWhen this creature enters, target creature attacks."
    cards = Cards({"Gadget": card(draw, written)}, {"Gadget": oracle})
    assert trigger_selector(cards, "Gadget", 0) == ("Ravenous", True)
    assert trigger_selector(cards, "Gadget", 1) == (
        "When this creature enters, target",
        False,
    )
    # XMage's rule for the draw names its condition, and no cost that was paid.
    assert (
        trigger_order_choice("Gadget", "Ravenous", keyword=True, batched=False)
        == "vellum-trigger\tGadget\ttext\tWhen {this} enters, if X is 5 or more"
    )


def test_enlist_and_a_printed_attack_trigger_are_selected_by_ability_number() -> None:
    enlist = ability(0, "Triggered", does("Modify"), trigger="Reflexive")
    written = ability(1, "Triggered", does("Draw"), trigger="Attacks")
    oracle = "Enlist (Reminder.)\nWhenever a creature you control attacks, draw a card."
    cards = Cards({"Gadget": card(enlist, written)}, {"Gadget": oracle})
    assert trigger_selector(cards, "Gadget", 0) == ("Enlist", True)
    assert trigger_selector(cards, "Gadget", 1) == (
        "Whenever a creature you control attacks, draw",
        False,
    )
    picked = forge_trigger_pick(cards, {"card": "Gadget", "ability": 0})
    assert "keyword" not in picked
    assert str(picked["text"]).startswith("When you do, add its power")
    assert (
        trigger_order_choice("Gadget", "Enlist", keyword=True, batched=False)
        == "vellum-trigger\tGadget\ttext\t{this} gets +"
    )


def test_alternative_trigger_events_share_one_oracle_paragraph() -> None:
    name = "Gadget, the Mighty"
    sacrifice = ability(0, "Triggered", does("Sacrifice"), trigger="Enters")
    draw_on_entry = ability(1, "Triggered", does("Draw"), trigger="Enters")
    draw_on_attack = ability(
        2, "Triggered", does("Draw"), trigger="Attacks", shares_paragraph=True
    )
    oracle = "When Gadget enters, sacrifice it.\nWhenever Gadget enters or attacks, draw a card."
    cards = Cards(
        {name: card(sacrifice, draw_on_entry, draw_on_attack)}, {name: oracle}
    )
    text, keyword = trigger_selector(cards, name, 0)
    assert not keyword
    assert xmage_trigger_text(text, name) == "When {this} enters, sacrifice"
    for index in [1, 2]:
        assert trigger_selector(cards, name, index) == (
            "Whenever Gadget enters or attacks, draw",
            False,
        )


def test_trigger_order_names_the_card_after_the_event_as_xmage_does() -> None:
    for name in ["Monoxa", "Monoxa, Midway Manager"]:
        text = f"Whenever you roll a 3 or higher, {name}"
        assert (
            xmage_trigger_text(text, "Monoxa, Midway Manager")
            == "Whenever you roll a 3 or higher, {this}"
        )


def test_trigger_order_keeps_the_plural_subject_of_a_batched_trigger() -> None:
    one = ability(0, "Triggered", does("Draw"), trigger="Dies", batched_trigger=True)
    each = ability(1, "Triggered", does("Tap"), trigger="Dies")
    oracle = "Whenever one or more creatures die, draw a card.\nWhenever a creature dies, tap this creature."
    cards = Cards({"Gadget": card(one, each)}, {"Gadget": oracle})
    assert is_batched_trigger(cards, "Gadget", 0)
    assert not is_batched_trigger(cards, "Gadget", 1)
    assert (
        first_trigger_text(cards, "Gadget")
        == "Whenever one or more creatures die, draw"
    )
    assert trigger_selector(cards, "Gadget", 0) == (
        "Whenever one or more creatures die, draw",
        False,
    )


def test_non_mana_cycling_uses_the_keyword_selector() -> None:
    discard = {"action": "Discard", "of": "This"}
    for part in [
        {"action": "Life", "amount": 2},
        {"action": "Sacrifice", "of": "Chosen", "zone": "Battlefield", "count": 1},
    ]:
        cycling = ability(
            0, "Activated", does("Draw", count=1), cost={"parts": [part, discard]}
        )
        cycling["cycling"] = True
        assert gadget(cycling).ability_text("Gadget", "Own", 0) == "Cycling"


@pytest.mark.parametrize(
    ("part", "words"),
    [("LifeX", "Pay X life"), ("DiscardHand", "Discard your hand")],
)
def test_an_ability_is_named_by_a_cost_of_life_or_the_hand(
    part: str, words: str
) -> None:
    draws = ability(
        0,
        "Activated",
        does("Draw", count=1),
        cost={"mana": "{X}{B}", "parts": [TAP, {"action": part}]},
    )
    oracle = f"{{X}}{{B}}, {{T}}, {words}: Draw a card."
    cards = Cards({"Gadget": card(draws)}, {"Gadget": oracle})
    text = cards.ability_text("Gadget", "Own", 0)
    assert text is not None and text.startswith(f"{{X}}{{B}}, {{T}}, {words}:")


def test_a_cost_of_life_for_an_amount_is_named_by_the_words_before_the_amount() -> None:
    draws = ability(
        0,
        "Activated",
        does("Draw", count=1),
        cost={"mana": "{3}", "parts": [TAP, {"action": "LifeFor"}]},
    )
    oracle = (
        "{3}, {T}, Pay life equal to the number of cards in your hand: Draw a card."
    )
    cards = Cards({"Gadget": card(draws)}, {"Gadget": oracle})
    text = cards.ability_text("Gadget", "Own", 0)
    assert text is not None and text.startswith("{3}, {T}, Pay")


def test_spending_restriction_leaves_the_activation_cost_prefix_unchanged() -> None:
    damage = ability(
        0,
        "Activated",
        does("DealDamage"),
        cost={"mana": "{X}", "parts": [{"action": "SpendOnlyOnX"}]},
    )
    oracle = (
        "{X}: This artifact deals X damage to each player. Spend only blue mana on X."
    )
    cards = Cards({"Gadget": card(damage)}, {"Gadget": oracle})
    text = cards.ability_text("Gadget", "Own", 0)
    assert text is not None and text.startswith("{X}:")
    assert ability_selector(cards, "Gadget", "Own", 0) == "{X}:"


def test_priced_mana_ability_uses_its_cost_and_production() -> None:
    white = mana(1, "White")
    blue = mana(2, "Blue")
    white["cost"] = blue["cost"] = {"mana": "{1}", "parts": [TAP]}
    cards = Cards(
        {"Gadget": card(mana(0, "Colorless"), white, blue)},
        {"Gadget": "{T}: Add {C}.\n{1}, {T}: Add {U}.\n{1}, {T}: Add {W}."},
    )
    assert cards.tap_mana_text("Gadget", "Own", 0) == "{T}: Add {C}"
    assert cards.priced_activation_text("Gadget", "Own", 1) == "{1}, {T}: Add {W}"
    assert cards.priced_activation_text("Gadget", "Own", 2) == "{1}, {T}: Add {U}"


def test_a_mana_ability_that_costs_only_mana_uses_its_cost_and_production() -> None:
    filters = mana(0, "White", "Blue", "Black", "Red", "Green")
    filters["cost"] = {"mana": "{1}"}
    cards = Cards(
        {"Gadget": card(filters)},
        {"Gadget": "{1}: Add one mana of any color. Activate only once each turn."},
    )
    assert (
        cards.priced_activation_text("Gadget", "Own", 0)
        == "{1}: Add one mana of any color"
    )


def test_a_free_mana_ability_is_told_by_its_zero_cost() -> None:
    free = mana(0, amount=0)
    free["cost"] = {}
    text = "{0}: Add X mana in any combination of {U} and/or {R}"
    cards = Cards(
        {"Gadget": card(free)},
        {"Gadget": f"{text}, where X is Gadget's power. Activate only once each turn."},
    )
    assert cards.priced_activation_text("Gadget", "Own", 0) == text


def test_mana_in_any_combination_is_told_from_the_same_sources_plain_mana() -> None:
    both = mana(1, amount=0)
    oracle = (
        "{T}: Add one mana of any color.\n"
        "{T}: Add two mana in any combination of colors. "
        "Spend this mana only to cast Lesson spells."
    )
    plain = mana(0, "White", "Blue", "Black", "Red", "Green")
    cards = Cards({"Gadget": card(plain, both)}, {"Gadget": oracle})
    assert cards.tap_mana_text("Gadget", "Own", 0) is None
    assert (
        cards.tap_mana_text("Gadget", "Own", 1)
        == "{T}: Add two mana in any combination of colors"
    )


def test_a_cast_restriction_belongs_to_the_face_without_an_ability() -> None:
    text = "Cast this spell only if you've cast another spell this turn."
    assert gadget(cast_condition=text).cast_condition("Gadget", 0) == text
    assert gadget().cast_condition("Gadget", 0) is None


def test_a_back_face_names_the_card_it_is_on() -> None:
    """XMage has one class for a double-faced card, named after the card, not its back."""
    faces = [{"name": "Front Face"}, {"name": "Back Face", "transformed": True}]
    cards = Cards({"Front Face // Back Face": {"faces": faces}})
    assert cards.card_of("Back Face") == "Front Face // Back Face"
    assert cards.card_of("Another Card") == "Another Card"


def test_a_lent_ability_is_the_one_another_card_has_or_grants() -> None:
    borrower = {"faces": [{"name": "Mimic", "abilities": [ability(0, "Static")]}]}
    pinger = {
        "faces": [
            {
                "name": "Pinger",
                "abilities": [ability(0, "Triggered"), ability(1, "Activated")],
            }
        ]
    }
    study = {
        "faces": [{"name": "Study", "grants": [ability(0, "Activated")]}],
    }
    lent = {"Lent": [0, 0]}
    one = Cards({"Mimic": borrower, "Pinger": pinger})
    assert one.ability_card("Mimic", lent) == ("Pinger", "Own", 1)
    granted = Cards({"Mimic": borrower, "Study": study})
    assert granted.ability_card("Mimic", lent) == ("Study", "Granted", 0)
    both = Cards({"Mimic": borrower, "Pinger": pinger, "Study": study})
    with pytest.raises(Unsupported, match="one of several"):
        both.ability_card("Mimic", lent)


def test_the_other_face_of_a_borrower_lends_it_nothing() -> None:
    crafted = {
        "faces": [
            {"name": "Jewel", "abilities": [ability(2, "Activated")]},
            {"name": "Locus", "abilities": [ability(0, "Static")], "transformed": True},
        ]
    }
    pinger = {"faces": [{"name": "Pinger", "abilities": [ability(0, "Activated")]}]}
    cards = Cards({"Jewel // Locus": crafted, "Pinger": pinger})
    assert cards.ability_card("Locus", {"Lent": [0, 0]}) == ("Pinger", "Own", 0)


def test_prowess_is_named_by_its_keyword_in_xmage() -> None:
    # Prowess has no cost, so its rule never says that a cost was paid.
    assert (
        trigger_order_choice("Gadget", "Prowess", keyword=True, batched=False)
        == "vellum-trigger\tGadget\ttext\tProwess"
    )


@pytest.mark.parametrize(
    ("source", "one"),
    [
        ("new TargetCard(0, 1, Zone.HAND, filter)", True),
        ("chooseUse(...) new TargetCard(0, 1, Zone.HAND, filter)", False),
        ("new TargetCard(Zone.HAND, filter)", False),
    ],
)
def test_a_pick_of_up_to_one_card_asks_no_yes_or_no(
    monkeypatch: pytest.MonkeyPatch, source: str, one: bool
) -> None:
    monkeypatch.setattr(xmage_classes, "uses", lambda _card, name: name in source)
    assert xmage_classes.takes_up_to_one("Gadget") is one


@pytest.mark.parametrize(
    "target",
    [
        "new TargetPermanent(0, 1, StaticFilters.FILTER_CONTROLLED_ANOTHER_CREATURE, true)",
        "new TargetSacrifice(0, 1, filter)",
    ],
)
@pytest.mark.parametrize(
    ("asks", "one"), [("", True), ("player.chooseUse(...)", False)]
)
def test_a_sacrifice_of_up_to_one_permanent_asks_no_yes_or_no(
    monkeypatch: pytest.MonkeyPatch, target: str, asks: str, one: bool
) -> None:
    source = f"{asks} {target}; permanent.sacrifice(source, game)"
    monkeypatch.setattr(xmage_classes, "uses", lambda _card, name: name in source)
    assert xmage_classes.sacrifices_up_to_one("Gadget") is one


def test_a_tapped_source_is_named_as_xmage_spells_it() -> None:
    command = Cards.tap_source("1", "playerA", "Barad-dûr", "{T}: Add {B}")

    assert command == 'tapSource(1, playerA, "Barad-dur", "{T}: Add {B}");'


def test_a_graveyard_keyword_with_more_than_mana_is_written_after_a_dash() -> None:
    # XMage writes "Eternalize {4}{U}" alone, and "Eternalize &mdash; {3}{U}, Discard a card."
    exile: Json = {"action": "Exile", "of": "This"}
    discard: Json = {"action": "Discard"}
    described: Json = {
        "Gadget": card(
            ability(
                0,
                "Activated",
                graveyard_keyword="Eternalize",
                cost={"mana": "{4}{U}", "parts": [exile]},
            ),
            ability(
                1,
                "Activated",
                graveyard_keyword="Eternalize",
                cost={"mana": "{3}{U}", "parts": [discard, exile]},
            ),
        ),
    }
    cards = Cards(described, {})
    assert xmage_costs.ability_text(cards, "Gadget", "Own", 0) == "Eternalize {4}{U}"
    text = xmage_costs.ability_text(cards, "Gadget", "Own", 1)
    assert text == "Eternalize &mdash; {3}{U}"


def test_a_keyword_of_a_name_and_a_mana_cost_is_named_by_both() -> None:
    # Darksteel Garrison attaches itself as an Equipment does, and Tolaria West discards itself as
    # a card with cycling does: neither is called equip or cycling.
    attach: Json = {"kind": "Attach", "objects": "This"}
    discard: Json = {"action": "Discard", "of": "This"}
    fortify = ability(
        0,
        "Activated",
        mana_keyword="Fortify",
        cost={"mana": "{3}"},
        instructions=[attach],
    )
    transmute = ability(
        1,
        "Activated",
        mana_keyword="Transmute",
        cost={"mana": "{1}{U}{U}", "parts": [discard]},
    )
    swap = ability(2, "Activated", mana_keyword="Aura swap", cost={"mana": "{2}{U}"})
    cards = Cards({"Gadget": card(fortify, transmute, swap)}, {})
    texts = [xmage_costs.ability_text(cards, "Gadget", "Own", i) for i in range(3)]
    assert texts == ["Fortify {3}", "Transmute {1}{U}{U}", "Aura swap {2}{U}"]
    selectors = [ability_selector(cards, "Gadget", "Own", i) for i in range(3)]
    assert selectors == ["Fortify", "Transmute", "Aura swap"]

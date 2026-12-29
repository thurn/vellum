"""The mana an XMage script makes and spends, where XMage would leave other mana, other
permanents or other life than Vellum did."""

from __future__ import annotations

from types import SimpleNamespace
from typing import cast

import pytest

from vellum_tools.card_facts import Cards
from vellum_tools.xmage import Exporter
from vellum_tools.xmage_payment import Payments
from vellum_tools.xmage_pool import spend_recorded
from vellum_tools.xmage_recorded_mana import alternate_tap
from vellum_tools.xmage_start import entry_choices

Json = dict[str, object]
TAP: Json = {"action": "Tap", "of": "This"}
SACRIFICE: Json = {"action": "Sacrifice", "of": "This"}


def mana_ability(*colors: str, mana: str | None = None, **more: object) -> Json:
    cost: Json = {"parts": [TAP]}
    if mana is not None:
        cost["mana"] = mana
    produces: Json = {"colors": list(colors), "amount": len(colors)}
    return {"kind": "Mana", "cost": cost, "produces": produces} | more


def cards(**named: tuple[str, list[Json]]) -> Cards:
    return Cards(
        {
            name: {"shape": "Single", "faces": [{"name": name, "abilities": abilities}]}
            for name, (_, abilities) in named.items()
        },
        {name: oracle for name, (oracle, _) in named.items()},
    )


def made(source: str, *colors: str, **more: object) -> list[Json]:
    return [
        {"source": source, "color": c, "amount": 1, "restricted": False} | more
        for c in colors
    ]


def paid(facts: Cards, taps: list[str], mana: list[Json]) -> list[str]:
    return Payments(facts).pay("playerA", "X", False, taps, mana, None)


def test_a_price_names_its_color_when_other_mana_floats() -> None:
    # Boros Garrison's {R}{W} pays Overflowing Basin's {1}, and the spell needs the {W}.
    facts = cards(
        Garrison=("{T}: Add {R}{W}.", [mana_ability()]),
        Basin=("{1}, {T}: Add {G}{U}.", [mana_ability(mana="{1}")]),
    )
    mana = made("Garrison", "White", "Red")
    mana += made("Basin", "Blue", "Green", spent=[0, 0, 0, 1, 0, 0])
    assert paid(facts, ["Garrison", "Basin"], mana) == [
        'tapSource(X, playerA, "Garrison", "{T}: Add {R}{W}");',
        'tapSource(X, playerA, "Basin", "{1}, {T}: Add {G}{U}", "Red");',
    ]


def test_a_land_sacrificed_for_two_mana_is_not_tapped_as_a_basic_land_type() -> None:
    # Under Urborg, Geothermal Crevice also has "{T}: Add {B}", which makes one mana.
    sacrificed = mana_ability()
    cast(Json, sacrificed["cost"])["parts"] = [TAP, SACRIFICE]
    facts = cards(
        Crevice=(
            "{T}: Add {R}.\n{T}, Sacrifice this land: Add {B}{G}.",
            [mana_ability("Red"), sacrificed],
        ),
        Urborg=(
            "Each land is a Swamp in addition to its other land types.",
            [{"kind": "Static", "changes_land_types": True}],
        ),
    )
    assert paid(facts, ["Crevice"], made("Crevice", "Black", "Green")) == [
        'tapSource(X, playerA, "Crevice", "{T}, Sacrifice Crevice: Add {B}{G}");'
    ]


def test_two_colorless_from_crystal_vein_is_a_sacrifice() -> None:
    sacrifice = mana_ability("Colorless")
    cast(Json, sacrifice["cost"])["parts"] = [TAP, SACRIFICE]
    cast(Json, sacrifice["produces"])["amount"] = 2
    facts = cards(
        **{
            "Crystal Vein": (
                "{T}: Add {C}.\n{T}, Sacrifice this land: Add {C}{C}.",
                [mana_ability("Colorless"), sacrifice],
            ),
            "Mana Flare": (
                "That player adds one mana of any type that land produced.",
                [{"kind": "ManaChange"}],
            ),
        }
    )
    double = made("Crystal Vein", "Colorless", amount=2)
    assert alternate_tap(facts, {}, double[0]) is None
    assert paid(facts, ["Crystal Vein"], double) == [
        'tapSource(X, playerA, "Crystal Vein", "{T}, Sacrifice {this}: Add {C}{C}");'
    ]


def test_a_mana_ability_with_no_tap_cost_replays_its_color() -> None:
    devotee: Json = {
        "kind": "Mana",
        "cost": {"mana": "{1}"},
        "produces": {"colors": ["Black", "Green", "Blue"], "amount": 1},
    }
    facts = cards(
        Island=("{T}: Add {U}.", [mana_ability("Blue")]),
        Devotee=("{1}: Add {B}, {G}, or {U}. Activate only once each turn.", [devotee]),
    )
    mana = made("Island", "Blue") + made("Devotee", "Green")
    assert paid(facts, ["Island"], mana) == [
        'tapSource(X, playerA, "Island", "{T}: Add {U}");',
        'tapSource(X, playerA, "Devotee", "{1}: Add {G}");',
    ]


def test_a_source_that_counts_before_it_adds_is_tapped_by_name() -> None:
    # Left to itself XMage paid with Ancient Tomb, which cost its player 2 life.
    text = (
        "{T}: For each color among permanents you control, add one mana of that color"
    )
    facts = cards(Tender=(f"Vivid \u2014 {text}.", [mana_ability()]))
    assert paid(facts, ["Tender"], made("Tender", "Black", "Green")) == [
        f'tapSource(X, playerA, "Tender", "{text}");'
    ]


@pytest.mark.parametrize(
    ("cost", "floating", "made_color", "left", "spent"),
    [
        ("{1}", [0, 0, 0, 0, 1, 0], "Red", [0, 0, 0, 0, 1, 0], "Red"),
        ("{3}", [0, 0, 3, 0, 0, 0], "Blue", [0, 0, 1, 0, 0, 0], "Blue,Black,Black"),
    ],
)
def test_an_activation_can_keep_or_spend_mana_left_by_an_earlier_action(
    cost: str, floating: list[int], made_color: str, left: list[int], spent: str
) -> None:
    lines: list[str] = []
    payment = SimpleNamespace(
        mana=made("Land", made_color), taps=["Land"], pools={1: left}
    )
    exporter = SimpleNamespace(
        index=0,
        actions=[{"action": "Activate", "player": 1}, {"action": "Resolve"}],
        trace=[SimpleNamespace(pools={1: floating}), payment],
        payment=lambda: payment,
        payments=SimpleNamespace(left_to_xmage=set()),
        emit=lines.append,
    )
    spend_recorded(cast(Exporter, exporter), "playerB", cost)
    assert lines == [f'spendFromPool(playerB, "{spent}");']


@pytest.mark.parametrize(
    ("cost", "left", "taps", "spent"),
    [
        ("{2}{W}{U}", [0, 0, 0, 0, 1, 0], ["Quarry"], "White,Blue,Black,Red"),
        ("{1}{R}", [0, 1, 1, 0, 1, 0], ["Quarry"], "White,Red"),
        # A source that makes mana without tapping leaves none in the pool beforehand.
        ("{1}{R}", [0, 1, 1, 0, 1, 0], [], None),
        # Nothing is left over, so XMage has no choice.
        ("{3}{W}{U}", [0, 0, 0, 0, 0, 0], ["Quarry"], None),
        # The colors do not add up to the cost: something reduced it.
        ("{4}{W}{U}", [0, 0, 0, 0, 1, 0], ["Quarry"], None),
    ],
)
def test_mana_left_over_says_which_colors_paid(
    cost: str, left: list[int], taps: list[str], spent: str | None
) -> None:
    pool = {"assert": "ManaPool", "player": 0, "amounts": left}
    colors = ("White", "Blue", "Black", "Red", "Green")
    payment = SimpleNamespace(
        mana=made("Quarry", *colors), taps=taps, purpose="priority"
    )
    lines: list[str] = []
    exporter = SimpleNamespace(
        index=0,
        actions=[
            {"action": "Cast", "player": 0},
            {"action": "Resolve"},
            {"action": "Assert", "assertion": pool},
        ],
        trace=[None, payment, SimpleNamespace(mana=[], purpose="priority")],
        payment=lambda: payment,
        payments=SimpleNamespace(left_to_xmage=set()),
        emit=lines.append,
    )
    spend_recorded(cast(Exporter, exporter), "playerA", cost)
    assert lines == ([f'spendFromPool(playerA, "{spent}");'] if spent else [])


def test_a_setup_banner_names_a_color_no_card_has() -> None:
    pumps = "Creatures you control of the chosen color get +1/+0."
    oracle = "As this artifact enters, choose a color.\n{T}: Add one mana of the chosen color."
    facts = cards(Banner=(f"{oracle}\n{pumps}", []), Sphere=(oracle, []))
    costs = ["{2}{W}", "{U/B}"]
    assert entry_choices(facts, "Banner", "playerA", costs) == [
        'setChoice(playerA, "Red");'
    ]
    assert entry_choices(facts, "Sphere", "playerA", costs) == [
        'setChoice(playerA, "White");'
    ]


def test_a_setup_land_that_may_reveal_a_card_queues_no_answer() -> None:
    # The harness declines the question itself, so an answer would wait for a later target.
    oracle = "As this land enters, you may reveal a Soldier card from your hand."
    assert entry_choices(cards(Beachhead=(oracle, [])), "Beachhead", "playerA") == []

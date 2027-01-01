"""The XMage exporter on scenarios from `vellum_scenario dump`, and `oracle`'s summary."""

import argparse
import json
from collections.abc import Sequence
from dataclasses import replace
from pathlib import Path
from types import SimpleNamespace
from typing import Any, cast

import pytest

from vellum_tools import (
    card_store,
    deps,
    mana_symbols,
    oracles,
    oracle_exports,
    oracle_pack,
    oracle_runner,
    xmage,
    payment_trace,
    xmage_answer,
    xmage_unasked,
    xmage_cast_choices,
    xmage_classes,
    xmage_costs,
    xmage_devour,
    xmage_exile,
    card_facts,
    casting_facts,
    xmage_export,
    xmage_forced,
    xmage_entry_order,
    xmage_guards,
    xmage_java,
    xmage_optional,
    xmage_order,
    xmage_payment,
    xmage_pool,
    xmage_retarget,
    xmage_rooms,
    xmage_stack,
    xmage_start,
    xmage_take,
    xmage_tap_colors,
    xmage_trace,
    xmage_trample,
    xmage_waterbend,
)

FIXTURE: Path = Path(__file__).parent / "fixtures" / "scenarios-xmage.json"
XMAGE_CARDS = {
    "Adeline, Resplendent Cathar",
    "Elite Spellbinder",
    "Get Lost",
    "Island",
    "Mana Crypt",
    "Mana Drain",
    "Mana Tithe",
    "Plains",
    "Strip Mine",
    "Teferi, Time Raveler",
    "Timetwister",
}


def fixture_faces() -> xmage_java.Faces:
    """The faces of the fixture's cards, which most entries made here are changed copies of. A
    test that puts another card in an entry loads the faces by name itself."""
    names = card_facts.named_cards(json.loads(FIXTURE.read_text()))
    return xmage_java.Faces.load(card_store.STORE, [*names, *XMAGE_CARDS])


def exports(known: set[str] = XMAGE_CARDS) -> dict[str, xmage_java.Export]:
    dump = json.loads(FIXTURE.read_text())
    faces = fixture_faces()
    return {e.scenario: e for e in xmage_export.export_all(dump, faces, known)}


def body(name: str) -> list[str]:
    export = exports()[name]
    assert export.unsupported is None, export.unsupported
    return export.body


def test_external_free_cast_preserves_the_spell_and_its_own_alternative() -> None:
    name = "Cyclonic Rift"
    cards = card_facts.Cards(
        {
            name: {
                "faces": [
                    {
                        "name": name,
                        "casting": [
                            {"bit": 0, "keyword": "Overload", "alternative": True}
                        ],
                    }
                ]
            }
        }
    )
    normal = xmage_java.spell_cast(cards, name, 0, 0)
    overload = xmage_java.spell_cast(cards, name, 0, 1)
    free = xmage_java.spell_cast(cards, name, 0, card_facts.FREE)

    assert normal.command == free.command == name
    assert overload.command == f"{name} with overload"
    assert xmage_cast_choices.cast_choices(
        cards, "playerA", name, free.costs, 0, at="", asks_replicate=False
    ) == ['setCastCost(playerA, "Cast without paying its mana cost");']


def test_a_keyword_cost_a_rule_gives_is_the_spell_xmage_names_by_it() -> None:
    cards = card_facts.Cards(
        {
            "Giver": {
                "faces": [
                    {
                        "name": "Giver",
                        "gives_keyed": [
                            {"keyword": "WebSlinging", "mana": "{W}{U}{G}"}
                        ],
                    }
                ]
            },
            "Legend": {"faces": [{"name": "Legend"}]},
        }
    )
    given = xmage_java.spell_cast(cards, "Legend", 0, casting_facts.KEYED)
    assert given.command == "Legend with Web-slinging"
    assert given.costs == 0


@pytest.mark.parametrize(
    ("kind", "oracle_kind"),
    [
        ("Burden", "BURDEN"),
        ("Flying", "FLYING"),
        ("Lifelink", "LIFELINK"),
        ("Menace", "MENACE"),
        ("Deathtouch", "DEATHTOUCH"),
        ("Oil", "OIL"),
        ("Spore", "SPORE"),
        ("MinusZeroMinusOne", "M0M1"),
    ],
)
def test_counter_assertion_is_exported(kind: str, oracle_kind: str) -> None:
    entry = json.loads(FIXTURE.read_text())[0]
    assertion = next(
        a["assertion"]
        for a in entry["actions"]
        if a.get("assertion", {}).get("assert") == "Counters"
    )
    assertion.update(kind=kind, count=2)
    faces = fixture_faces()
    (export,) = xmage_export.export_all([entry], faces, XMAGE_CARDS)
    assert export.unsupported is None
    assert any(f"CounterType.{oracle_kind}, 2)" in line for line in export.body)


def test_counter_setup_and_missing_counter_in_mixed_batch() -> None:
    supported = json.loads(FIXTURE.read_text())[0]
    supported["name"] = "supported-lifelink"
    supported["setup"]["players"][0]["battlefield"][0]["counters"] = {
        "kind": "Lifelink",
        "count": 2,
    }
    for action in supported["actions"]:
        if action.get("assertion", {}).get("assert") == "Counters":
            action["assertion"].update(kind="Lifelink", count=2)

    missing_setup = json.loads(FIXTURE.read_text())[0]
    missing_setup["name"] = "missing-setup"
    missing_setup["setup"]["players"][0]["battlefield"][0]["counters"] = {
        "kind": "Duty",
        "count": 1,
    }

    missing_assert = json.loads(FIXTURE.read_text())[0]
    missing_assert["name"] = "missing-assert"
    for action in missing_assert["actions"]:
        if action.get("assertion", {}).get("assert") == "Counters":
            action["assertion"].update(kind="Duty", count=1)

    faces = fixture_faces()
    exports_list = xmage_export.export_all(
        [supported, missing_setup, missing_assert], faces, XMAGE_CARDS
    )
    assert exports_list[0].unsupported is None
    assert any("CounterType.LIFELINK, 2)" in line for line in exports_list[0].body)
    u1 = exports_list[1].unsupported
    u2 = exports_list[2].unsupported
    assert u1 is not None and "Duty" in u1
    assert u2 is not None and "Duty" in u2


def test_entering_counters_handles_multiword_pt_and_unmapped_kinds() -> None:
    assert (
        xmage_java.entering_counters(
            "This enters with two -0/-1 counters on it.", "MinusZeroMinusOne"
        )
        == 2
    )
    assert (
        xmage_java.entering_counters(
            "This enters with a first strike counter on it.", "FirstStrike"
        )
        == 1
    )
    assert (
        xmage_java.entering_counters("This enters with a duty counter on it.", "Duty")
        == 0
    )


def test_player_counters_are_set_up_and_asserted_for_the_correct_seat() -> None:
    entry = json.loads(FIXTURE.read_text())[0]
    entry["setup"]["players"][1]["counters"] = [{"kind": "Energy", "count": 3}]
    action = next(
        a
        for a in entry["actions"]
        if a.get("assertion", {}).get("assert") == "Counters"
    )
    action["assertion"] = {
        "assert": "PlayerCounters",
        "player": 1,
        "kind": "Energy",
        "count": 3,
    }
    faces = fixture_faces()
    (export,) = xmage_export.export_all([entry], faces, XMAGE_CARDS)
    assert export.unsupported is None
    assert "setStartingCounters(playerA, CounterType.ENERGY, 3);" in export.body
    # Seat 1 is the active player of the setup, which XMage calls playerA.
    assert any(
        "assertPlayerCounters(playerA, CounterType.ENERGY, 3L)" in line
        for line in export.body
    )


def test_the_setups_active_player_is_player_a_on_turn_1() -> None:
    # Vellum's turn 2 with player 1 active: Timetwister's caster is playerA, Mana Drain's
    # playerB, and Vellum's turn 3 is XMage's turn 2.
    lines = body(
        "Mana Drain: the countered spell's mana value at the caster's next main phase"
    )
    assert "removeAllCardsFromLibrary(playerA);" in lines
    assert 'addCard(Zone.HAND, playerA, "Timetwister");' in lines
    cast = 'castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Timetwister");'
    # The response waits for the spell it targets; its only target was chosen silently.
    drain = (
        'castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Mana Drain", '
        'TestPlayer.NO_TARGET, "Timetwister");'
    )
    target = 'addTarget(playerB, "Timetwister");'
    assert lines.index(cast) < lines.index(drain) < lines.index(target)
    mana = (
        'runCode("Mana", 2, PhaseStep.PRECOMBAT_MAIN, playerB, (info, player, game) -> '
        "assertManaPool(playerB, ManaType.COLORLESS, 3));"
    )
    assert mana in lines
    assert lines[-2:] == ["setStopAt(2, PhaseStep.BEGIN_COMBAT);", "execute();"]


@pytest.mark.parametrize(
    ("turn", "step", "restores_draw"),
    [(1, "Upkeep", False), (2, "Upkeep", True), (2, "Draw", False)],
)
def test_xmage_restores_the_draw_only_after_a_later_upkeep_setup(
    turn: int, step: str, restores_draw: bool
) -> None:
    entry = next(
        e for e in json.loads(FIXTURE.read_text()) if e["card"] == "Mana Drain"
    )
    entry["setup"].update(turn=turn, step=step)
    faces = fixture_faces()
    export = xmage_java.Export(entry["card"], entry["name"], "upkeep")
    xmage.Exporter(entry, faces, export).arrange()
    assert any("useNextSkipStep" in line for line in export.body) is restores_draw


@pytest.mark.parametrize(
    ("step", "skips_lore"),
    [("Draw", False), ("PrecombatMain", True), ("BeginningOfCombat", True)],
)
def test_xmage_skips_opening_main_lore_only_when_the_setup_has_reached_main(
    step: str, skips_lore: bool
) -> None:
    entry = next(
        e for e in json.loads(FIXTURE.read_text()) if e["card"] == "Mana Drain"
    )
    entry["setup"]["step"] = step
    faces = fixture_faces()
    export = xmage_java.Export(entry["card"], entry["name"], "opening_main")
    xmage.Exporter(entry, faces, export).arrange()
    assert ("skipOpeningMainStart();" in export.body) is skips_lore


@pytest.mark.parametrize(
    ("step", "phase"),
    [
        ("Untap", None),
        ("Upkeep", "UPKEEP"),
        ("Draw", "DRAW"),
        ("PostcombatMain", "POSTCOMBAT_MAIN"),
    ],
)
def test_xmage_guards_the_steps_before_the_scenario_start(
    step: str, phase: str | None
) -> None:
    """From upkeep onward, setup already reflects the untap. Pass the first live
    phase to the guard so it suppresses only earlier step triggers."""
    entry = next(
        e for e in json.loads(FIXTURE.read_text()) if e["card"] == "Mana Drain"
    )
    entry["setup"]["step"] = step
    export = xmage_java.Export(entry["card"], entry["name"], "earlier_triggers")
    xmage.Exporter(entry, fixture_faces(), export).arrange()
    lines = [line for line in export.body if line.startswith("skipStepTriggersBefore")]
    expected = [] if phase is None else [f"skipStepTriggersBefore(PhaseStep.{phase});"]
    assert lines == expected


def test_a_command_after_the_opponents_spell_passes_priority_first() -> None:
    # Player 0 (playerB) casts Get Lost in player 1's (playerA's) main phase, then playerA
    # sacrifices a Map: without the pass, playerA would sacrifice before Get Lost was cast.
    lines = body("Get Lost on a creature gives two Maps; one explores a land into hand")
    get_lost = 'castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Get Lost");'
    passing = "passPriority(1, PhaseStep.PRECOMBAT_MAIN, playerA);"
    sacrifice = 'activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Map Token\\t{1}, {T}, Sacrifice");'
    assert lines.index(get_lost) < lines.index(passing) < lines.index(sacrifice)
    assert lines.count(passing) == 1


def test_a_command_waits_out_each_stack_the_opponent_emptied() -> None:
    # Player B's ability resolves, then B's spell: A's check must not run between them.
    passes = xmage_guards.MissedPasses()
    passes.resolved({"playerA"}, 1)
    passes.before("playerB", {"playerA"}, False, starts=True)
    passes.resolved({"playerA"}, 2)
    assert passes.unseen_stacks("playerA", True) == 0
    assert passes.unseen_stacks("playerA", False) == 1
    passes.before("playerA", {"playerA"}, False)
    assert passes.unseen_stacks("playerA", False) == 0


def test_xmage_cannot_start_the_main_phase_with_a_setup_trigger_pending() -> None:
    name = "Get Lost on a creature gives two Maps; one explores a land into hand"
    entry = next(e for e in json.loads(FIXTURE.read_text()) if e["name"] == name)
    entry["trace"][0]["stack"] = [
        {"name": "Elite Spellbinder", "spell": False, "controller": 0}
    ]
    faces = fixture_faces()
    export = xmage_export.export_one(entry, 1, faces, XMAGE_CARDS)
    assert export.unsupported == "a setup trigger pending at the first main phase"
    assert export.body == []


def test_xmage_rejects_a_repeated_combat_in_the_same_turn() -> None:
    entry = next(
        e for e in json.loads(FIXTURE.read_text()) if e["card"] == "Mana Drain"
    )
    turn = entry["trace"][0]["turn"]
    entry["trace"][0].update(turn=turn, step="PostcombatMain")
    entry["trace"][1].update(turn=turn, step="BeginningOfCombat")
    faces = fixture_faces()

    export = xmage_export.export_one(entry, 1, faces, XMAGE_CARDS)

    assert export.unsupported == "a repeated phase in the same turn"
    assert export.body == []


def test_a_decision_answered_for_a_controlled_player_is_scripted_as_theirs() -> None:
    # While player 1 (playerA) controls player 0 (CR 724.5), the scenario names player 1 as
    # the one who casts Mana Drain, but XMage's test players act for themselves, so playerB
    # casts it and chooses its target.
    name = (
        "Mana Drain: the countered spell's mana value at the caster's next main phase"
    )
    dump = json.loads(FIXTURE.read_text())
    entry = next(e for e in dump if e["name"] == name)
    i = next(i for i, a in enumerate(entry["actions"]) if a.get("card") == "Mana Drain")
    entry["actions"][i]["player"] = 1
    entry["trace"][i] |= {"decider": 1, "decides_for": 0}
    for forced in entry["trace"][i + 1]["forced"]:
        forced |= {"player": 1, "decides_for": 0}
    faces = fixture_faces()
    (export,) = xmage_export.export_all([entry], faces, XMAGE_CARDS)
    assert export.unsupported is None, export.unsupported
    drain = (
        'castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Mana Drain", '
        'TestPlayer.NO_TARGET, "Timetwister");'
    )
    assert drain in export.body
    assert 'addTarget(playerB, "Timetwister");' in export.body


def test_payments_replay_the_lands_vellum_tapped() -> None:
    # Get Lost costs {1}{W}: Vellum taps two of player 0's three Plains, which XMage taps by
    # name, as another card may have an ability of the same text.
    lines = body("Get Lost on a creature gives two Maps; one explores a land into hand")
    tap = 'tapSource(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Plains", "{T}: Add {W}");'
    cast = 'castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Get Lost");'
    assert lines.count(tap) == 2
    assert lines.index(tap) < lines.index(cast)


@pytest.mark.parametrize("passes", ["resolve", "pass", "both"])
@pytest.mark.parametrize("answer", ["Yes", "No"])
@pytest.mark.parametrize("purpose", ["unless-pays", "may-pay"])
def test_an_unless_cost_taps_the_recorded_land_before_the_resolution(
    answer: str, passes: str, purpose: str
) -> None:
    # Archway Commons asks for {1} as its trigger resolves. Left to itself, XMage could tap
    # the land that Vellum keeps for its next spell.
    entry = next(
        e for e in json.loads(FIXTURE.read_text()) if e["card"] == "Mana Drain"
    )
    commons = "Archway Commons"
    entry["cards"][commons] = {"faces": [{"name": commons, "abilities": []}]}
    position = entry["trace"][0] | {
        "decider": 1,
        "stack": [{"name": commons, "spell": False, "controller": 1}],
        "forced": [],
        "flips": [],
        "taps": [],
        "mana": [],
    }
    island = {"source": "Island", "color": "Blue", "amount": 1, "restricted": False}
    paid: dict[str, object] = {}
    if answer == "Yes":
        paid = {"taps": ["Island"], "mana": [island]}
    life = {
        "action": "Assert",
        "assertion": {"assert": "Life", "player": 0, "life": 20},
    }
    entry["trace"] = [
        position | {"stack": []},
        position,
        position | {"kind": "YesNo", "purpose": purpose},
        position | {"stack": []} | paid,
    ]
    passed = {
        "action": "Answer",
        "player": 1,
        "kind": "Priority",
        "pick": {"pick": "Pass"},
    }
    resolutions = {
        "resolve": [{"action": "Resolve"}],
        "pass": [passed],
        # XMage resolves at the first of these, so the mana goes before that one.
        "both": [passed | {"player": 0}, {"action": "Resolve"}],
    }[passes]
    if passes == "both":
        entry["trace"].insert(1, position | {"decider": 0})
    entry["actions"] = [
        life,
        *resolutions,
        {"action": "Answer", "player": 1, "kind": "YesNo", "pick": {"pick": answer}},
        life,
    ]
    faces = fixture_faces()
    (export,) = xmage_export.export_all([entry], faces, XMAGE_CARDS | {commons})
    assert export.unsupported is None
    taps = [i for i, line in enumerate(export.body) if line.startswith("tapSource(")]
    resolve = next(
        i for i, line in enumerate(export.body) if line.startswith("resolveTop(")
    )
    assert taps == ([resolve - 1] if answer == "Yes" else [])
    if taps:
        assert 'playerA, "Island", "{T}: Add {U}"' in export.body[taps[0]]


def test_a_lands_own_mana_trigger_only_blocks_a_payment_that_taps_it() -> None:
    # Forbidden Orchard on either side says nothing about a payment that taps a Plains.
    orchard = "Forbidden Orchard"

    def source(name: str, color: str, *others: card_facts.Json) -> card_facts.Json:
        ability = {
            "kind": "Mana",
            "cost": {"parts": [{"action": "Tap", "of": "This"}]},
            "produces": {"colors": [color], "amount": 1},
        }
        return {"faces": [{"name": name, "abilities": [ability, *others]}]}

    triggered: card_facts.Json = {"kind": "Triggered"}
    cards: card_facts.Cards = card_facts.Cards(
        {
            "Plains": source("Plains", "White"),
            orchard: source(orchard, "Green", triggered),
        },
        {
            "Plains": "{T}: Add {W}.",
            orchard: "{T}: Add {G}.\nWhenever you tap this land for mana, target opponent "
            "creates a 1/1 colorless Spirit creature token.",
        },
    )

    def pay(name: str, color: str) -> list[str]:
        mana: list[card_facts.Json] = [
            {"source": name, "color": color, "amount": 1, "restricted": False}
        ]
        at = "1, PhaseStep.PRECOMBAT_MAIN"
        return xmage_payment.Payments(cards).pay(
            "playerA", at, False, [name], mana, None
        )

    assert pay("Plains", "White") == [
        'tapSource(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Plains", "{T}: Add {W}");'
    ]
    assert pay(orchard, "Green") == []


def test_counted_mana_is_replayed_in_a_payment_with_a_color_choice() -> None:
    cradle = "Gaea's Cradle"
    citadel = "Seaside Citadel"
    commons = "Archway Commons"
    tap = {"parts": [{"action": "Tap", "of": "This"}]}
    cards = card_facts.Cards(
        {
            name: {
                "faces": [
                    {
                        "name": name,
                        "abilities": [
                            {"kind": "Mana", "cost": tap, "produces": production}
                        ],
                    }
                ]
            }
            for name, production in (
                (citadel, {"colors": ["White", "Blue", "Green"], "amount": 1}),
                (cradle, {"colors": [], "amount": 0}),
                (
                    commons,
                    {"colors": ["White", "Blue", "Black", "Red", "Green"], "amount": 1},
                ),
            )
        },
        {
            citadel: "{T}: Add {G}, {W}, or {U}.",
            cradle: "{T}: Add {G} for each creature you control.",
            commons: "{T}: Add one mana of any color.",
        },
    )
    payment = xmage_payment.Payments(cards)
    mana: list[card_facts.Json] = [
        {"source": citadel, "color": "White", "amount": 1, "restricted": False},
        {"source": commons, "color": "Black", "amount": 1, "restricted": False},
        {"source": cradle, "color": "Green", "amount": 2, "restricted": False},
    ]

    assert payment.pay(
        "playerA",
        "1, PhaseStep.PRECOMBAT_MAIN",
        False,
        [citadel, commons, cradle],
        mana,
        None,
    ) == [
        'tapSource(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Seaside Citadel", "{T}: Add {W}");',
        'tapSource(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Archway Commons", "{T}: Add one mana of any color");',
        'setChoice(playerA, "Black");',
        'tapSource(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Gaea\'s Cradle", "{T}: Add {G}");',
    ]


def test_recorded_mana_sources_are_replayed_with_a_land_type_changer_in_hand() -> None:
    # Get Lost can be paid for with a Plains and a Volcanic Island even though Ancient Tomb
    # can also pay the generic cost. Blood Moon in hand does not change the recorded sources.
    name = "Get Lost on a creature gives two Maps; one explores a land into hand"
    entry = next(e for e in json.loads(FIXTURE.read_text()) if e["name"] == name)
    player = entry["setup"]["players"][0]
    player["hand"].append("Blood Moon")
    player["battlefield"][1]["card"] = "Volcanic Island"
    player["battlefield"][2]["card"] = "Ancient Tomb"
    mana_ability = entry["cards"]["Plains"]["faces"][0]["abilities"][0]
    for land, colors, amount in (
        ("Volcanic Island", ["Blue", "Red"], 1),
        ("Ancient Tomb", ["Colorless"], 2),
    ):
        entry["cards"][land] = {
            "faces": [
                {
                    "name": land,
                    "abilities": [
                        {
                            **mana_ability,
                            "index": f"Own {i}",
                            "produces": {"colors": [color], "amount": amount},
                        }
                        for i, color in enumerate(colors)
                    ],
                }
            ],
        }
    entry["cards"]["Blood Moon"] = {
        "faces": [
            {
                "name": "Blood Moon",
                "abilities": [
                    {"index": "Own 0", "kind": "Static", "changes_land_types": True}
                ],
            }
        ],
    }
    entry["trace"][2].update(
        taps=["Plains", "Volcanic Island"],
        mana=[
            {"source": "Plains", "color": "White", "amount": 1, "restricted": False},
            {
                "source": "Volcanic Island",
                "color": "Red",
                "amount": 1,
                "restricted": False,
            },
        ],
    )
    faces = fixture_faces()
    known = XMAGE_CARDS | {"Ancient Tomb", "Blood Moon", "Volcanic Island"}

    export = xmage_export.export_one(entry, 1, faces, known)
    assert export.unsupported is None, export.unsupported
    assert [line for line in export.body if line.startswith("tapSource(")] == [
        'tapSource(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Plains", "{T}: Add {W}");',
        'tapSource(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Volcanic Island", "{T}: Add {R}");',
    ]


def test_payments_are_left_to_xmage_where_land_types_change() -> None:
    # With a card that sets or adds land types, as Urborg, a Plains may tap for {B}, which
    # its own text doesn't write: XMage pays from its own choice of sources.
    name = "Get Lost on a creature gives two Maps; one explores a land into hand"
    dump = json.loads(FIXTURE.read_text())
    entry = next(e for e in dump if e["name"] == name)
    entry["cards"]["Plains"]["faces"][0]["abilities"].append(
        {"index": "Own 1", "kind": "Static", "changes_land_types": True}
    )
    entry["trace"][2]["mana"] = [
        {"source": "Plains", "color": color, "amount": 1, "restricted": False}
        for color in ("White", "Black")
    ]
    faces = fixture_faces()
    export = xmage_export.export_one(entry, 1, faces, XMAGE_CARDS)
    assert export.unsupported is None, export.unsupported
    assert not any(line.startswith("tapSource(") for line in export.body)

    # If player 0 casts a second spell, XMage's first payment may already
    # have spent the sources that the second needs.
    entry["actions"][5:] = entry["actions"][1:3]
    entry["trace"][5:] = entry["trace"][1:3]
    repeated = xmage_export.export_one(entry, 1, faces, XMAGE_CARDS)
    assert repeated.unsupported == "a payment after one XMage chose the sources of"


@pytest.mark.parametrize("counted_text", [True, False])
def test_filter_land_payment_needs_all_taps_scripted(counted_text: bool) -> None:
    # Vellum uses the Plains' mana to activate Mystic Gate while paying for Get Lost.
    # XMage can fail to feed the filter land if the script has to leave payment to it.
    name = "Get Lost on a creature gives two Maps; one explores a land into hand"
    entry = next(e for e in json.loads(FIXTURE.read_text()) if e["name"] == name)
    player = entry["setup"]["players"][0]
    player["battlefield"][1]["card"] = "Mystic Gate"
    player["battlefield"][2]["card"] = "Gaea's Cradle"
    tap_this = {"parts": [{"action": "Tap", "of": "This"}]}
    entry["cards"]["Mystic Gate"] = {
        "faces": [
            {
                "name": "Mystic Gate",
                "abilities": [
                    {
                        "index": f"Own {i}",
                        "kind": "Mana",
                        "cost": {"mana": "{W/U}", **tap_this},
                        "produces": {"colors": colors, "amount": 2},
                    }
                    for i, colors in enumerate((["White"], ["Blue"]))
                ],
            }
        ],
    }
    entry["cards"]["Gaea's Cradle"] = {
        "faces": [
            {
                "name": "Gaea's Cradle",
                "abilities": [
                    {
                        "index": "Own 0",
                        "kind": "Mana",
                        "cost": tap_this,
                        "produces": {"colors": ["Green"], "amount": 0},
                    }
                ],
            }
        ],
    }
    entry["trace"][2].update(
        taps=["Plains", "Gaea's Cradle", "Mystic Gate"],
        mana=[
            {"source": "Plains", "color": "White", "amount": 1, "restricted": False},
            {
                "source": "Gaea's Cradle",
                "color": "Green",
                "amount": 1,
                "restricted": False,
            },
            {
                "source": "Mystic Gate",
                "color": "White",
                "amount": 2,
                "restricted": False,
            },
        ],
    )
    faces = xmage_java.Faces.load(card_store.STORE, card_facts.named_cards([entry]))
    if not counted_text:
        faces.oracle["Gaea's Cradle"] = ""
    known = XMAGE_CARDS | {"Mystic Gate", "Gaea's Cradle"}
    export = xmage_export.export_one(entry, 1, faces, known)
    if counted_text:
        assert export.unsupported is None
        assert [line for line in export.body if line.startswith("tapSource(")][:3] == [
            'tapSource(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Plains", "{T}: Add {W}");',
            'tapSource(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Gaea\'s Cradle", "{T}: Add {G}");',
            'tapSource(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Mystic Gate", "{W/U}, {T}: Add {W}{W}");',
        ]
    else:
        assert export.unsupported is not None
        assert "through a filter land" in export.unsupported


def test_activation_replays_recorded_mana_with_land_type_changer_in_hand() -> None:
    sanctuary, tomb = "Mystic Sanctuary", "Ancient Tomb"
    mutavault, yavimaya = "Mutavault", "Yavimaya, Cradle of Growth"
    abilities: dict[str, card_facts.Json] = {
        mutavault: {"kind": "Activated", "cost": {"mana": "{1}", "parts": []}},
        yavimaya: {"kind": "Static", "changes_land_types": True},
    }
    for name, color, amount in ((sanctuary, "Blue", 1), (tomb, "Colorless", 2)):
        abilities[name] = {
            "kind": "Mana",
            "cost": {"parts": [{"action": "Tap", "of": "This"}]},
            "produces": {"colors": [color], "amount": amount},
        }
    cards = {
        name: {"faces": [{"name": name, "abilities": [{"index": "Own 0", **ability}]}]}
        for name, ability in abilities.items()
    }
    player: card_facts.Json = {"life": 20, "library": [], "graveyard": [], "exile": []}
    position: card_facts.Json = {
        "turn": 1,
        "step": "PrecombatMain",
        "decider": 0,
        "kind": "Priority",
        "stack": [],
        "flips": [],
        "taps": [],
        "forced": [],
    }
    entry: card_facts.Json = {
        "card": mutavault,
        "name": "Mutavault paid for with Mystic Sanctuary",
        "cards": cards,
        "setup": {
            "seed": 0,
            "turn": 1,
            "step": "PrecombatMain",
            "active": 0,
            "players": [
                {
                    **player,
                    "hand": [],
                    "battlefield": [
                        {"card": name, "tapped": False, "face": 0, "counters": None}
                        for name in (sanctuary, tomb, mutavault)
                    ],
                },
                {**player, "hand": [yavimaya], "battlefield": []},
            ],
        },
        "actions": [
            {
                "action": "Activate",
                "player": 0,
                "card": mutavault,
                "ability": {"Own": 0},
            },
            {
                "action": "Assert",
                "assertion": {"assert": "Life", "player": 0, "life": 20},
            },
        ],
        "trace": [
            position,
            {
                **position,
                "taps": [sanctuary],
                "mana": [
                    {
                        "source": sanctuary,
                        "color": "Blue",
                        "amount": 1,
                        "restricted": False,
                    }
                ],
            },
        ],
    }
    faces = xmage_java.Faces.load(card_store.STORE, cards)
    export = xmage_export.export_one(entry, 1, faces, set(cards))
    assert export.unsupported is None, export.unsupported
    assert [
        line
        for line in export.body
        if line.startswith(("tapSource(", "activateAbility(")) or "assertLife(" in line
    ] == [
        'tapSource(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mystic Sanctuary", "{T}: Add {U}");',
        'activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mutavault\\t{1}:");',
        'runCode("Life", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> assertLife(playerA, 20));',
    ]


def test_activation_replays_recorded_mana_from_added_basic_land_type() -> None:
    scarab, tomb = "Halo Scarab", "Ancient Tomb"
    yavimaya = "Yavimaya, Cradle of Growth"
    cards: dict[str, card_facts.Json] = {
        scarab: {
            "faces": [
                {
                    "name": scarab,
                    "abilities": [
                        {
                            "index": "Own 0",
                            "kind": "Activated",
                            "zones": ["Graveyard"],
                            "cost": {
                                "mana": "{2}",
                                "parts": [{"action": "Exile", "of": "This"}],
                            },
                        }
                    ],
                }
            ]
        },
        tomb: {
            "faces": [
                {
                    "name": tomb,
                    "abilities": [
                        {
                            "index": "Own 0",
                            "kind": "Mana",
                            "cost": {"parts": [{"action": "Tap", "of": "This"}]},
                            "produces": {"colors": ["Colorless"], "amount": 2},
                        }
                    ],
                }
            ]
        },
        yavimaya: {
            "faces": [
                {
                    "name": yavimaya,
                    "abilities": [
                        {
                            "index": "Own 0",
                            "kind": "Static",
                            "changes_land_types": True,
                        }
                    ],
                }
            ]
        },
    }
    player: card_facts.Json = {"life": 20, "library": [], "graveyard": [], "exile": []}
    position: card_facts.Json = {
        "turn": 1,
        "step": "PrecombatMain",
        "decider": 0,
        "kind": "Priority",
        "stack": [],
        "flips": [],
        "taps": [],
        "forced": [],
    }
    entry: card_facts.Json = {
        "card": scarab,
        "name": "Halo Scarab paid for with Yavimaya and Ancient Tomb",
        "cards": cards,
        "setup": {
            "seed": 10,
            "turn": 1,
            "step": "PrecombatMain",
            "active": 0,
            "players": [
                {
                    **player,
                    "hand": [],
                    "graveyard": [scarab],
                    "battlefield": [
                        {"card": name, "tapped": False, "face": 0, "counters": None}
                        for name in (yavimaya, tomb)
                    ],
                },
                {**player, "hand": [], "battlefield": []},
            ],
        },
        "actions": [
            {
                "action": "Activate",
                "player": 0,
                "card": scarab,
                "ability": {"Own": 0},
            },
            {
                "action": "Assert",
                "assertion": {"assert": "Life", "player": 0, "life": 20},
            },
        ],
        "trace": [
            position,
            {
                **position,
                "taps": [yavimaya, tomb],
                "mana": [
                    {
                        "source": yavimaya,
                        "color": "Green",
                        "amount": 1,
                        "restricted": False,
                    },
                    {
                        "source": tomb,
                        "color": "Green",
                        "amount": 1,
                        "restricted": False,
                    },
                ],
            },
        ],
    }
    faces = xmage_java.Faces.load(card_store.STORE, cards)
    export = xmage_export.export_one(entry, 1, faces, set(cards))
    assert export.unsupported is None, export.unsupported
    assert [
        line
        for line in export.body
        if line.startswith(("tapSource(", "activateAbility(")) or "assertLife(" in line
    ] == [
        'tapSource(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Yavimaya, Cradle of Growth", "{T}: Add {G}");',
        'tapSource(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Ancient Tomb", "{T}: Add {G}");',
        'activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Halo Scarab\\t{2}, Exile");',
        'runCode("Life", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> assertLife(playerA, 20));',
    ]


def test_a_payment_xmage_chooses_is_unsupported_beside_a_source_that_asks_a_mana_type() -> (
    None
):
    # Reflecting Pool makes mana of any type another land could produce, which XMage asks
    # for when it taps the Pool. XMage picks the sources of a payment the script leaves to
    # it by an order that varies from run to run, so on some runs the question would be
    # answered by the next queued choice, and the scenario fails on those runs only.
    name = "Get Lost on a creature gives two Maps; one explores a land into hand"
    dump = json.loads(FIXTURE.read_text())
    entry = next(e for e in dump if e["name"] == name)
    entry["cards"]["Plains"]["faces"][0]["abilities"].append(
        {"index": "Own 1", "kind": "Static", "changes_land_types": True}
    )
    entry["cards"]["Reflecting Pool"] = {
        "faces": [{"name": "Reflecting Pool", "abilities": []}]
    }
    entry["cards"]["Island"] = {
        "faces": [
            {
                "name": "Island",
                "abilities": [
                    {"kind": "Mana", "produces": {"colors": ["Blue"]}},
                ],
            }
        ]
    }
    entry["cards"]["Plains"]["faces"][0]["abilities"].append(
        {"kind": "Mana", "produces": {"colors": ["White"]}}
    )
    battlefield = entry["setup"]["players"][0]["battlefield"]
    for land in ("Reflecting Pool", "Island"):
        battlefield.append({**battlefield[0], "card": land})
    faces = fixture_faces()
    faces.oracle["Reflecting Pool"] = (
        "{T}: Add one mana of any type that a land you control could produce."
    )
    known = XMAGE_CARDS | {"Reflecting Pool"}
    export = xmage_export.export_one(entry, 1, faces, known)
    assert export.unsupported == (
        "a payment XMage chooses the sources of, with a source that asks for a mana type"
    )


def test_an_accented_card_is_exported_in_xmages_spelling() -> None:
    # XMage lists Dandân as "Dandan", so a scenario naming it is neither unsupported nor
    # written into the Java with the accent.
    name = "Get Lost on a creature gives two Maps; one explores a land into hand"
    dump = json.loads(FIXTURE.read_text())
    entry = json.loads(json.dumps(next(e for e in dump if e["name"] == name)))
    entry = json.loads(json.dumps(entry).replace("Island", "Islând"))
    faces = fixture_faces()
    export = xmage_export.export_one(entry, 1, faces, XMAGE_CARDS)
    assert export.unsupported is None, export.unsupported
    java = "\n".join(export.body)
    assert '"Island"' in java
    assert "â" not in java
    assert xmage_java.xmage_spelling("Dandân") == "Dandan"
    assert xmage_java.xmage_spelling("Æther Vial") == "Aether Vial"
    assert xmage_java.xmage_spelling("Ratonhnhaké\ua789ton") == "Ratonhnhaketon"


def test_tapped_assertions_are_skipped_after_xmage_chose_a_payments_sources() -> None:
    # Vellum paid Get Lost with Urborg and a Plains where XMage may tap two Plains, so whether
    # Urborg is tapped afterwards depends on XMage's choice, not on the rules.
    name = "Get Lost on a creature gives two Maps; one explores a land into hand"
    dump = json.loads(FIXTURE.read_text())
    entry = next(e for e in dump if e["name"] == name)
    entry["cards"]["Plains"]["faces"][0]["abilities"].append(
        {"index": "Own 1", "kind": "Static", "changes_land_types": True}
    )
    # Replaces the assertion just after the cast, keeping the trace's positions in step.
    assert entry["actions"][2]["action"] == "Assert"
    entry["actions"][2]["assertion"] = {
        "assert": "Tapped",
        "player": 0,
        "card": "Plains",
        "count": 1,
    }
    faces = fixture_faces()
    export = xmage_export.export_one(entry, 1, faces, XMAGE_CARDS)
    assert export.unsupported is None, export.unsupported
    assert not any("assertTapped" in line for line in export.body)
    assert "Tapped: after XMage chose a payment's sources" in export.skipped


def test_coin_flips_replay_vellums_results() -> None:
    lines = body("Mana Crypt's flip lost: 3 damage to its controller")
    assert "setFlipCoinResult(playerB, false);" in lines
    assert "resolveTop(2, PhaseStep.UPKEEP, playerB);" in lines


def test_a_land_that_may_enter_tapped_answers_xmages_order_where_lands_enter_untapped() -> (
    None
):
    """XMage asks whether a land's own effect or "Lands you control enter untapped." applies
    first, and then for the life a land may ask. A land that never enters tapped asks neither.
    """
    emitted: list[str] = []
    stand_in = SimpleNamespace(
        cards=SimpleNamespace(
            oracle={
                "Minstrel": "Lands you control enter untapped.",
                "Royal City": "This land enters tapped.",
                "Gatehouse": "Gates you control enter untapped.",
                "Guildgate": "This land enters tapped.",
                "Foundry": "As this land enters, you may pay 2 life. If you don't, it enters tapped.",
            }
        ),
        faces=SimpleNamespace(subtypes={"Guildgate": ["Gate"]}),
        setup={
            "players": [
                {"battlefield": [{"card": "Minstrel"}]},
                {"battlefield": [{"card": "Gatehouse"}]},
            ]
        },
        player=lambda seat: "playerA" if seat == 0 else "playerB",
        emit=emitted.append,
    )
    exporter: xmage.Exporter = cast(xmage.Exporter, stand_in)

    def lines(seat: int, card: str) -> list[str]:
        emitted.clear()
        xmage_entry_order.order_entering_untapped(exporter, seat, card)
        return list(emitted)

    assert lines(0, "Royal City") == ['setChoice(playerA, "Royal City");']
    assert lines(0, "Foundry") == [
        'setChoice(playerA, "Foundry");',
        "setChoice(playerA, false);",
    ]
    assert lines(0, "Island") == []
    # The other player's permanent is about Gates alone.
    assert lines(1, "Royal City") == []
    assert lines(1, "Guildgate") == ['setChoice(playerB, "Guildgate");']

    # XMage asks about a starting permanent only if the effect is there before it.
    emitted.clear()
    xmage_entry_order.order_setup_untapped(
        exporter, 0, [{"card": "Minstrel"}, {"card": "Royal City"}]
    )
    xmage_entry_order.order_setup_untapped(exporter, 1, [{"card": "Guildgate"}])
    assert emitted == ['setChoice(playerA, "Royal City");']


def test_die_rolls_replay_vellums_results() -> None:
    dump = json.loads(FIXTURE.read_text())
    entry = next(
        e
        for e in dump
        if e["name"] == "Mana Crypt's flip lost: 3 damage to its controller"
    )
    # A d20 that player B rolled before the action at the third position, as Vellum rolls it.
    entry["trace"][2]["rolls"] = [{"player": 0, "sides": 20, "result": 15}]
    faces = fixture_faces()
    export = xmage_export.export_one(entry, 1, faces, XMAGE_CARDS)
    assert export.unsupported is None, export.unsupported
    assert "setDieRollResult(playerB, 15);" in export.body


def test_a_look_at_a_library_left_unordered_at_the_end_is_unsupported() -> None:
    # A scenario that ends with the order of the cards for the bottom still to choose: XMage's
    # strict mode would fail the question nothing answers.
    dump = json.loads(FIXTURE.read_text())
    entry = next(
        e
        for e in dump
        if e["name"] == "Mana Crypt's flip lost: 3 damage to its controller"
    )
    entry["trace"][-1]["kind"] = "ChooseObject"
    entry["trace"][-1]["purpose"] = "arrange"
    faces = fixture_faces()
    export = xmage_export.export_one(entry, 1, faces, XMAGE_CARDS)
    assert (
        export.unsupported == "a look at the top of a library left unordered at the end"
    )


@pytest.mark.parametrize(
    ("kind", "purpose"),
    [("ChooseUpTo", "surveil"), ("ChooseObject", "discard"), ("Target", "target")],
)
def test_a_random_scenario_that_ends_at_a_question_is_unsupported(
    kind: str, purpose: str
) -> None:
    dump = json.loads(FIXTURE.read_text())
    entry = next(
        e
        for e in dump
        if e["name"] == "Mana Crypt's flip lost: 3 damage to its controller"
    )
    entry["card"] = "Generated"
    entry["trace"][-1]["kind"] = kind
    entry["trace"][-1]["purpose"] = purpose
    export = xmage_export.export_one(entry, 1, fixture_faces(), XMAGE_CARDS)
    assert export.unsupported == f"an unanswered {purpose} at the end of the scenario"


@pytest.mark.parametrize(
    ("name", "oracle"),
    [
        ("Mystic Remora", "Cumulative upkeep {1}"),
        (
            "Phantasmal Forces",
            "Flying\nAt the beginning of your upkeep, sacrifice this creature unless you pay {U}.",
        ),
        (
            "The Tabernacle at Pendrell Vale",
            'All creatures have "At the beginning of your upkeep, destroy this creature unless '
            'you pay {1}."',
        ),
    ],
)
def test_an_upkeep_payment_before_the_start_is_not_asked(
    name: str, oracle: str
) -> None:
    # XMage plays the start turn from its untap step, so its upkeep would ask for the payment
    # again, and Mana Crypt would flip a coin. The harness stops the triggers of the steps that
    # Vellum's setup has passed, so the scenario is exported and nothing answers them.
    dump = json.loads(FIXTURE.read_text())
    entry = next(
        e
        for e in dump
        if e["name"] == "Mana Crypt's flip lost: 3 damage to its controller"
    )
    entry["setup"]["step"] = "PrecombatMain"
    entry["setup"]["players"][entry["setup"]["active"]]["battlefield"].append(
        {"card": name, "tapped": False, "face": 0, "counters": None}
    )
    entry["actions"], entry["trace"] = [], []
    faces = fixture_faces()
    faces.oracle[name] = oracle
    export = xmage_export.export_one(entry, 1, faces, XMAGE_CARDS | {name})
    assert export.unsupported is None
    assert "skipStepTriggersBefore(PhaseStep.PRECOMBAT_MAIN);" in export.body
    assert not any("setFlipCoinResult" in line for line in export.body)


def test_xmages_unless_pays_question_is_answered_no_where_vellum_does_not_ask() -> None:
    # Player 0 cannot pay for Mana Tithe, so Vellum asks nothing, but XMage asks "Pay {1}?"
    # anyway: playerA, Mana Crypt's controller, answers no.
    unpaid = body("Mana Tithe: a controller who can't pay isn't asked")
    answers = [line for line in unpaid if line.startswith("setOptionalChoice(")]
    assert len(answers) == 1
    assert answers[0].startswith("setOptionalChoice(playerA, ")
    assert answers[0].endswith('"No");')
    # With Strip Mine to pay with, Vellum asks and the scenario answers yes: no extra answer.
    paid = body("Mana Tithe: the controller pays {1}")
    assert "setChoice(playerA, true);" in paid
    assert not any("setOptionalChoice" in line for line in paid)


def test_an_entering_attacker_uses_xmages_target_queue() -> None:
    adeline = body("Adeline's Human attacks a planeswalker")
    attack = 'attack(1, playerA, "Adeline, Resplendent Cathar", playerB);'
    aim = 'addTarget(playerA, "Teferi, Time Raveler");'
    assert adeline.index(attack) < adeline.index(aim)


def test_what_the_exporter_cannot_say_is_unsupported_with_the_reason() -> None:
    missing = exports(XMAGE_CARDS - {"Mana Drain"})
    reason = missing[
        "Mana Drain: the countered spell's mana value at the caster's next main phase"
    ].unsupported
    assert reason == "XMage lacks Mana Drain"


def test_a_payment_xmage_chose_onto_a_stack_makes_later_taps_by_name_unsupported() -> (
    None
):
    # Thirst for Discovery is cast while The Wandering Emperor's ability is on the stack, so
    # XMage chooses which lands pay its {2}{U}. Blood Artist then taps both Swamps by name,
    # which fails whenever XMage paid Thirst with a Swamp: a flaky scenario, not a rules
    # difference.
    dump = json.loads(
        (FIXTURE.parent / "scenario-xmage-paid-onto-stack.json").read_text()
    )
    named = card_facts.named_cards(dump)
    faces = xmage_java.Faces.load(card_store.STORE, named)
    [export] = xmage_export.export_all(dump, faces, set(named))
    assert export.unsupported == (
        "a payment tapping a source by name after one XMage chose the sources of"
    )


@pytest.mark.parametrize("forced", [False, True])
@pytest.mark.parametrize(
    ("spell", "kind"),
    [
        ("Purelace", "SpellOrPermanent"),
        ("Lightning Bolt", "PermanentOrPlayer"),
        ("Unsummon", "Permanent"),
    ],
)
def test_cast_targets_the_recorded_copy_of_a_permanent(
    forced: bool, spell: str, kind: str
) -> None:
    # Seat 1 starts, so the two creatures of seat 0 belong to XMage's playerB.
    ability = {"kind": "Spell", "targets": [{"kind": kind, "count": 1}]}
    entry: card_facts.Json = {
        "setup": {
            "turn": 1,
            "active": 1,
            "step": "PrecombatMain",
            "players": [
                {
                    "battlefield": [
                        {"card": "Colossal Dreadmaw"},
                        {"card": "Colossal Dreadmaw"},
                    ]
                },
                {},
            ],
        },
        "actions": [],
        "cards": {spell: {"faces": [{"name": spell, "abilities": [ability]}]}},
    }
    export = xmage_java.Export(card=spell, scenario="two copies", method="copies")
    faces = xmage_java.Faces.load(card_store.STORE, [spell, "Colossal Dreadmaw"])
    writer = xmage.Exporter(entry, faces, export)
    command: card_facts.Json = {
        "action": "Cast",
        "player": 1,
        "card": spell,
        "face": 0,
        "costs": 0,
    }
    answer: card_facts.Json = {
        "action": "Answer",
        "player": 1,
        "kind": "Target",
        "pick": {"pick": "Card", "card": "Colossal Dreadmaw"},
    }
    ref = {"zone": "Battlefield", "player": 0, "name": "Colossal Dreadmaw", "index": 1}
    start: card_facts.Json = {
        "turn": 1,
        "step": "PrecombatMain",
        "decider": 1,
        "kind": "Priority",
        "stack": [],
        "flips": [],
        "taps": [],
        "forced": [],
    }
    before = xmage.Position.of(start)
    prompt = {
        **start,
        "stack": [{"name": spell, "spell": True, "controller": 1}],
        "kind": "Target",
        "purpose": "target",
    }
    if forced:
        writer.actions = [command, {"action": "Resolve"}]
        # A forced pick belongs to the preceding prompt. Do not borrow the
        # index of the decision that is now open.
        forced_answer = {**answer, "purpose": "target", "target_ref": ref}
        after = xmage.Position.of(
            {**prompt, "forced": [forced_answer], "target_ref": {**ref, "index": 0}}
        )
    else:
        writer.actions = [command, answer]
        after = xmage.Position.of({**prompt, "target_ref": ref})
    writer.trace = [before, after]
    writer.cast(command, before)
    if kind != "SpellOrPermanent":
        writer.index = 1
        if forced:
            writer.forced(after.forced[0], after)
        else:
            writer.answer(answer, after)
        # Both creatures are legal. The selector must reject the first one
        # even when XMage visits it first in its set of possible targets.
        assert export.body[-1] == (
            r'addTarget(playerA, "permanent\tplayerB\t1\tColossal Dreadmaw");'
        )
        return
    assert export.body[-1] == (
        r'castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Purelace", "permanent\tplayerB\t1\tColossal Dreadmaw");'
    )
    assert id(after.forced[0] if forced else answer) in writer.taken


def test_a_spell_targeting_an_ability_waits_until_that_ability_is_alone() -> None:
    # Uro's two enter triggers go on the stack together, and Vellum's Stifle targets the
    # sacrifice trigger after the draw trigger resolved. Waiting only for no spell on the
    # stack, XMage cast Stifle while both were there and countered the draw trigger.
    dump = json.loads(
        (FIXTURE.parent / "scenario-xmage-ability-target.json").read_text()
    )
    named = card_facts.named_cards(dump)
    faces = xmage_java.Faces.load(card_store.STORE, named)
    [export] = xmage_export.export_all(dump, faces, set(named))
    assert export.unsupported is None, export.unsupported
    lines = export.body
    wait = "waitStack(1, PhaseStep.PRECOMBAT_MAIN, playerB, 0, 1);"
    [stifle] = [
        line for line in lines if line.startswith("castSpell") and '"Stifle"' in line
    ]
    assert lines.index(wait) == lines.index(stifle) - 1


def ability_target_export(stack: list[dict[str, object]]) -> xmage_java.Export:
    """The export of the Stifle scenario with `stack` on the stack where Stifle is cast."""
    dump = json.loads(
        (FIXTURE.parent / "scenario-xmage-ability-target.json").read_text()
    )
    dump[0]["trace"][5]["stack"] = stack
    named = card_facts.named_cards(dump)
    faces = xmage_java.Faces.load(card_store.STORE, named)
    [export] = xmage_export.export_all(dump, faces, set(named))
    return export


def test_a_spell_targeting_one_of_two_abilities_names_the_source_it_chose() -> None:
    # Two triggers with different sources are on the stack together, so the prefix alone
    # would let XMage choose either. The source's name before a tab picks the one Vellum chose.
    uro: dict[str, object] = {
        "name": "Uro, Titan of Nature's Wrath",
        "spell": False,
        "controller": 0,
    }
    other: dict[str, object] = {"name": "Bowmasters", "spell": False, "controller": 0}
    export = ability_target_export([other, uro])
    assert export.unsupported is None, export.unsupported
    [stifle] = [
        line
        for line in export.body
        if line.startswith("castSpell") and '"Stifle"' in line
    ]
    assert "Uro, Titan of Nature's Wrath\\tstack ability (" in stifle


@pytest.mark.parametrize("asked", [True, False])
def test_a_new_target_is_no_target_of_the_spell_that_changes_it(asked: bool) -> None:
    # Bolt Bend resolves at once, with its own sole target chosen without asking. The new
    # target of the ability it changes follows, asked for or chosen without asking too.
    def answer(purpose: str, card: str) -> dict[str, object]:
        return {
            "action": "Answer",
            "player": 0,
            "kind": "Target",
            "purpose": purpose,
            "pick": {"pick": "Card", "card": card},
        }

    own, new = answer("target", "Crypt"), answer("change-target", "Bears")
    cast_it: dict[str, object] = {"action": "Cast", "player": 0, "card": "Bolt Bend"}
    after = SimpleNamespace(
        purpose="change-target" if asked else "priority",
        target_ref=None,
        forced=[own] if asked else [own, new],
    )
    resolve: dict[str, object] = {"action": "Resolve"}
    actions = [cast_it, new if asked else resolve]
    trace = [SimpleNamespace(purpose="priority", target_ref=None, forced=[]), after]
    found = xmage_trace.cast_targets(
        actions, cast(Sequence[xmage_trace.Position], trace), 0
    )
    assert [target.answer for target in found] == [own]


def test_a_spell_targeting_one_of_two_abilities_from_one_source_is_unsupported() -> (
    None
):
    # XMage would take either ability from the same source, so the scenario cannot say
    # which one Vellum chose.
    uro: dict[str, object] = {
        "name": "Uro, Titan of Nature's Wrath",
        "spell": False,
        "controller": 0,
    }
    export = ability_target_export([uro, uro])
    assert export.unsupported == (
        "a target among several abilities on the stack from one source"
    )


def test_write_makes_a_class_per_card_with_a_supported_scenario(tmp_path: Path) -> None:
    (tmp_path / "Stale.java").write_text("old")
    classes = oracle_runner.write_xmage_tests(list(exports().values()), tmp_path)
    assert sorted(classes) == [
        "AdelineResplendentCatharVellumTest",
        "GetLostVellumTest",
        "ManaCryptVellumTest",
        "ManaDrainVellumTest",
        "ManaTitheVellumTest",
    ]
    files = sorted(p.name for p in tmp_path.iterdir())
    assert files == sorted([f"{c}.java" for c in classes] + ["VellumScenarioTest.java"])
    java = (tmp_path / "ManaDrainVellumTest.java").read_text()
    assert "public class ManaDrainVellumTest extends VellumScenarioTest {" in java
    assert java.count("@Test") == 1


def scenarios(summary: dict[str, object]) -> list[dict[str, object]]:
    return cast(list[dict[str, object]], summary["scenarios"])


def allowlist(path: Path, card: str, scenario: str) -> None:
    entry = {
        "oracle": "xmage",
        "card": card,
        "scenario": scenario,
        "cr": "CR",
        "reason": "r",
    }
    path.write_text(json.dumps([entry]))


def test_the_summary_counts_passes_failures_and_allowlisted_divergences(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path))
    found = list(exports(XMAGE_CARDS - {"Adeline, Resplendent Cathar"}).values())
    drain: xmage_java.Export = next(e for e in found if e.card == "Mana Drain")
    crypt: xmage_java.Export = next(e for e in found if e.card == "Mana Crypt")
    get_lost: xmage_java.Export = next(e for e in found if e.card == "Get Lost")

    def run_xmage_tests(*args: object) -> dict[tuple[str, str], str | None]:
        return {
            ("ManaDrainVellumTest", drain.method): None,
            ("ManaCryptVellumTest", crypt.method): "no flip",
            ("GetLostVellumTest", get_lost.method): "no Map",
        }

    monkeypatch.setattr(oracle_runner, "run_xmage_tests", run_xmage_tests)
    monkeypatch.setattr(oracles, "java_home", lambda: tmp_path)
    allowed = tmp_path / "divergences.json"
    monkeypatch.setattr(oracles, "DIVERGENCES", allowed)
    log = tmp_path / "oracle.log"

    allowlist(allowed, crypt.card, crypt.scenario)
    summary = oracles.check_xmage(
        oracle_exports.Exports([e for e in found if e.card != "Mana Tithe"], [], []),
        log,
    )
    counts = {k: summary[k] for k in ("pass", "fail", "allowlisted", "unsupported")}
    assert counts == {"pass": 1, "fail": 1, "allowlisted": 1, "unsupported": 1}
    rows = {r["name"]: r for r in scenarios(summary)}
    assert rows[crypt.scenario]["failure"] == "no flip"
    assert rows[get_lost.scenario]["failure"] == "no Map"
    assert rows[drain.scenario]["test"] == f"ManaDrainVellumTest.{drain.method}"
    assert summary["stale_allowlist"] == 0

    # A passing scenario on the allowlist is a stale entry.
    allowlist(allowed, drain.card, drain.scenario)
    stale = oracles.check_xmage(
        oracle_exports.Exports([e for e in found if e.card != "Mana Tithe"], [], []),
        log,
    )
    assert stale["stale_allowlist"] == 1
    row = next(r for r in scenarios(stale) if r["name"] == drain.scenario)
    assert row["stale_allowlist"] is True


def test_the_allowlists_entries_cite_the_rules() -> None:
    for oracle in ("xmage", "forge"):
        allowed = oracles.listed(oracle)
        for divergence in allowed.values():
            assert divergence.cr.startswith("CR ")


def test_oracle_needs_the_oracles_built(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path))
    # Prevent Linux runs from downloading the prebuilt archive from the hub into tmp_path.
    monkeypatch.setattr(oracle_pack, "fetch_prebuilt", lambda *_args: False)
    # Not built at its pin is a run that could not happen, not a failure.
    assert oracles.oracle(argparse.Namespace(cards=[])) == deps.CANNOT_RUN


def test_revealed_library_card_choice_uses_xmages_target_queue() -> None:
    source = "Revealer"
    instruction: card_facts.Json = {"kind": "Dig", "take": "MayTakeRevealed"}
    ability: card_facts.Json = {
        "index": "Own 0",
        "kind": "Spell",
        "instructions": [instruction],
    }
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
        "cards": {source: {"faces": [{"name": source, "abilities": [ability]}]}},
    }
    export = xmage_java.Export(card=source, scenario="reveal", method="reveal")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    position = xmage.Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "decider": 0,
            "kind": "YesNo",
            "stack": [{"name": source}],
            "flips": [],
            "taps": [],
            "forced": [],
        }
    )
    writer.answer({"player": 0, "kind": "YesNo", "pick": {"pick": "Yes"}}, position)
    writer.answer(
        {
            "player": 0,
            "kind": "ChooseObject",
            "pick": {"pick": "Card", "card": "Island"},
        },
        position,
    )
    assert export.body == ["setChoice(playerA, true);", 'addTarget(playerA, "Island");']


@pytest.mark.parametrize(
    ("kinds", "chosen"),
    [
        (["CreateCopies", "SacrificeChosen"], "Copier[no copy]"),
        (["SacrificeChosen"], "Copier"),
    ],
)
def test_sacrificing_the_original_beside_its_token_copy_tells_xmage_which(
    kinds: list[str], chosen: str
) -> None:
    source = "Copier"
    ability: card_facts.Json = {
        "index": "Own 0",
        "kind": "Activated",
        "instructions": [
            (
                {"kind": kind, "objects": "This"}
                if kind == "CreateCopies"
                else {"kind": kind}
            )
            for kind in kinds
        ],
    }
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
        "cards": {source: {"faces": [{"name": source, "abilities": [ability]}]}},
    }
    export = xmage_java.Export(card=source, scenario="copy", method="copy")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    position = xmage.Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "decider": 0,
            "kind": "ChooseObject",
            "purpose": "sacrifice",
            "stack": [{"name": source, "spell": False, "controller": 0}],
            "flips": [],
            "taps": [],
            "forced": [],
        }
    )
    writer.answer(
        {
            "player": 0,
            "kind": "ChooseObject",
            "pick": {"pick": "Card", "card": source},
        },
        position,
    )
    assert export.body == [f'setChoice(playerA, "{chosen}");']


@pytest.mark.parametrize(
    ("second", "amounts"), [(1, "1, 1, 0, 0, 0"), (0, "2, 0, 0, 0, 0")]
)
def test_resolving_mana_colors_export_as_one_distribution(
    second: int, amounts: str
) -> None:
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
        "cards": {},
    }
    export = xmage_java.Export(card="Test", scenario="mana colors", method="colors")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    position = xmage.Position(
        turn=1,
        step="PrecombatMain",
        decider=0,
        kind="ChooseObject",
        purpose="color",
        stack=[],
        flips=[],
        taps=[],
        forced=[],
        flashback=[],
        face_down=[],
        creatures=[0, 0],
        mana_choices_remaining=2,
    )
    writer.answer(
        {"player": 0, "kind": "ChooseObject", "pick": {"pick": "Number", "n": 0}},
        position,
    )
    assert export.body == []
    writer.answer(
        {"player": 0, "kind": "ChooseObject", "pick": {"pick": "Number", "n": second}},
        replace(position, mana_choices_remaining=1),
    )
    assert export.body == [f"setChoiceAmount(playerA, {amounts});"]


def test_copies_with_like_targets_go_on_the_stack_in_any_order() -> None:
    # XMage asks the order of any two copies, and Vellum only where their targets differ.
    source: str = "Copier"
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
        "cards": {source: {"faces": [{"name": source, "abilities": []}]}},
    }

    def queued(copies: int) -> list[str]:
        answer: card_facts.Json = {"player": 0, "kind": "ChooseObject"}
        answer |= {"purpose": "copy-target-order"}
        answer |= {"pick": {"pick": "Card", "card": "Soldier Token"}}
        forced: list[card_facts.Json] = [dict(answer) for _ in range(copies)]
        export = xmage_java.Export(card=source, scenario="copies", method="copies")
        writer = xmage.Exporter(entry, fixture_faces(), export)
        position = xmage.Position(
            turn=1,
            step="PrecombatMain",
            decider=0,
            kind="Priority",
            purpose="priority",
            stack=[{"name": source}],
            flips=[],
            taps=[],
            forced=forced,
            flashback=[],
            face_down=[],
            creatures=[0, 0],
        )
        for given in forced:
            writer.forced(given, position)
        return export.body

    assert queued(1) == []
    assert queued(3) == ["setChoice(playerA, TestPlayer.CHOICE_SKIP);"]


def test_untap_shortcut_is_optional_before_explicit_land_picks() -> None:
    # XMage asks to untap all only when tapped lands <= the limit. With three tapped
    # lands and a limit of two, a mandatory No consumes the first land choice.
    source = "Untapper"
    untap: card_facts.Json = {"kind": "UntapUpTo", "count": 2, "player": "You"}
    ability: card_facts.Json = {"index": "Own 0", "kind": "Spell"}
    ability |= {"instructions": [untap]}
    described = {source: {"faces": [{"name": source, "abilities": [ability]}]}}
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
        "cards": described,
    }
    export = xmage_java.Export(
        card=source, scenario="untap choices", method="untap_choices"
    )
    writer = xmage.Exporter(entry, fixture_faces(), export)
    position = xmage.Position(
        turn=1,
        step="End",
        decider=0,
        kind="ChooseUpTo",
        purpose="untap",
        stack=[{"name": source}],
        flips=[],
        taps=[],
        forced=[],
        flashback=[],
        face_down=[],
        creatures=[0, 0],
    )
    for card in ["Tundra", "Island"]:
        writer.answer(
            {"player": 0, "kind": "ChooseUpTo", "pick": {"pick": "Card", "card": card}},
            position,
        )
    assert export.body == [
        'setOptionalChoice(playerA, 1, PhaseStep.END_TURN, "No");',
        'setChoice(playerA, "Tundra");',
        'setChoice(playerA, "Island");',
    ]
    # The effect can choose an opponent's lands, so their payment can also change the picks.
    writer.payments.left_to_xmage.add("playerB")
    with pytest.raises(
        card_facts.Unsupported, match="an untap choice after XMage chose a payment"
    ):
        writer.answer(
            {
                "player": 0,
                "kind": "ChooseUpTo",
                "pick": {"pick": "Card", "card": "Tundra"},
            },
            position,
        )


def test_the_land_a_limit_lets_untap_is_a_target_for_xmage() -> None:
    # XMage's `RestrictionUntapNotMoreThanEffect` picks what untaps in the untap step with
    # `chooseTarget`, and nothing is on the stack.
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
    }
    export = xmage_java.Export(card="Moon", scenario="untap limit", method="untap")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    position = xmage.Position.of(
        {
            "turn": 2,
            "step": "Untap",
            "decider": 1,
            "kind": "ChooseUpTo",
            "purpose": "untap",
            "stack": [],
            "flips": [],
            "taps": [],
            "forced": [],
        }
    )
    pick: card_facts.Json = {"pick": "Card", "card": "Tundra"}
    writer.answer({"player": 1, "kind": "ChooseUpTo", "pick": pick}, position)
    assert export.body == ['addTarget(playerB, "Tundra");']


def test_a_returning_cards_copy_choice_is_queued_for_xmage() -> None:
    copier = "Clever Impersonator"
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
    }
    export = xmage_java.Export(card=copier, scenario="returning copy", method="copy")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    position = xmage.Position.of(
        {
            "turn": 1,
            "step": "End",
            "decider": 0,
            "kind": "ChooseUpTo",
            "purpose": "choose",
            "stack": [{"name": "Worldgorger Dragon", "spell": False}],
            "enter_as_copy": True,
            "flips": [],
            "taps": [],
            "forced": [],
        }
    )
    choice: card_facts.Json = {"action": "Answer", "player": 0, "kind": "ChooseUpTo"}
    writer.act(choice | {"pick": {"pick": "Card", "card": "Leonin Scimitar"}}, position)
    writer.act(choice | {"pick": {"pick": "Done"}}, position)
    writer.forced(
        choice | {"pick": {"pick": "Done"}, "enter_as_copy": True},
        xmage.Position.of(
            {
                "turn": 1,
                "step": "End",
                "decider": 0,
                "kind": "Priority",
                "stack": [],
                "flips": [],
                "taps": [],
                "forced": [],
            }
        ),
    )
    assert export.body == [
        "setChoice(playerA, true);",
        'setChoice(playerA, "Leonin Scimitar");',
        "setChoice(playerA, false);",
        "setChoice(playerA, false);",
    ]


def scry_answers(*picks: card_facts.Json, does: str = "Scry") -> list[str]:
    """The commands the exporter queues for `picks`, Vellum's answers to Battlewise Valor's
    scry on the stack, followed by the end of the scry."""
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
        "cards": {
            "Battlewise Valor": {
                "faces": [
                    {
                        "name": "Battlewise Valor",
                        "abilities": [
                            {
                                "index": "Own 0",
                                "kind": "Spell",
                                "instructions": [{"kind": does, "player": "You"}],
                            }
                        ],
                    }
                ]
            }
        },
    }
    export = xmage_java.Export(card="Battlewise Valor", scenario="scry", method="scry")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    position = xmage.Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "decider": 0,
            "kind": "ChooseUpTo",
            "purpose": "choose",
            "stack": [{"name": "Battlewise Valor", "spell": True}],
            "flips": [],
            "taps": [],
            "forced": [],
        }
    )
    for pick in picks:
        writer.act(
            {"action": "Answer", "player": 0, "kind": "ChooseUpTo", "pick": pick},
            position,
        )
    xmage_devour.end_scry(writer)
    return export.body


def test_a_scry_that_puts_its_card_on_the_bottom_names_the_card_for_xmage() -> None:
    # Vellum ends the scry once the one card is picked, with no Done answer after it.
    bottom: card_facts.Json = {"pick": "Card", "card": "Island"}
    assert scry_answers(bottom) == ['addTarget(playerA, "Island");']


def test_a_scry_that_keeps_its_card_skips_xmages_bottom_pick() -> None:
    done: card_facts.Json = {"pick": "Done"}
    assert scry_answers(done) == ["addTarget(playerA, TestPlayer.TARGET_SKIP);"]


def test_xmage_takes_a_fateseals_bottom_pick_as_a_choice() -> None:
    done: card_facts.Json = {"pick": "Done"}
    bottom: card_facts.Json = {"pick": "Card", "card": "Island"}
    assert scry_answers(bottom, done, does="Fateseal") == [
        'setChoice(playerA, "Island");',
        "setChoice(playerA, TestPlayer.CHOICE_SKIP);",
    ]
    assert scry_answers(done, does="Fateseal") == [
        "setChoice(playerA, TestPlayer.CHOICE_SKIP);"
    ]


def test_a_may_beside_an_optional_choice_is_answered_as_a_yes_or_no() -> None:
    # The Legend of Yangchen's first chapter has an optional choice and its second a "you may".
    # XMage asks the second as a yes or no, which was once taken for the choice's.
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
        "cards": {
            "Saga": {
                "faces": [
                    {
                        "name": "Saga",
                        "abilities": [
                            {
                                "index": "Own 0",
                                "kind": "Triggered",
                                "instructions": [{"kind": "Choose", "optional": True}],
                            },
                            {
                                "index": "Own 1",
                                "kind": "Triggered",
                                "instructions": [{"kind": "Draw", "may": True}],
                            },
                        ],
                    }
                ]
            }
        },
    }
    export = xmage_java.Export(card="Saga", scenario="may", method="may")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    position = xmage.Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "decider": 0,
            "kind": "YesNo",
            "purpose": "may",
            "stack": [{"name": "Saga", "spell": False}],
            "flips": [],
            "taps": [],
            "forced": [],
        }
    )
    writer.act(
        {"action": "Answer", "player": 0, "kind": "YesNo", "pick": {"pick": "Yes"}},
        position,
    )
    assert export.body == ["setChoice(playerA, true);"]


def test_surveil_queues_the_kept_cards_from_the_bottom_up() -> None:
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
    }
    export = xmage_java.Export(
        card="Otherworldly Gaze", scenario="surveil", method="surveil"
    )
    writer = xmage.Exporter(entry, fixture_faces(), export)
    position = xmage.Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "decider": 0,
            "kind": "ChooseUpTo",
            "purpose": "surveil",
            "surveil_look": ["Island", "Plains", "Forest"],
            "stack": [],
            "flips": [],
            "taps": [],
            "forced": [],
        }
    )
    writer.act(
        {
            "action": "Answer",
            "player": 0,
            "kind": "ChooseUpTo",
            "pick": {"pick": "Done"},
        },
        position,
    )
    for card in ("Plains", "Forest"):
        writer.act(
            {
                "action": "Answer",
                "player": 0,
                "kind": "ChooseObject",
                "pick": {"pick": "Card", "card": card},
            },
            replace(position, kind="ChooseObject", surveil_look=[]),
        )
    assert export.body == [
        "addTarget(playerA, TestPlayer.TARGET_SKIP);",
        'setChoice(playerA, "Island");',
        'setChoice(playerA, "Forest");',
    ]


@pytest.mark.parametrize("discards_hand", [2, None])
def test_a_discard_of_the_whole_hand_queues_no_picks(
    discards_hand: int | None,
) -> None:
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
    }
    source = "Bazaar of Baghdad"
    export = xmage_java.Export(card=source, scenario="discard", method="discard")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    position = xmage.Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "decider": 0,
            "kind": "ChooseObject",
            "purpose": "discard",
            "discards_hand": discards_hand,
            "stack": [{"name": source, "spell": False}],
            "flips": [],
            "taps": [],
            "forced": [],
        }
    )
    pick: card_facts.Json = {"pick": "Card", "card": "Island"}
    writer.answer({"player": 0, "kind": "ChooseObject", "pick": pick}, position)
    assert export.body == ([] if discards_hand else ['setChoice(playerA, "Island");'])


@pytest.mark.parametrize(
    ("purpose", "pick", "behold_hand", "queued"),
    [
        ("anchor", {"pick": "Named", "name": "Abzan"}, [], ['"Abzan"']),
        # Only cards in hand to behold: XMage doesn't ask where the Dragon is.
        ("behold", {"pick": "Card", "card": "Shivan Dragon"}, [], ['"Shivan Dragon"']),
        (
            "behold",
            {"pick": "Card", "card": "Shivan Dragon"},
            ["Shivan Dragon"],
            ["false", '"Shivan Dragon"'],
        ),
        (
            "behold",
            {"pick": "Card", "card": "Shivan Dragon"},
            ["Dragon Hatchling"],
            ["true", '"Shivan Dragon"'],
        ),
    ],
)
def test_an_anchor_word_and_a_beheld_card_are_queued_as_choices(
    purpose: str, pick: card_facts.Json, behold_hand: list[str], queued: list[str]
) -> None:
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
    }
    source = "Osseous Exhale"
    export = xmage_java.Export(card=source, scenario="choice", method="choice")
    writer = xmage.Exporter(
        entry, xmage_java.Faces.load(card_store.STORE, [source]), export
    )
    kind = "Mode" if purpose == "anchor" else "ChooseObject"
    position = xmage.Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "decider": 0,
            "kind": kind,
            "purpose": purpose,
            "behold_hand": behold_hand,
            "stack": [{"name": source, "spell": True}],
            "flips": [],
            "taps": [],
            "forced": [],
        }
    )
    writer.answer({"player": 0, "kind": kind, "pick": pick}, position)
    assert export.body == [f"setChoice(playerA, {answer});" for answer in queued]


@pytest.mark.parametrize(
    ("picks", "queued"),
    [
        # XMage goes on to the hand by itself once every permanent is chosen.
        (["Fire Elemental", "Air Elemental"], ['"Fire Elemental"', '"Air Elemental"']),
        (["Air Elemental"], ["TestPlayer.CHOICE_SKIP", '"Air Elemental"']),
    ],
)
def test_several_beheld_objects_are_chosen_on_the_battlefield_first(
    picks: list[str], queued: list[str]
) -> None:
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
    }
    source = "Kindle the Inner Flame"
    export = xmage_java.Export(card=source, scenario="choice", method="choice")
    writer = xmage.Exporter(
        entry, xmage_java.Faces.load(card_store.STORE, [source]), export
    )
    beholds: card_facts.Json = {"parts": [{"action": "BeholdMany", "count": 3}]}
    writer.cards.faces[source] = [
        {"casting": [{"keyword": "Flashback", "cost": beholds}]}
    ]
    offered = ["Fire Elemental"]
    for card in picks:
        position = xmage.Position.of(
            {
                "turn": 1,
                "step": "PrecombatMain",
                "decider": 0,
                "kind": "ChooseObject",
                "purpose": "behold",
                "behold_permanents": offered,
                "stack": [{"name": source, "spell": True}],
                "flips": [],
                "taps": [],
                "forced": [],
            }
        )
        pick: card_facts.Json = {"pick": "Card", "card": card}
        writer.answer({"player": 0, "kind": "ChooseObject", "pick": pick}, position)
        offered = [each for each in offered if each != card]
    assert export.body == [f"setChoice(playerA, {answer});" for answer in queued]


@pytest.mark.parametrize(
    ("names_the_word", "queued"), [(False, "false"), (True, '"even"')]
)
def test_odd_or_even_is_a_yes_or_no_or_the_word_itself(
    monkeypatch: pytest.MonkeyPatch, names_the_word: bool, queued: str
) -> None:
    monkeypatch.setattr(xmage_classes, "uses", lambda *_: names_the_word)
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
    }
    source = "Osseous Exhale"
    export = xmage_java.Export(card=source, scenario="choice", method="choice")
    writer = xmage.Exporter(
        entry, xmage_java.Faces.load(card_store.STORE, [source]), export
    )
    position = xmage.Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "decider": 0,
            "kind": "ChooseObject",
            "purpose": "parity",
            "stack": [{"name": source, "spell": True}],
            "flips": [],
            "taps": [],
            "forced": [],
        }
    )
    pick: card_facts.Json = {"pick": "Named", "name": "Even"}
    writer.answer({"player": 0, "kind": "ChooseObject", "pick": pick}, position)
    assert export.body == [f"setChoice(playerA, {queued});"]


def test_a_targeted_waterbend_cost_is_answered_after_the_target() -> None:
    exporter = SimpleNamespace(
        index=0,
        actions=[{"action": "Activate"}, {"kind": "Target"}, {"kind": "ManaPayment"}],
        trace=[
            position(purpose="priority"),
            position(purpose="target"),
            position(purpose="waterbend"),
        ],
    )
    assert xmage_waterbend.picks_next(cast(Any, exporter))


def test_a_waterbend_that_ends_unasked_still_declines_more_permanents() -> None:
    # XMage counts North Pole Patrol itself, its {T} unpaid, and so asks for a permanent
    # more than Vellum offers. The decline is optional, as XMage may not ask at all.
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
    }
    source = "North Pole Patrol"
    export = xmage_java.Export(card=source, scenario="waterbend", method="waterbend")
    writer = xmage.Exporter(
        entry, xmage_java.Faces.load(card_store.STORE, [source]), export
    )
    position = xmage.Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "decider": 0,
            "kind": "ManaPayment",
            "purpose": "waterbend",
            "stack": [{"name": source, "spell": False}],
            "flips": [],
            "taps": [],
            "forced": [],
        }
    )
    pick: card_facts.Json = {"pick": "Card", "card": "Cathartic Adept"}
    writer.answer({"player": 0, "kind": "ManaPayment", "pick": pick}, position)
    assert export.body == [
        'setChoice(playerA, "Cathartic Adept");',
        "setOptionalChoice(playerA, 1, PhaseStep.PRECOMBAT_MAIN, TestPlayer.CHOICE_SKIP);",
    ]


def test_what_pays_a_cost_is_told_by_the_prompts_purpose() -> None:
    # Vellum asks a waterbend's permanents as a mana payment and a crew's creatures as a choice
    # of an object, as it asks an effect's: the trace's purpose says which they are.
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
    }
    export = xmage_java.Export(card="Aang's Iceberg", scenario="costs", method="costs")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    position = xmage.Position(
        turn=1,
        step="PrecombatMain",
        decider=0,
        kind="ManaPayment",
        purpose="waterbend",
        stack=[{"name": "Aang's Iceberg"}],
        flips=[],
        taps=[],
        forced=[],
        flashback=[],
        face_down=[],
        creatures=[1, 0],
    )
    crypt: card_facts.Json = {"pick": "Card", "card": "Mana Crypt"}
    done: card_facts.Json = {"pick": "Done"}
    paid: list[card_facts.Json] = []
    for pick in (crypt, done):
        answer: card_facts.Json = {"action": "Answer", "kind": "ManaPayment"}
        paid.append(answer | {"player": 0, "pick": pick})
    writer.actions, writer.trace = paid, [position, position]
    for writer.index, action in enumerate(paid):
        writer.answer(action, position)
    # XMage asks a cost's one answer, and an effect's only when it stands for several cards.
    forced: card_facts.Json = {"player": 0, "kind": "ChooseObject", "turn": 1}
    forced |= {"step": "PrecombatMain", "pick": {"pick": "Card", "card": "Island"}}
    writer.forced(forced | {"purpose": "crew"}, position)
    writer.forced(forced | {"purpose": "discard"}, position)
    writer.answer(
        forced, replace(position, kind="ChooseObject", purpose="return-to-hand-cost")
    )
    assert export.body == [
        'setChoice(playerA, "Mana Crypt");',
        "setOptionalChoice(playerA, 1, PhaseStep.PRECOMBAT_MAIN, TestPlayer.CHOICE_SKIP);",
        'setChoice(playerA, "Island");',
        'setOptionalChoice(playerA, 1, PhaseStep.PRECOMBAT_MAIN, "Island");',
        'setChoice(playerA, "Island");',
    ]


def test_a_land_sacrificed_for_mana_is_tapped_by_that_ability() -> None:
    # XMage's own payment never sacrifices a land, so it cannot pay with the Temple's two blue.
    name = "Svyelunite Temple"
    tap: card_facts.Json = {"action": "Tap", "of": "This"}
    abilities = [
        {
            "kind": "Mana",
            "cost": {"parts": parts},
            "produces": {"colors": ["Blue"], "amount": amount},
        }
        for amount, parts in ((1, [tap]), (2, [tap, tap | {"action": "Sacrifice"}]))
    ]
    cards = card_facts.Cards(
        {name: {"faces": [{"name": name, "abilities": abilities}]}}
    )
    made: card_facts.Json = {"color": "Blue", "restricted": False, "amount": 2}
    assert cards.other_mana_text(name, made) == "{T}, Sacrifice {this}: Add {U}{U}"


@pytest.mark.parametrize(
    ("spell", "purpose", "color"),
    [
        ("Chord of Calling", "convoke", "Green"),
        ("Reverse Engineer", "improvise", None),
    ],
)
def test_object_payment_attaches_scripted_and_forced_picks_to_one_cast(
    spell: str, purpose: str, color: str | None
) -> None:
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
        "cards": {
            "Gold Myr": {
                "faces": [
                    {
                        "name": "Gold Myr",
                        "abilities": [
                            {
                                "index": "Own 0",
                                "kind": "Mana",
                                "cost": {"parts": [{"action": "Tap", "of": "This"}]},
                                "produces": {"colors": ["White"], "amount": 1},
                            }
                        ],
                    }
                ]
            }
        },
    }
    export = xmage_java.Export(card=spell, scenario="object payment", method="payment")
    faces = xmage_java.Faces.load(card_store.STORE, [spell, "Gold Myr"])
    writer = xmage.Exporter(entry, faces, export)
    cast_spell: card_facts.Json = {
        "action": "Cast",
        "player": 0,
        "card": spell,
        "face": 0,
        "costs": 0,
    }
    first: card_facts.Json = {
        "action": "Answer",
        "player": 0,
        "kind": "ManaPayment",
        "pick": {"pick": "Card", "card": "Gold Myr"},
    }
    second = {**first, "pick": {"pick": "Card", "card": "Watchwolf"}}
    last = {**first, "purpose": purpose}
    paid: card_facts.Json = {
        "source": "Gold Myr",
        "color": "White",
        "amount": 1,
        "restricted": False,
    }
    before = xmage.Position(
        turn=1,
        step="PrecombatMain",
        decider=0,
        kind="Priority",
        purpose="priority",
        stack=[],
        flips=[],
        taps=[],
        forced=[],
        flashback=[],
        face_down=[],
        creatures=[3, 0],
    )
    picking = replace(before, kind="ManaPayment", purpose=purpose, paying_objects=True)
    after = replace(
        before, taps=["Watchwolf", "Gold Myr", "Gold Myr"], forced=[last], mana=[paid]
    )
    writer.actions = [cast_spell, first, second, {"action": "Resolve"}]
    writer.trace = [
        before,
        picking,
        replace(picking, taps=["Gold Myr"], convoke_color=color),
        after,
    ]

    writer.cast(cast_spell, before)
    writer.answer(first, picking)
    writer.answer(second, writer.trace[2])
    writer.forced(last, after)

    mana = 'new ManaTap("Gold Myr", "{T}: Add {W}", "White", 1, false)'
    answer = xmage_java.java_string(color) if color else "null"
    assert export.body[-2:] == [
        f'castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{spell}");',
        f'setCastPayment(playerA, "{purpose.capitalize()}", new ManaTap[] {{{mana}}}, '
        f'new ObjectTap[] {{new ObjectTap("Gold Myr", null), new ObjectTap("Watchwolf", {answer}), '
        'new ObjectTap("Gold Myr", null)});',
    ]

    # A third Gold Myr made mana. The trace must distinguish that source from both picks.
    after.mana.clear()
    with pytest.raises(card_facts.Unsupported, match="records no mana"):
        writer.cast(cast_spell, before)


@pytest.mark.parametrize(
    ("attacker", "source", "required"),
    [
        ("Colossal Dreadmaw", "Colossal Dreadmaw", False),
        ("Human Knight Token", "Forth Eorlingas!", False),
        ("Brontotherium", "Brontotherium", True),
    ],
)
def test_a_blocked_trampler_queues_lethal_damage_for_its_lone_blocker(
    attacker: str, source: str, required: bool
) -> None:
    # XMage asks how to divide damage even with one blocker. Vellum assigns the
    # 2/1 lethal damage and the rest to the player, so playerA answers 1.
    blocker = "Snapcaster Mage"
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
        "cards": {},
    }
    export = xmage_java.Export(card=attacker, scenario="trample", method="trample")
    faces = xmage_java.Faces.load(card_store.STORE, [source, blocker])
    writer = xmage.Exporter(entry, faces, export)
    position = xmage.Position(
        turn=1,
        step="DeclareBlockers",
        decider=1,
        kind="Blocker",
        purpose="block",
        stack=[],
        flips=[],
        taps=[],
        forced=[],
        flashback=[],
        face_down=[],
        creatures=[1, 1],
    )
    writer.answer(
        {"player": 0, "kind": "Attacker", "pick": {"pick": "Card", "card": attacker}},
        replace(position, step="DeclareAttackers", decider=0, kind="Attacker"),
    )
    expected = [f'attack(1, playerA, "{attacker}", playerB);']
    block: card_facts.Json = {
        "player": 1,
        "kind": "Blocker",
        "pick": {"pick": "Card", "card": blocker},
    }
    writer.trace = [replace(position, step="CombatDamage")]
    writer.index = -1
    if required:
        writer.combat.required[1] = {attacker: blocker}
        writer.forced(
            {**block, "turn": 1, "step": "DeclareBlockers"},
            replace(position, step="EndOfCombat", kind="Priority"),
        )
    else:
        writer.answer(block, position)
        expected.append(f'block(1, playerB, "{blocker}", "{attacker}");')
    assert export.body == [*expected, "setChoiceAmount(playerA, 1);"]
    # A game that stops with blockers declared deals no damage, and XMage asks nothing.
    assert not xmage_trample.reaches_damage(position, [position])


@pytest.mark.parametrize("accept", ["Yes", "No"])
def test_optional_hand_move_queues_the_yes_or_no_before_the_card(accept: str) -> None:
    card, land = "Gadget", "Plains"
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
        "cards": {
            card: {
                "faces": [
                    {
                        "name": card,
                        "abilities": [
                            {
                                "instructions": [
                                    {
                                        "kind": "Choose",
                                        "objects": "InZoneOf Hand",
                                        "optional": True,
                                    },
                                    {"kind": "PutOntoBattlefield", "objects": "Those"},
                                ]
                            }
                        ],
                    }
                ]
            }
        },
    }
    export = xmage_java.Export(card=card, scenario="attack", method="attack")
    faces = xmage_java.Faces.load(card_store.STORE, [land])
    writer = xmage.Exporter(entry, faces, export)
    position = xmage.Position.of(
        {
            "turn": 1,
            "step": "DeclareAttackers",
            "decider": 0,
            "kind": "YesNo",
            "purpose": "look",
            "stack": [{"name": card, "spell": False}],
            "flips": [],
            "taps": [],
            "forced": [],
        }
    )
    writer.answer({"player": 0, "kind": "YesNo", "pick": {"pick": accept}}, position)
    if accept == "Yes":
        writer.answer(
            {
                "player": 0,
                "kind": "ChooseObject",
                "pick": {"pick": "Card", "card": land},
            },
            position,
        )
        assert export.body == [
            "setChoice(playerA, true);",
            'setChoice(playerA, "Plains");',
        ]
    else:
        assert export.body == ["setChoice(playerA, false);"]


@pytest.mark.parametrize(
    ("one_prompt", "answer", "forced", "expected"),
    [
        (True, "Yes", True, ['setChoice(playerA, "Eldrazi Devastator");']),
        (True, "No", False, ["setChoice(playerA, TestPlayer.CHOICE_SKIP);"]),
        (True, "Yes", False, ['setChoice(playerA, "Karn Liberated");']),
        (
            False,
            "Yes",
            True,
            [
                "setChoice(playerA, true);",
                'setChoice(playerA, "Eldrazi Devastator");',
            ],
        ),
        (False, "No", False, ["setChoice(playerA, false);"]),
    ],
)
def test_optional_imprint_from_hand(
    monkeypatch: pytest.MonkeyPatch,
    one_prompt: bool,
    answer: str,
    forced: bool,
    expected: list[str],
) -> None:
    # XMage may ask which card to exile directly. Vellum asks whether to exile,
    # then picks silently if only one card is eligible.
    name = "Made-Up Land"
    instructions: list[card_facts.Json] = [
        {"kind": "Choose", "objects": "InZoneOf Hand", "optional": True},
        {"kind": "ExileLinked", "objects": "Those"},
    ]
    ability = {"index": "Own 0", "kind": "Triggered", "instructions": instructions}
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
        "cards": {name: {"faces": [{"name": name, "abilities": [ability]}]}},
    }
    faces = xmage_java.Faces.load(card_store.STORE, [])
    export = xmage_java.Export(card=name, scenario="imprint", method="imprint")
    writer = xmage.Exporter(entry, faces, export)

    def uses(_card: str, construct: str) -> bool:
        return construct == "new TargetCardInHand(0, 1," or (
            not one_prompt and construct == "chooseUse"
        )

    monkeypatch.setattr(xmage_classes, "uses", uses)
    position = xmage.Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "decider": 0,
            "kind": "YesNo",
            "purpose": "look",
            "stack": [{"name": name, "spell": False}],
            "flips": [],
            "taps": [],
            "forced": [],
        }
    )
    writer.answer({"player": 0, "kind": "YesNo", "pick": {"pick": answer}}, position)
    if answer == "Yes":
        pick: card_facts.Json = {
            "player": 0,
            "kind": "ChooseObject",
            "purpose": "look",
            "pick": {
                "pick": "Card",
                "card": "Eldrazi Devastator" if forced else "Karn Liberated",
            },
        }
        if forced:
            writer.forced(pick, replace(position, kind="Priority", stack=[]))
        else:
            writer.answer(pick, replace(position, kind="ChooseObject"))
    assert export.body == expected
    assert writer.may_choose is None


@pytest.mark.parametrize("aim", ["default", "scripted", "forced"])
def test_a_forced_attacker_is_exported(aim: str) -> None:
    attacker, walker = "Wetland Sambar", "Jace, the Mind Sculptor"
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
        "cards": {},
    }
    export = xmage_java.Export(card=attacker, scenario="forced", method="forced")
    faces = xmage_java.Faces.load(card_store.STORE, [attacker, walker])
    writer = xmage.Exporter(entry, faces, export)
    forced: card_facts.Json = {
        "player": 0,
        "turn": 1,
        "step": "DeclareAttackers",
        "kind": "Attacker",
        "pick": {"pick": "Card", "card": attacker},
    }
    position = xmage.Position(
        turn=1,
        step="CombatDamage",
        decider=0,
        kind=None,
        purpose=None,
        stack=[],
        flips=[],
        taps=[],
        forced=[forced],
        flashback=[],
        face_down=[],
        creatures=[1, 1],
    )
    target: card_facts.Json = {
        **forced,
        "action": "Answer",
        "kind": "AttackTarget",
        "pick": {"pick": "Card", "card": walker},
    }
    if aim == "scripted":
        position = replace(
            position, step="DeclareAttackers", kind="AttackTarget", purpose="attack"
        )
        writer.actions = [target]
        writer.trace = [position]
    elif aim == "forced":
        position.forced.append(target)

    for answer in position.forced:
        writer.forced(answer, position)
    if aim == "scripted":
        writer.answer(target, position)

    defender = "playerB" if aim == "default" else f'"{walker}"'
    assert export.body == [f'attack(1, playerA, "{attacker}", {defender});']


@pytest.mark.parametrize("forced", [False, True])
def test_a_block_target_among_multiple_attackers_is_exported(forced: bool) -> None:
    first, second, blocker = "Grizzly Bears", "Wetland Sambar", "Snapcaster Mage"
    blocker_pick: card_facts.Json = {
        "player": 1,
        "kind": "Blocker",
        "pick": {"pick": "Card", "card": blocker},
    }
    target: card_facts.Json = {
        "player": 1,
        "kind": "BlockTarget",
        "pick": {"pick": "Card", "card": second},
    }
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [blocker_pick, target],
        "cards": {},
    }
    export = xmage_java.Export(card=first, scenario="blocks", method="blocks")
    faces = xmage_java.Faces.load(card_store.STORE, [first, second, blocker])
    writer = xmage.Exporter(entry, faces, export)
    position = xmage.Position(
        turn=1,
        step="DeclareBlockers",
        decider=1,
        kind="Blocker",
        purpose="block",
        stack=[],
        flips=[],
        taps=[],
        forced=[],
        flashback=[],
        face_down=[],
        creatures=[2, 1],
    )
    writer.combat.attackers[1] = [first, second]
    if forced:
        blocker_pick.update(turn=1, step="DeclareBlockers")
        writer.forced(
            blocker_pick,
            replace(position, step="EndOfCombat", forced=[blocker_pick, target]),
        )
    else:
        writer.trace = [position, position]
        writer.answer(blocker_pick, position)
    assert export.body == ['block(1, playerB, "Snapcaster Mage", "Wetland Sambar");']
    assert id(target) in writer.taken


def test_a_token_that_entered_attacking_is_the_block_target() -> None:
    declared, token, blocker = "Grizzly Bears", "Human Token", "Hill Giant"
    blocker_pick: card_facts.Json = {
        "player": 1,
        "kind": "Blocker",
        "pick": {"pick": "Card", "card": blocker},
    }
    target: card_facts.Json = {
        "player": 1,
        "kind": "BlockTarget",
        "pick": {"pick": "Card", "card": token},
    }
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [blocker_pick, target],
        "cards": {},
    }
    export = xmage_java.Export(card=declared, scenario="blocks", method="blocks")
    faces = xmage_java.Faces.load(card_store.STORE, [declared, blocker])
    writer = xmage.Exporter(entry, faces, export)
    position = xmage.Position(
        turn=1,
        step="DeclareBlockers",
        decider=1,
        kind="Blocker",
        purpose="block",
        stack=[],
        flips=[],
        taps=[],
        forced=[],
        flashback=[],
        face_down=[],
        creatures=[2, 1],
    )
    writer.trace = [position, position]
    writer.combat.attackers[1] = [declared]
    writer.answer(blocker_pick, position)
    assert export.body == ['block(1, playerB, "Hill Giant", "Human Token");']
    assert id(target) in writer.taken


def test_a_face_down_blocker_is_named_as_xmage_names_it() -> None:
    attacker, blocker = "Wetland Sambar", "Island"
    blocker_pick: card_facts.Json = {
        "player": 1,
        "kind": "Blocker",
        "pick": {"pick": "Card", "card": blocker},
    }
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [blocker_pick],
        "cards": {},
    }
    export = xmage_java.Export(card=attacker, scenario="blocks", method="blocks")
    faces = xmage_java.Faces.load(card_store.STORE, [attacker, blocker])
    writer = xmage.Exporter(entry, faces, export)
    position = xmage.Position(
        turn=1,
        step="DeclareBlockers",
        decider=1,
        kind="Blocker",
        purpose="block",
        stack=[],
        flips=[],
        taps=[],
        forced=[],
        flashback=[],
        face_down=[blocker],
        creatures=[1, 1],
    )
    writer.trace = [position]
    writer.combat.attackers[1] = [attacker]
    writer.answer(blocker_pick, position)
    assert export.body == [
        'block(1, playerB, "[face_down_creature]", "Wetland Sambar");'
    ]


def test_an_attacker_that_transformed_is_named_by_its_face_now() -> None:
    attacker, now = "Delver of Secrets", "Insectile Aberration"
    cards = card_facts.Cards(
        {
            attacker: {
                "shape": "Transforming",
                "faces": [{"name": attacker}, {"name": now}],
            }
        }
    )
    after: list[card_facts.Json] = [{"card": now}, {"card": "Wetland Sambar"}]
    assert xmage_trample.attacker_now(cards, attacker, after) == now
    before: list[card_facts.Json] = [{"card": attacker}]
    assert xmage_trample.attacker_now(cards, attacker, before) == attacker


@pytest.mark.parametrize(
    ("pick", "expected"),
    [
        # Kept: XMage asks whether to change the target, and Vellum's pick is the one it has.
        ({"pick": "Player", "player": 1}, ["setChoice(playerB, false);"]),
        # Changed: yes, then the new target.
        (
            {"pick": "Player", "player": 0},
            ["setChoice(playerB, true);", "addTarget(playerB, playerB);"],
        ),
    ],
)
def test_a_copys_new_target_answers_xmages_change_question(
    pick: card_facts.Json, expected: list[str]
) -> None:
    # Fork's copy of a Lightning Bolt aimed at player 1; player 0 (playerB) controls it.
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 1, "step": "PrecombatMain"},
        "actions": [],
        "cards": {},
    }
    export = xmage_java.Export(card="Fork", scenario="fork", method="fork")
    faces = xmage_java.Faces.load(card_store.STORE, ["Fork", "Lightning Bolt"])
    writer = xmage.Exporter(entry, faces, export)
    position = xmage.Position(
        turn=1,
        step="PrecombatMain",
        decider=0,
        kind="Target",
        purpose="target",
        stack=[{"name": "Lightning Bolt", "spell": True, "controller": 1}],
        flips=[],
        taps=[],
        forced=[],
        flashback=[],
        face_down=[],
        creatures=[0, 0],
        kept={"pick": "Player", "player": 1},
    )
    writer.answer({"player": 0, "kind": "Target", "pick": pick}, position)
    assert export.body == expected
    assert writer.retargeted == "playerB"


@pytest.mark.parametrize(
    ("card", "answer"),
    [
        ("Pithing Needle", "Black Lotus"),
        ("Painter's Servant", "[choice_skip]"),
        ("Cavern of Souls", "Kithkin"),
        ("Banner of Kinship", "Brushwagg"),
        ("Eclipsed Realms", "[choice_skip]"),
    ],
)
def test_setup_answers_as_enters_choices_without_changing_the_game(
    card: str, answer: str
) -> None:
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
    }
    export = xmage_java.Export(card="Generated", scenario="setup", method="setup")
    faces = xmage_java.Faces.load(card_store.STORE, [card])
    writer = xmage.Exporter(entry, faces, export)
    permanent: card_facts.Json = {
        "card": card,
        "face": False,
        "tapped": False,
        "counters": None,
    }
    writer.permanent("playerB", permanent, "Upkeep", 0)
    assert export.body == [
        f'addCard(Zone.BATTLEFIELD, playerB, "{card}", 1, false);',
        f'setChoice(playerB, "{answer}");',
    ]


def test_a_set_up_metallic_mimic_is_given_no_creature_type() -> None:
    """The type XMage's Mimic chooses becomes one of its own, and Vellum's setup chooses none."""
    cards = xmage_java.Faces.load(card_store.STORE, ["Metallic Mimic"])
    facts = card_facts.Cards({}, cards.oracle)
    assert facts.skipped_enter_choice("Metallic Mimic") == "[choice_skip]"


@pytest.mark.parametrize(
    ("counters", "count"), [(None, 0), ({"kind": "Stun", "count": 7}, 7)]
)
def test_a_permanent_that_enters_stunned_starts_with_the_scenarios_counters(
    counters: card_facts.Json | None, count: int
) -> None:
    # XMage's setup gave Baloth Prime its own six stun counters, and its untap step removed
    # one, so "PlayerA controls no untapped Baloth Prime" failed the command that taps it.
    card = "Baloth Prime"
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
    }
    export = xmage_java.Export(card=card, scenario="setup", method="setup")
    faces = xmage_java.Faces.load(card_store.STORE, [card])
    writer = xmage.Exporter(entry, faces, export)
    permanent: card_facts.Json = {
        "card": card,
        "face": False,
        "tapped": True,
        "counters": counters,
    }
    writer.permanent("playerA", permanent, "PrecombatMain", 0)
    assert export.body == [
        f'addCard(Zone.BATTLEFIELD, playerA, "{card}", 1, false);',
        f'stunAtStart(playerA, PhaseStep.PRECOMBAT_MAIN, "{card}", {count});',
    ]


def test_setup_riot_answers_with_a_counter_and_clears_it_before_adding_fixture_counters() -> (
    None
):
    name = "Burning-Tree Vandal"
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
    }
    export = xmage_java.Export(card=name, scenario="setup", method="setup")
    faces = xmage_java.Faces.load(card_store.STORE, [name])
    writer = xmage.Exporter(entry, faces, export)
    permanent: card_facts.Json = {
        "card": name,
        "face": False,
        "tapped": False,
        "counters": None,
    }
    writer.permanent("playerA", permanent, "PrecombatMain", 0)
    permanent["counters"] = {"kind": "PlusOne", "count": 2}
    writer.permanent("playerB", permanent, "PrecombatMain", 0)
    assert export.body == [
        'addCard(Zone.BATTLEFIELD, playerA, "Burning-Tree Vandal@vellum_counters_playerA_0", 1, false);',
        "setChoice(playerA, true);",
        'clearPlusOneCountersAtStart(playerA, "vellum_counters_playerA_0");',
        'addCard(Zone.BATTLEFIELD, playerB, "Burning-Tree Vandal@vellum_counters_playerB_0", 1, false);',
        "setChoice(playerB, true);",
        'setCountersAtStart(playerB, "vellum_counters_playerB_0", CounterType.P1P1, 2);',
    ]


@pytest.mark.parametrize(
    ("battlefield", "counters", "added"),
    [
        (["Luxknight Breacher"], None, []),
        (["Grumgully, the Generous", "Khenra Scrapper"], None, []),
        (["Grumgully, the Generous", "Khenra Scrapper"], 2, ["2"]),
    ],
)
def test_setup_clears_the_counters_that_depend_on_what_else_is_in_play(
    battlefield: list[str], counters: int | None, added: list[str]
) -> None:
    name = battlefield[-1]
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
    }
    export = xmage_java.Export(card=name, scenario="setup", method="setup")
    faces = xmage_java.Faces.load(card_store.STORE, battlefield)
    writer = xmage.Exporter(entry, faces, export)
    permanent: card_facts.Json = {
        "card": name,
        "face": False,
        "tapped": False,
        "counters": counters and {"kind": "PlusOne", "count": counters},
    }
    writer.permanent("playerB", permanent, "PrecombatMain", 0)
    alias = '"vellum_counters_playerB_0"'
    expected = (
        [f"setCountersAtStart(playerB, {alias}, CounterType.P1P1, {added[0]});"]
        if added
        else [f"clearPlusOneCountersAtStart(playerB, {alias});"]
    )
    assert export.body[1:] == expected


@pytest.mark.parametrize("count", [0, 1, 3])
def test_setup_sets_the_explicit_counter_total_after_entry(count: int) -> None:
    name = "Vivid Crag"
    faces = xmage_java.Faces.load(card_store.STORE, [name])
    cards = card_facts.Cards({}, faces.oracle)
    permanent: card_facts.Json = {
        "card": name,
        "face": False,
        "tapped": True,
        "counters": {"kind": "Charge", "count": count},
    }
    lines = xmage_java.battlefield_card(
        faces, cards, "playerB", permanent, "PrecombatMain", 0
    )
    assert lines == [
        'addCard(Zone.BATTLEFIELD, playerB, "Vivid Crag@vellum_counters_playerB_0", 1, true);',
        f'setCountersAtStart(playerB, "vellum_counters_playerB_0", CounterType.CHARGE, {count});',
    ]


@pytest.mark.parametrize(
    ("token", "xmage_name"),
    [
        ("Illusion Villain Token", "Illusion Token"),
        ("Robot Warrior Token", "Robot Token"),
    ],
)
def test_an_asserted_token_is_named_as_xmage_names_it(
    token: str, xmage_name: str
) -> None:
    assert xmage_java.java_string(token) == f'"{xmage_name}"'


def test_setup_refuses_spider_verse_beside_a_spell_cast_from_hand() -> None:
    name = "Spider-Verse"
    entry: card_facts.Json = {
        "setup": {
            "turn": 1,
            "active": 0,
            "step": "PrecombatMain",
            "players": [
                {
                    "hand": ["Primeval Herald"],
                    "battlefield": [],
                    "graveyard": [],
                    "exile": [],
                },
                {"hand": [], "battlefield": [], "graveyard": [], "exile": []},
            ],
        },
        "actions": [
            {
                "action": "Cast",
                "player": 0,
                "card": "Primeval Herald",
                "face": 0,
                "costs": 0,
            }
        ],
    }
    export = xmage_java.Export(card=name, scenario="setup", method="setup")
    faces = xmage_java.Faces.load(card_store.STORE, [name])
    writer = xmage.Exporter(entry, faces, export)
    permanent: card_facts.Json = {
        "card": name,
        "face": False,
        "tapped": False,
        "counters": None,
    }
    with pytest.raises(card_facts.Unsupported, match="cast from hand"):
        writer.permanent("playerA", permanent, "PrecombatMain", 0)
    writer.permanent("playerB", permanent, "PrecombatMain", 0)


def test_setup_sagas_keep_their_individual_lore_totals() -> None:
    name = "The Eldest Reborn"
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
    }
    export = xmage_java.Export(card=name, scenario="setup", method="setup")
    faces = xmage_java.Faces.load(card_store.STORE, [name])
    writer = xmage.Exporter(entry, faces, export)
    permanent: card_facts.Json = {
        "card": name,
        "face": False,
        "tapped": False,
        "counters": None,
    }
    writer.permanent("playerA", permanent, "PrecombatMain", 0)
    permanent["counters"] = {"kind": "Lore", "count": 2}
    writer.permanent("playerA", permanent, "PrecombatMain", 1)
    assert export.body == [
        'addCard(Zone.BATTLEFIELD, playerA, "The Eldest Reborn@vellum_lore_playerA_0", 1, false);',
        'setLoreAtStart(playerA, "vellum_lore_playerA_0", 0);',
        'addCard(Zone.BATTLEFIELD, playerA, "The Eldest Reborn@vellum_lore_playerA_1", 1, false);',
        'setLoreAtStart(playerA, "vellum_lore_playerA_1", 2);',
    ]


def test_a_setup_saga_with_read_ahead_answers_for_its_starting_chapter() -> None:
    name = "Love Song of Night and Day"
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
    }
    export = xmage_java.Export(card=name, scenario="setup", method="setup")
    faces = xmage_java.Faces.load(card_store.STORE, [name])
    writer = xmage.Exporter(entry, faces, export)
    permanent: card_facts.Json = {
        "card": name,
        "face": False,
        "tapped": False,
        "counters": {"kind": "Lore", "count": 2},
    }
    writer.permanent("playerA", permanent, "PrecombatMain", 0)
    assert export.body[1:] == [
        'setLoreAtStart(playerA, "vellum_lore_playerA_0", 2);',
        'setChoice(playerA, "X=1");',
    ]


def test_xmage_cards_skips_set_entries_that_are_commented_out(tmp_path: Path) -> None:
    # XMage's set files list unimplemented cards on commented-out lines. Counting them
    # exported scenarios naming Mind Bend, which XMage then could not find.
    sets = tmp_path / "Mage.Sets" / "src" / "mage" / "sets"
    sets.mkdir(parents=True)
    (sets / "Mirage.java").write_text(
        '        cards.add(new SetCardInfo("Mind Stone", 1, Rarity.COMMON, X.class));\n'
        '//        cards.add(new SetCardInfo("Mind Bend", 77, Rarity.UNCOMMON, Y.class));\n'
    )
    assert xmage_java.xmage_cards(tmp_path) == {"Mind Stone"}


def test_a_permanent_enters_with_the_counters_its_text_says() -> None:
    oracle = (
        "Dark Depths enters with ten ice counters on it.\n{3}: Remove an ice counter."
    )
    assert xmage_java.entering_counters(oracle, "Ice") == 10
    assert xmage_java.entering_counters(oracle, "Time") == 0
    assert xmage_java.entering_counters("Draw a card.", "Ice") == 0
    assert (
        xmage_java.entering_counters(
            "Kalonian Hydra enters with four +1/+1 counters on it.", "PlusOne"
        )
        == 4
    )
    # The Tomb of Aclazotz says it of the spell it lets its controller cast.
    assert (
        xmage_java.entering_counters(
            "You may cast a creature spell from your graveyard this turn. If you do, it "
            "enters with a finality counter on it.",
            "Finality",
        )
        == 0
    )


def test_outcomes_are_checked_once_the_game_has_run() -> None:
    def player(seat: object) -> str:
        return "playerA" if seat == 1 else "playerB"

    draw: card_facts.Json = {"assert": "Outcome", "outcome": {"ending": "Draw"}}
    assert xmage_java.outcome_lines(draw, player) == [
        'org.junit.Assert.assertTrue("a draw", currentGame.isADraw());'
    ]
    win: card_facts.Json = {
        "assert": "Outcome",
        "outcome": {"ending": "Win", "player": 0},
    }
    assert xmage_java.outcome_lines(win, player) == [
        'org.junit.Assert.assertTrue("playerB won", playerB.hasWon());'
    ]


def test_exact_mana_values_keep_each_snapshot_controllers_identity() -> None:
    entry = next(
        e for e in json.loads(FIXTURE.read_text()) if e["card"] == "Mana Drain"
    )
    name = "Jace, Telepath Unbound"
    entry["actions"] = [
        {
            "action": "Assert",
            "assertion": {
                "assert": "ManaValue",
                "object": {
                    "zone": "Battlefield",
                    "player": seat,
                    "name": name,
                    "index": 0,
                },
                "value": value,
            },
        }
        for seat, value in [(1, 2), (0, 0)]
    ]
    entry["trace"] = [entry["trace"][0]] * 3
    export = xmage_export.export_one(entry, 1, fixture_faces(), XMAGE_CARDS)
    assert not export.unsupported
    assert not export.skipped
    for player, value in [("playerA", 2), ("playerB", 0)]:
        expression = f'assertPermanentManaValue(snapshotObject({player}, Zone.BATTLEFIELD, "{name}", 0), {value})'
        assert any(expression in line for line in export.body)

    entry["trace"][0] = {**entry["trace"][0], "kind": "ChooseUpTo"}
    export = xmage_export.export_one(entry, 1, fixture_faces(), XMAGE_CARDS)
    assert export.skipped == ["ManaValue: in the middle of a ChooseUpTo decision"]


def test_a_may_search_with_no_matches_queues_no_target_skip() -> None:
    # VellumScenarioTest.chooseTarget returns false for TargetCardInLibrary when no card
    # matches, so an empty optional search consumes only the Yes/No choice.
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
        "cards": {
            "Liliana's Shade": {
                "shape": "Single",
                "faces": [
                    {
                        "name": "Liliana's Shade",
                        "abilities": [
                            {
                                "kind": "Triggered",
                                "instructions": [{"kind": "Search", "may": True}],
                            }
                        ],
                    }
                ],
            }
        },
    }
    export = xmage_java.Export(
        card="Liliana's Shade", scenario="empty search", method="emptySearch"
    )
    writer = xmage.Exporter(entry, fixture_faces(), export)
    position = xmage.Position(
        turn=1,
        step="PrecombatMain",
        decider=0,
        kind="YesNo",
        purpose="may",
        stack=[{"name": "Liliana's Shade"}],
        flips=[],
        taps=[],
        forced=[],
        flashback=[],
        face_down=[],
        creatures=[1, 0],
    )
    writer.answer({"player": 0, "kind": "YesNo", "pick": {"pick": "Yes"}}, position)
    assert export.body == ["setChoice(playerA, true);"]


def test_payments_with_mana_choice_replay_recorded_taps_when_made_text_matches() -> (
    None
):
    # A land with a tap ability and a tap-and-sacrifice ability (such as Svyelunite Temple)
    # has mana_choice, but tapping it for {U} has an exact made_text and should not be left
    # to XMage's non-deterministic auto-tapper.
    name = "Get Lost on a creature gives two Maps; one explores a land into hand"
    dump = json.loads(FIXTURE.read_text())
    entry = next(e for e in dump if e["name"] == name)
    entry["cards"]["Plains"]["faces"][0]["abilities"].append(
        {
            "index": "Own 1",
            "kind": "Mana",
            "cost": {
                "parts": [
                    {"action": "Tap", "of": "This"},
                    {"action": "Sacrifice", "of": "This"},
                ]
            },
            "produces": {"colors": ["White"], "amount": 2},
        }
    )
    paid, *later = [pos for pos in entry["trace"] if pos.get("taps")]
    paid["mana"] = [
        {"source": name, "color": "White", "restricted": False} for name in paid["taps"]
    ]
    for pos in later:
        pos["taps"] = []
    faces = fixture_faces()
    export = xmage_export.export_one(entry, 1, faces, XMAGE_CARDS)
    assert export.unsupported is None, export.unsupported
    tap = 'tapSource(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Plains", "{T}: Add {W}");'
    assert export.body.count(tap) == 2


def test_shared_scenario_is_unsupported() -> None:
    entry: dict[str, object] = {
        "card": "Island",
        "name": "shared",
        "setup": {"shared": {"library": ["Island"], "graveyard": []}},
    }
    faces = fixture_faces()
    export = xmage_export.export_one(entry, 1, faces, XMAGE_CARDS)
    assert export.unsupported == "no oracle plays a shared library"


def test_priced_mana_text_stops_before_a_reference_to_the_card_itself() -> None:
    # XMage writes "this land" as the card's name, so the selecting text ends before it.
    ability: dict[str, object] = {"kind": "Mana", "produces": {"amount": 0}}
    text = mana_symbols.priced_mana_text(
        [ability],
        [
            "{T}: Add {C}. If a card is exiled with this land, add {C}{C} instead.",
            "{T}: Return the exiled card to its owner's hand.",
        ],
    )
    assert text == "{T}: Add {C}. If a card is exiled with"


def test_a_mana_ability_that_removes_a_counter_is_tapped_by_its_text_as_xmage_writes_it() -> (
    None
):
    # "{T}, Remove a mining counter from this land:" has no mana price, but XMage is told which
    # ability to activate, and writes the source the counter is removed from as "{this}".
    ability: dict[str, object] = {
        "kind": "Mana",
        "cost": {
            "parts": [
                {"action": "Tap", "of": "This"},
                {"action": "RemoveCounter", "of": "This", "counter": "Mining"},
            ]
        },
        "produces": {
            "amount": 1,
            "colors": ["White", "Blue", "Black", "Red", "Green"],
        },
    }
    paragraph = (
        "{T}, Remove a mining counter from this land: Add one mana of any color. If there "
        "are no mining counters on this land, sacrifice it."
    )
    text = mana_symbols.priced_ability_text(ability, [paragraph])
    assert text == (
        "{T}, Remove a mining counter from this land: Add one mana of any color"
    )
    assert card_facts.Cards.tap_source(
        "1, PhaseStep.PRECOMBAT_MAIN", "playerA", "Mine", text
    ) == (
        'tapSource(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mine", '
        '"{T}, Remove a mining counter from {this}: Add one mana of any color");'
    )


@pytest.mark.parametrize("count", [1, 2])
def test_conditional_dig_groups_the_number_of_hand_picks_asked_at_resolution(
    count: int,
) -> None:
    source = "Dig Spell"
    instruction = {"kind": "Dig", "take": {"base": 1, "instead": 2}, "rest": "Any"}
    ability = {"index": "Own 0", "kind": "Spell", "instructions": [instruction]}
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
        "cards": {source: {"faces": [{"name": source, "abilities": [ability]}]}},
    }
    export = xmage_java.Export(card=source, scenario="dig", method="dig")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    trace: card_facts.Json = {
        "turn": 1,
        "step": "PrecombatMain",
        "decider": 0,
        "kind": "ChooseObject",
        "purpose": "arrange",
        "stack": [{"name": source}],
        "flips": [],
        "taps": [],
        "forced": [],
    }
    hand = ["Island", "Plains"][:count]
    for remaining, name in zip(range(count, 0, -1), hand, strict=True):
        writer.answer(
            {
                "player": 0,
                "kind": "ChooseObject",
                "pick": {"pick": "Card", "card": name},
            },
            xmage.Position.of({**trace, "hand_picks_remaining": remaining}),
        )
    writer.answer(
        {
            "player": 0,
            "kind": "ChooseObject",
            "pick": {"pick": "Card", "card": "Swamp"},
        },
        xmage.Position.of(trace),
    )
    assert export.body == [
        f'addTarget(playerA, "{"^".join(hand)}");',
        'setChoice(playerA, "Swamp");',
    ]


def test_a_share_of_exiled_cards_queues_each_players_picks_apart() -> None:
    source = "Share Spell"
    take = {"count": 2, "up_to": True, "to": "Exile", "shared": True}
    instruction = {"kind": "Dig", "take": take, "rest": "Shuffled"}
    ability = {"index": "Own 0", "kind": "Spell", "instructions": [instruction]}
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
        "cards": {source: {"faces": [{"name": source, "abilities": [ability]}]}},
    }
    export = xmage_java.Export(card=source, scenario="share", method="share")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    position = xmage.Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "decider": 0,
            "kind": "ChooseUpTo",
            "purpose": "look",
            "stack": [{"name": source}],
            "flips": [],
            "taps": [],
            "forced": [],
        }
    )
    picks = [(0, "Island"), (0, "Plains"), (1, "Plains")]
    for player, card in picks:
        pick = {"pick": "Card", "card": card}
        writer.answer({"player": player, "kind": "ChooseUpTo", "pick": pick}, position)
    writer.answer(
        {"player": 1, "kind": "ChooseUpTo", "pick": {"pick": "Done"}}, position
    )
    assert export.body[0] == 'setChoice(playerA, "Island^Plains");'
    assert export.body[1] == 'setChoice(playerB, "Plains");'


@pytest.mark.parametrize("take", [2, {"base": 1, "instead": 2}])
def test_automatic_dig_queues_each_complete_look_in_resolution_order(
    take: int | dict[str, int],
) -> None:
    source = "Dig Spell"
    instruction = {"kind": "Dig", "take": take, "rest": "Any"}
    ability = {"index": "Own 0", "kind": "Spell", "instructions": [instruction]}
    player = {
        "life": 20,
        "hand": [],
        "battlefield": [],
        "graveyard": [],
        "exile": [],
        "library": [],
    }
    entry: card_facts.Json = {
        "setup": {
            "turn": 1,
            "active": 1,
            "step": "PrecombatMain",
            "seed": 0,
            "players": [player, player],
        },
        "actions": [{"action": "AdvanceTo", "turn": 1, "step": "PrecombatMain"}],
        "cards": {source: {"faces": [{"name": source, "abilities": [ability]}]}},
        "trace": [
            {
                "turn": 1,
                "step": "PrecombatMain",
                "decider": 1,
                "kind": "Priority",
                "stack": [],
                "flips": [],
                "taps": [],
                "forced": [
                    {
                        "kind": "ChooseObject",
                        "purpose": "put-back",
                        "player": 0,
                        "pick": {"pick": "Card", "card": "Swamp"},
                    }
                ],
                "automatic_takes": [
                    {
                        "source": source,
                        "player": 0,
                        "cards": ["Island", "Island"],
                        "after_forced": 0,
                    },
                    {
                        "source": source,
                        "player": 1,
                        "cards": ["Plains"],
                        "after_forced": 1,
                    },
                    {
                        "source": "Unrecognized Effect",
                        "player": 0,
                        "cards": ["Mountain"],
                        "after_forced": 1,
                    },
                ],
            }
        ],
    }
    export = xmage_java.Export(card=source, scenario="dig", method="dig")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    if isinstance(take, int):
        writer.take_pending = source
    writer.run()
    assert [line for line in export.body if line.startswith("addTarget(")] == [
        'addTarget(playerB, "Island^Island");',
        'addTarget(playerB, "Swamp");',
        'addTarget(playerA, "Plains");',
    ]


def test_sunburst_and_bloodthirst_reminder_text_gives_no_starting_counters() -> None:
    sunburst = (
        "Sunburst (This artifact enters with a charge counter on it for each color of "
        "mana spent to cast it.)"
    )
    bloodthirst = (
        "Bloodthirst 2 (If an opponent was dealt damage this turn, this creature enters "
        "with two +1/+1 counters on it.)"
    )
    assert xmage_java.entering_counters(sunburst, "Charge") == 0
    assert xmage_java.entering_counters(bloodthirst, "PlusOne") == 0


def test_a_tap_cost_is_what_taps_the_source_for_its_own_ability() -> None:
    # Mutavault's "{1}: becomes a creature" has no {T}, so Vellum may pay it by tapping
    # Mutavault for mana, which the exporter must replay rather than leave to XMage.
    def card(cost: dict[str, object]) -> card_facts.Cards:
        ability = {"index": "Own 0", "kind": "Activated", "cost": cost}
        return card_facts.Cards(
            {"Card": {"faces": [{"name": "Card", "abilities": [ability]}]}}
        )

    assert not xmage_guards.taps_itself(card({"mana": "{1}"}), "Card", "Own", 0)
    taps: dict[str, object] = {"parts": [{"action": "Tap", "of": "This"}]}
    assert xmage_guards.taps_itself(card(taps), "Card", "Own", 0)


@pytest.mark.parametrize("in_setup", [True, False])
def test_a_stop_before_a_targeted_step_trigger_is_unsupported(in_setup: bool) -> None:
    # XMage asks for the target of "At the beginning of combat ... up to one target" as that
    # step begins, before the stop, where Vellum's last position is before the step.
    trigger = {
        "index": "Own 0",
        "kind": "Triggered",
        "trigger": "Step",
        "trigger_step": "BeginningOfCombat",
        "targets": [{"kind": "GraveyardCard", "count": 1, "optional": True}],
    }
    entry: card_facts.Json = {
        "setup": {
            "turn": 1,
            "active": 0,
            "step": "PrecombatMain",
            "players": [
                {"battlefield": [{"card": "Bones"}] if in_setup else []},
                {"battlefield": []},
            ],
        },
        "actions": [],
        "cards": {"Bones": {"faces": [{"name": "Bones", "abilities": [trigger]}]}},
    }
    if not in_setup:
        entry["snapshot"] = 0
        entry["actions"] = [
            {
                "action": "Assert",
                "assertion": {
                    "assert": "PermanentState",
                    "object": {"zone": "Battlefield", "name": "Bones"},
                },
            }
        ]
    export = xmage_java.Export(card="Bones", scenario="stop", method="stop")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    with pytest.raises(card_facts.Unsupported):
        xmage_guards.refuse_targeted_step_trigger(writer, "BeginningOfCombat")
    xmage_guards.refuse_targeted_step_trigger(writer, "End")


def test_an_unresolved_optional_cast_trigger_at_stop_is_unsupported() -> None:
    # Ancient Cornucopia's cast trigger is still on the stack when a generated mana scenario
    # ends. XMage resolves the stack to reach the stop step and asks the `may` question
    # ("Missing CHOICE def"), where Vellum stops with the trigger unresolved.
    trigger = {
        "index": "Own 0",
        "kind": "Triggered",
        "trigger": "Casts",
        "instructions": [{"kind": "GainLife", "may": True, "player": "You"}],
    }
    entry: card_facts.Json = {
        "setup": {
            "turn": 3,
            "active": 0,
            "step": "PrecombatMain",
            "players": [
                {"battlefield": [{"card": "Ancient Cornucopia"}]},
                {"battlefield": []},
            ],
        },
        "actions": [],
        "trace": [
            {
                "turn": 3,
                "step": "PrecombatMain",
                "active": 0,
                "decider": 1,
                "kind": "Priority",
                "purpose": "priority",
                "stack": [
                    {"name": "Icatian Priest", "spell": True, "controller": 0},
                    {"name": "Ancient Cornucopia", "spell": False, "controller": 0},
                ],
                "flips": [],
                "taps": [],
                "forced": [],
            }
        ],
        "cards": {
            "Ancient Cornucopia": {
                "faces": [{"name": "Ancient Cornucopia", "abilities": [trigger]}]
            }
        },
    }
    export = xmage_java.Export(
        card="Ancient Cornucopia", scenario="stop", method="stop"
    )
    writer = xmage.Exporter(entry, fixture_faces(), export)
    writer.trace = [
        xmage.Position.of(t) for t in cast(list[card_facts.Json], entry["trace"])
    ]
    with pytest.raises(
        card_facts.Unsupported, match="Ancient Cornucopia's optional cast trigger"
    ):
        xmage_guards.refuse_unresolved_may_trigger(writer)
    # Without the trigger on the stack, stopping succeeds.
    writer.trace[-1].stack = []
    xmage_guards.refuse_unresolved_may_trigger(writer)


def test_a_resolve_waits_for_the_other_players_resolve() -> None:
    # Shapesharer's ability resolves over Agate Instigator's offspring trigger, and the other
    # player resolves the trigger. XMage ran that resolve while the ability was still on the
    # stack, so the trigger never resolved.
    trigger: card_facts.Json = {
        "name": "Agate Instigator",
        "spell": False,
        "controller": 0,
    }
    copy: card_facts.Json = {"name": "Shapesharer", "spell": False, "controller": 1}
    position: card_facts.Json = {
        "turn": 1,
        "step": "PrecombatMain",
        "active": 0,
        "kind": "Priority",
        "purpose": "priority",
        "flips": [],
        "taps": [],
        "forced": [],
    }
    entry: card_facts.Json = {
        "setup": {
            "seed": 0,
            "turn": 1,
            "active": 0,
            "step": "Upkeep",
            "players": [
                {
                    "battlefield": [],
                    "life": 20,
                    "hand": [],
                    "library": [],
                    "graveyard": [],
                    "exile": [],
                },
                {
                    "battlefield": [],
                    "life": 20,
                    "hand": [],
                    "library": [],
                    "graveyard": [],
                    "exile": [],
                },
            ],
        },
        "actions": [{"action": "Resolve"}, {"action": "Resolve"}],
        "trace": [
            {**position, "decider": 1, "stack": [trigger, copy]},
            {**position, "decider": 0, "stack": [trigger]},
        ],
    }
    export = xmage_java.Export(card="Agate Instigator", scenario="w", method="w")
    xmage.Exporter(entry, fixture_faces(), export).run()
    steps = [line for line in export.body if line.startswith(("resolve", "wait"))]
    assert [line.split("(")[0] for line in steps[:3]] == [
        "resolveTop",
        "waitStack",
        "resolveTop",
    ]


def test_an_assertion_of_the_other_player_waits_for_the_object_to_resolve() -> None:
    # Ancient Cornucopia's trigger resolves with Icatian Priest still on the stack, and the
    # opponent is the next to decide. XMage ran the opponent's life assertion at the priority
    # they had with the trigger still on the stack, before the life was gained.
    priest: card_facts.Json = {"name": "Icatian Priest", "spell": True, "controller": 0}
    trigger: card_facts.Json = {
        "name": "Ancient Cornucopia",
        "spell": False,
        "controller": 0,
    }
    position: card_facts.Json = {
        "turn": 3,
        "step": "PrecombatMain",
        "active": 0,
        "kind": "Priority",
        "purpose": "priority",
        "flips": [],
        "taps": [],
        "forced": [],
    }
    life: card_facts.Json = {
        "action": "Assert",
        "assertion": {"assert": "Life", "player": 0, "life": 21},
    }

    def body(decider: int) -> list[str]:
        after = {**position, "decider": decider, "stack": [priest]}
        entry: card_facts.Json = {
            "setup": {
                "turn": 3,
                "active": 0,
                "step": "PrecombatMain",
                "players": [{"battlefield": []}, {"battlefield": []}],
            },
            "actions": [{"action": "Resolve"}, life, life],
            "trace": [
                {**position, "decider": 0, "stack": [priest, trigger]},
                after,
                after,
            ],
        }
        export = xmage_java.Export(card="Priest", scenario="wait", method="wait")
        writer = xmage.Exporter(entry, fixture_faces(), export)
        writer.trace = [
            xmage.Position.of(t) for t in cast(list[card_facts.Json], entry["trace"])
        ]
        for i, (action, p) in enumerate(zip(writer.actions, writer.trace)):
            writer.index = i
            writer.act(action, p)
        return [line.split("(")[0] for line in export.body]

    # The other player first waits for the stack to hold the trigger: the counts that are
    # left could already hold before it was put there.
    assert body(1)[-5:] == [
        "resolveTop",
        "waitStack",
        "waitStack",
        "runCode",
        "runCode",
    ]
    assert body(0)[-4:] == ["resolveTop", "waitStack", "runCode", "runCode"]


def test_an_assertion_waits_for_the_other_players_activated_ability() -> None:
    # The opponent activates Eight-and-a-Half-Tails targeting a creature spell and resolves it.
    # The stack then holds the one spell, as it did before the activation, so waiting for that
    # count alone ran the spell's color assertion before XMage's ability was activated.
    spell: card_facts.Json = {"name": "Grizzly Bears", "spell": True, "controller": 0}
    ability: card_facts.Json = {
        "name": "Eight-and-a-Half-Tails",
        "spell": False,
        "controller": 1,
    }
    position: card_facts.Json = {
        "turn": 1,
        "step": "PrecombatMain",
        "active": 0,
        "kind": "Priority",
        "purpose": "priority",
        "flips": [],
        "taps": [],
        "forced": [],
    }
    entry: card_facts.Json = {
        "setup": {
            "turn": 1,
            "active": 0,
            "step": "PrecombatMain",
            "players": [{"battlefield": []}, {"battlefield": []}],
        },
        "actions": [
            {"action": "Resolve"},
            {
                "action": "Assert",
                "assertion": {"assert": "Life", "player": 0, "life": 20},
            },
        ],
        "trace": [
            {**position, "decider": 1, "stack": [spell, ability]},
            {**position, "decider": 0, "stack": [spell]},
        ],
    }
    export = xmage_java.Export(card="Tails", scenario="wait", method="wait")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    writer.trace = [
        xmage.Position.of(t) for t in cast(list[card_facts.Json], entry["trace"])
    ]
    for i, (action, p) in enumerate(zip(writer.actions, writer.trace)):
        writer.index = i
        writer.act(action, p)
    assert export.body[-4:-1] == [
        "resolveTop(1, PhaseStep.PRECOMBAT_MAIN, playerB);",
        "waitStack(1, PhaseStep.PRECOMBAT_MAIN, playerA, 1, 1);",
        "waitStack(1, PhaseStep.PRECOMBAT_MAIN, playerA, 1, 0);",
    ]
    assert export.body[-1].startswith("runCode(")


def test_assertion_waits_for_response_spell_that_resolved_to_same_stack() -> None:
    # A response spell resolved by the other player (or auto-resolved after a YesNo answer)
    # returns the stack to its prior counts; wait for that spell to resolve before asserting.
    trigger: card_facts.Json = {
        "name": "Thundertrap Trainer",
        "spell": False,
        "controller": 0,
    }
    wings: card_facts.Json = {
        "name": "Wings of Velis Vel",
        "spell": True,
        "controller": 1,
    }
    position: card_facts.Json = {
        "turn": 1,
        "step": "PrecombatMain",
        "active": 0,
        "kind": "Priority",
        "purpose": "priority",
        "flips": [],
        "taps": [],
        "forced": [],
    }
    entry: card_facts.Json = {
        "setup": {
            "turn": 1,
            "active": 0,
            "step": "PrecombatMain",
            "players": [{"battlefield": []}, {"battlefield": []}],
        },
        "actions": [
            {"action": "Resolve"},
            {
                "action": "Assert",
                "assertion": {"assert": "Life", "player": 0, "life": 20},
            },
        ],
        "trace": [
            {**position, "decider": 1, "stack": [trigger, trigger, wings]},
            {**position, "decider": 0, "stack": [trigger, trigger]},
        ],
    }
    export = xmage_java.Export(card="Trainer", scenario="wait", method="wait")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    writer.trace = [
        xmage.Position.of(t) for t in cast(list[card_facts.Json], entry["trace"])
    ]
    for i, (action, p) in enumerate(zip(writer.actions, writer.trace)):
        writer.index = i
        writer.act(action, p)
    assert [line.split("(")[0] for line in export.body[-4:]] == [
        "resolveTop",
        "resolveSpell",
        "waitStack",
        "runCode",
    ]
    assert (
        'resolveSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Wings of Velis Vel");'
        in export.body
    )


def test_refuses_stop_with_targeted_enters_spell_on_stack() -> None:
    trigger: card_facts.Json = {
        "kind": "Triggered",
        "trigger": "Enters",
        "targets": [{"kind": "Permanent", "count": 1, "other": True}],
        "instructions": [{"kind": "Modify", "objects": "Target 0"}],
    }
    entry: card_facts.Json = {
        "setup": {
            "turn": 1,
            "active": 0,
            "step": "PrecombatMain",
            "players": [{"battlefield": []}],
        },
        "actions": [],
        "trace": [
            {
                "turn": 1,
                "step": "PrecombatMain",
                "active": 0,
                "decider": 0,
                "kind": "Priority",
                "purpose": "priority",
                "stack": [
                    {"name": "Imperial Aerosaur", "spell": True, "controller": 0}
                ],
                "flips": [],
                "taps": [],
                "forced": [],
            }
        ],
        "cards": {
            "Imperial Aerosaur": {
                "faces": [{"name": "Imperial Aerosaur", "abilities": [trigger]}]
            }
        },
    }
    export = xmage_java.Export(card="Otepec Huntmaster", scenario="stop", method="stop")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    writer.trace = [
        xmage.Position.of(t) for t in cast(list[card_facts.Json], entry["trace"])
    ]
    with pytest.raises(
        card_facts.Unsupported, match="Imperial Aerosaur's targeted enters trigger"
    ):
        xmage_guards.refuse_unresolved_targeted_enters_trigger(writer)
    # Without the spell on the stack, stopping succeeds.
    writer.trace[-1].stack = []
    xmage_guards.refuse_unresolved_targeted_enters_trigger(writer)


def test_an_untapped_time_vault_in_player_a_setup_is_unsupported() -> None:
    # XMage puts the Vault onto the battlefield tapped and never untaps it, and asks to skip
    # turn 1 ("Missing CHOICE def"), so a scenario that starts with it untapped can't play.
    oracle = (
        "Time Vault enters tapped.\nTime Vault doesn't untap during your untap step."
    )
    entry: card_facts.Json = {
        "setup": {
            "turn": 3,
            "active": 0,
            "step": "PrecombatMain",
            "players": [{"battlefield": [{"card": "Time Vault"}]}, {"battlefield": []}],
        },
        "actions": [],
        "cards": {"Time Vault": {"faces": [{"name": "Time Vault"}]}},
    }
    export = xmage_java.Export(card="Time Vault", scenario="vault", method="vault")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    writer.cards.oracle["Time Vault"] = oracle
    untapped: card_facts.Json = {"card": "Time Vault", "tapped": False}
    with pytest.raises(card_facts.Unsupported, match="untapped Time Vault"):
        xmage_guards.refuse_untapped_vault(writer, "playerA", untapped)
    xmage_guards.refuse_untapped_vault(writer, "playerB", untapped)
    # Tonberry enters tapped with a stun counter, so XMage's first untap only removes it.
    writer.cards.oracle["Tonberry"] = (
        "This creature enters tapped with a stun counter on it."
    )
    with pytest.raises(card_facts.Unsupported, match="untapped Tonberry"):
        xmage_guards.refuse_untapped_vault(
            writer, "playerA", {"card": "Tonberry", "tapped": False}
        )
    xmage_guards.refuse_untapped_vault(
        writer, "playerA", {"card": "Time Vault", "tapped": True}
    )


def test_becomes_untapped_triggers_with_a_tapped_entry_are_unsupported() -> None:
    # XMage puts the Gates onto the battlefield tapped and untaps them in turn 1, which
    # triggers Wake Thrasher before a scenario that Vellum starts with them untapped.
    entry: card_facts.Json = {
        "setup": {
            "turn": 3,
            "active": 0,
            "step": "PrecombatMain",
            "players": [
                {"battlefield": [{"card": "Wake Thrasher"}]},
                {"battlefield": []},
            ],
        },
        "actions": [],
        "cards": {"Wake Thrasher": {"faces": [{"name": "Wake Thrasher"}]}},
    }
    export = xmage_java.Export(card="Wake Thrasher", scenario="s", method="s")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    writer.cards.oracle["North Pole Gates"] = "This land enters tapped."
    writer.cards.oracle["Wake Thrasher"] = (
        "Whenever a permanent you control becomes untapped, this creature gets +1/+1."
    )
    gates: card_facts.Json = {"card": "North Pole Gates", "tapped": False}
    with pytest.raises(card_facts.Unsupported, match="becomes untapped"):
        xmage_guards.refuse_untapped_vault(writer, "playerA", gates)
    xmage_guards.refuse_untapped_vault(writer, "playerB", gates)


def test_a_setup_starting_at_a_targeted_main_phase_trigger_is_unsupported() -> None:
    # XMage asks for the target of Carpet of Flowers's precombat main phase trigger as the
    # start step begins ("Missing TARGET def"); Vellum's setup starts after that trigger.
    trigger = {
        "index": "Own 0",
        "kind": "Triggered",
        "trigger": "MainPhase",
        "targets": [{"kind": "Player", "count": 1}],
    }
    entry: card_facts.Json = {
        "setup": {
            "turn": 3,
            "active": 0,
            "step": "PrecombatMain",
            "players": [{"battlefield": [{"card": "Carpet"}]}, {"battlefield": []}],
        },
        "actions": [],
        "cards": {"Carpet": {"faces": [{"name": "Carpet", "abilities": [trigger]}]}},
    }
    export = xmage_java.Export(card="Carpet", scenario="start", method="start")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    with pytest.raises(card_facts.Unsupported):
        xmage_guards.refuse_targeted_start_trigger(writer)
    writer.setup["step"] = "Upkeep"
    xmage_guards.refuse_targeted_start_trigger(writer)


def test_a_grant_of_a_card_only_in_the_graveyard_is_not_active() -> None:
    # Chromatic Lantern in a graveyard gives no land "{T}: Add one mana of any color", so
    # Reflecting Pool is tapped by its own text, not that one.
    grant = {"kind": "Mana", "produces": {"colors": ["White"], "amount": 1}}
    cards: card_facts.Json = {
        "Lantern": {"faces": [{"name": "Lantern", "abilities": [], "grants": [grant]}]}
    }

    def seats(graveyard: list[str], hand: list[str]) -> card_facts.Json:
        return {
            "players": [
                {"graveyard": graveyard, "hand": hand, "battlefield": []},
                {"graveyard": [], "hand": [], "battlefield": []},
            ]
        }

    cases: list[tuple[list[str], list[str], list[card_facts.Json], bool]] = [
        (["Lantern"], [], [], False),
        (["Lantern"], [], [{"action": "Assert", "card": "Lantern"}], False),
        (["Lantern"], ["Lantern"], [], True),
        ([], [], [], True),
        (["Lantern"], [], [{"action": "Cast", "card": "Lantern"}], True),
    ]
    for graveyard, hand, actions, kept in cases:
        facts = card_facts.Cards(cards)
        xmage_guards.drop_inert_grants(facts, seats(graveyard, hand), actions)
        assert bool(facts.grants) == kept


def test_a_setup_permanent_choosing_a_player_is_unsupported() -> None:
    # XMage asks Stuffy Doll's "choose a player" during setup ("Missing CHOICE def"),
    # whereas Vellum's setup puts it onto the battlefield without a chosen player.
    entry: card_facts.Json = {
        "setup": {
            "turn": 3,
            "active": 0,
            "step": "PrecombatMain",
            "players": [
                {"battlefield": [{"card": "Stuffy Doll"}]},
                {"battlefield": []},
            ],
        },
        "actions": [],
        "cards": {"Stuffy Doll": {"faces": [{"name": "Stuffy Doll"}]}},
    }
    export = xmage_java.Export(card="Stuffy Doll", scenario="doll", method="doll")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    writer.cards.oracle["Stuffy Doll"] = "As Stuffy Doll enters, choose a player."
    with pytest.raises(card_facts.Unsupported, match="Stuffy Doll"):
        xmage_guards.refuse_setup_choice(writer, {"card": "Stuffy Doll"})
    writer.cards.oracle["Invasion"] = (
        "As a Siege enters, choose an opponent to protect it."
    )
    xmage_guards.refuse_setup_choice(writer, {"card": "Invasion"})


def test_a_setup_discard_replacement_with_a_hand_is_unsupported() -> None:
    # XMage applies Mox Diamond's "discard a land card instead" when setup puts it onto the
    # battlefield and asks its controller before turn 1 ("Missing CHOICE def"), where
    # Vellum's setup asks nothing. With an empty hand there is nothing to discard.
    entry: card_facts.Json = {
        "setup": {
            "turn": 3,
            "active": 0,
            "step": "PrecombatMain",
            "players": [{"battlefield": []}, {"battlefield": []}],
        },
        "actions": [],
        "cards": {"Mox Diamond": {"faces": [{"name": "Mox Diamond"}]}},
    }
    export = xmage_java.Export(card="Mox Diamond", scenario="mox", method="mox")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    writer.cards.oracle["Mox Diamond"] = (
        "If this artifact would enter, you may discard a land card instead."
    )
    mox: card_facts.Json = {"card": "Mox Diamond"}
    with pytest.raises(card_facts.Unsupported, match="Mox Diamond"):
        xmage_guards.refuse_setup_discard_replacement(writer, mox, ["Island"])
    xmage_guards.refuse_setup_discard_replacement(writer, mox, [])


def test_a_tap_ability_is_not_confused_with_the_same_cost_mana_ability() -> None:
    # Both paragraphs start "{T}:", but only the second is the nonmana ability.
    tap = {"parts": [{"action": "Tap", "of": "This"}]}
    described: dict[str, object] = {
        "Made-Up Land": {
            "faces": [
                {
                    "name": "Made-Up Land",
                    "abilities": [
                        {
                            "index": "Own 0",
                            "kind": "Mana",
                            "cost": tap,
                            "produces": {"colors": ["White"], "amount": 1},
                        },
                        {"index": "Own 1", "kind": "Activated", "cost": tap},
                    ],
                }
            ]
        }
    }
    oracle = {
        "Made-Up Land": "{T}: Add {W}.\n{T}: Return target legendary creature to its "
        "owner's hand."
    }
    cards = card_facts.Cards(described, oracle)
    assert (
        cards.ability_text("Made-Up Land", "Own", 1) == "{T}: Return target legendary"
    )


def test_a_response_reserves_the_any_color_land_for_the_next_payment() -> None:
    # XMage can pay the first generic cost with either land. If it taps the
    # Commons early, the script has no color choice for that payment.
    oracle = {
        "Plains": "{T}: Add {W}.",
        "Archway Commons": "{T}: Add one mana of any color.",
    }
    described: dict[str, object] = {}
    for name, colors in (
        ("Plains", ["White"]),
        ("Archway Commons", ["White", "Blue", "Black", "Red", "Green"]),
    ):
        ability = {
            "kind": "Mana",
            "index": "Own 0",
            "cost": {"parts": [{"action": "Tap", "of": "This"}]},
            "produces": {"colors": colors, "amount": 1},
        }
        described[name] = {"faces": [{"name": name, "abilities": [ability]}]}
    cards = card_facts.Cards(described, oracle)
    payments: xmage_payment.Payments = xmage_payment.Payments(
        cards, {"playerA": set(oracle)}
    )

    def pay(name: str, stack: bool) -> list[str]:
        made: card_facts.Json = {
            "source": name,
            "color": "White",
            "amount": 1,
            "restricted": False,
        }
        return payments.pay(
            "playerA", "1, PhaseStep.PRECOMBAT_MAIN", stack, [name], [made], None
        )

    assert pay("Plains", True) == [
        'tapSource(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Plains", "{T}: Add {W}");'
    ]
    assert pay("Archway Commons", False) == [
        'tapSource(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Archway Commons", "{T}: Add one mana of any color");',
        'setChoice(playerA, "White");',
    ]


def test_a_tap_for_a_commanders_color_names_the_color_it_made() -> None:
    # With two or more colors among the player's commanders, XMage asks which one Command
    # Tower makes. Left without an answer, it picks one at random and the cast can fail.
    text = "{T}: Add one mana of any color in your commander's color identity"
    ability = {
        "kind": "Mana",
        "index": "Own 0",
        "cost": {"parts": [{"action": "Tap", "of": "This"}]},
        "produces": {"colors": [], "amount": 0},
        "instructions": [{"kind": "AddProduct", "player": "You"}],
    }
    cards = card_facts.Cards(
        {
            "Command Tower": {
                "faces": [{"name": "Command Tower", "abilities": [ability]}]
            }
        },
        {"Command Tower": text + "."},
    )
    payments = xmage_payment.Payments(cards, {"playerA": {"Command Tower"}})
    made: card_facts.Json = {
        "source": "Command Tower",
        "color": "Green",
        "amount": 1,
        "restricted": False,
    }
    at = "1, PhaseStep.PRECOMBAT_MAIN"
    assert payments.pay("playerA", at, False, ["Command Tower"], [made], None) == [
        f'tapSource({at}, playerA, "Command Tower", "{text}");',
        f'setOptionalChoice(playerA, {at}, "Green");',
    ]


def test_a_payment_xmage_chooses_is_unsupported_with_a_source_that_asks_a_color() -> (
    None
):
    # Gemstone Mine makes one mana of any color, and XMage asks which color when it taps the
    # Mine. A card that triggers on tapping for mana (Manabarbs) makes the exporter leave
    # the payment to XMage, which may tap the Mine, and the script has no choice queued
    # for the question ("Missing CHOICE def").
    paragraphs = {
        "Gemstone Mine": [
            "{T}, Remove a mana counter from this land: Add one mana of any color."
        ],
        "Manabarbs": [
            "Whenever a player taps a land for mana, Manabarbs deals 1 damage to that player."
        ],
    }
    abilities = {"Manabarbs": [{"kind": "Triggered"}]}
    cards = SimpleNamespace(
        faces={"Gemstone Mine": 0, "Manabarbs": 0},
        paragraphs=lambda name: paragraphs.get(name, []),
        abilities=lambda name, *a: abilities.get(name, []),
        sacrificed_for_mana_of_any_color=lambda name: False,
        restricted_mana=lambda name: False,
    )
    payments = xmage_payment.Payments(cast(Any, cards))
    with pytest.raises(card_facts.Unsupported, match="asks for a color"):
        payments.pay(
            "playerA", "1, PhaseStep.PRECOMBAT_MAIN", False, ["Gemstone Mine"], [], None
        )


def test_a_trampler_with_no_power_queues_no_damage_division() -> None:
    # CR 510.1a: a creature with no power assigns no combat damage, and XMage asks nothing of it.
    faces = xmage_java.Faces.load(
        card_store.STORE, ["Colossal Dreadmaw", "Snapcaster Mage"]
    )
    combatants: list[card_facts.Json] = [
        {"card": "Colossal Dreadmaw", "trample": True, "power": 0, "lethal": 6},
        {"card": "Snapcaster Mage", "trample": False, "power": 2, "lethal": 1},
    ]
    assert (
        xmage_trample.trample_amount(
            faces, "Colossal Dreadmaw", "Snapcaster Mage", combatants
        )
        is None
    )


def test_setup_places_a_counter_doubler_after_a_permanent_with_counters(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    # XMage would double the loyalty the planeswalker is set up with.
    monkeypatch.setattr(
        "vellum_tools.xmage_classes.uses",
        lambda name, code: name == "Doubling Season",
    )
    doubler: card_facts.Json = {"card": "Doubling Season"}
    walker: card_facts.Json = {
        "card": "Chandra, Fire Artisan",
        "counters": {"kind": "Loyalty", "count": 10},
    }
    assert xmage_entry_order.setup_order([doubler, walker]) == [
        (1, walker),
        (0, doubler),
    ]
    plain: card_facts.Json = {"card": "Chandra, Fire Artisan"}
    assert xmage_entry_order.setup_order([doubler, plain]) == [(0, doubler), (1, plain)]


def test_empty_hidden_pick_after_resolution_declines_if_asked() -> None:
    card = "Stoneforge Mystic"
    choose = {"kind": "Choose", "objects": "InZoneOf Hand", "hidden": True}
    ability = {"index": "Own 1", "kind": "Activated", "instructions": [choose]}
    entry: card_facts.Json = {
        "setup": {"turn": 3, "active": 0, "step": "PrecombatMain"},
        "actions": [{"action": "Resolve"}, {"action": "Assert"}],
        "cards": {card: {"faces": [{"name": card, "abilities": [ability]}]}},
    }
    export = xmage_java.Export(card=card, scenario="no Equipment", method="none")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    before = xmage.Position.of(
        {
            "turn": 3,
            "step": "PrecombatMain",
            "decider": 0,
            "kind": "Priority",
            "purpose": "priority",
            "stack": [{"name": card, "spell": False, "controller": 0}],
            "flips": [],
            "taps": [],
            "forced": [],
        }
    )
    answer: card_facts.Json = {
        "player": 0,
        "turn": 3,
        "step": "PrecombatMain",
        "kind": "ChooseUpTo",
        "purpose": "look",
        "pick": {"pick": "Done"},
    }
    after = replace(before, stack=[], forced=[answer])
    writer.trace = [before, after]
    writer.index = 1
    xmage_unasked.forced_answers(writer, after)
    assert export.body == [
        'setOptionalChoice(playerA, 1, PhaseStep.PRECOMBAT_MAIN, "No");'
    ]


def test_the_stop_after_a_hand_pick_of_any_number_may_go_unasked() -> None:
    # XMage asks for no more once no card of the hand fits, as after the only creature card.
    card = "Last March of the Ents"
    choose = {"kind": "Choose", "hidden": True, "count": 255}
    ability = {"index": "Own 1", "kind": "Spell", "instructions": [choose]}
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
        "cards": {card: {"faces": [{"name": card, "abilities": [ability]}]}},
    }
    export = xmage_java.Export(card=card, scenario="one creature", method="none")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    position = xmage.Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "decider": 0,
            "kind": "ChooseUpTo",
            "purpose": "look",
            "stack": [{"name": card, "spell": True, "controller": 0}],
            "flips": [],
            "taps": [],
            "forced": [],
        }
    )
    for pick in ({"pick": "Card", "card": "Island"}, {"pick": "Done"}):
        writer.answer({"player": 0, "kind": "ChooseUpTo", "pick": pick}, position)
    assert export.body == [
        'setChoice(playerA, "Island");',
        "setOptionalChoice(playerA, 1, PhaseStep.PRECOMBAT_MAIN, TestPlayer.CHOICE_SKIP);",
    ]


@pytest.mark.parametrize(
    ("card", "oracle_text", "expected_selector"),
    [
        (
            "Rite of the Moth",
            "Return target creature card from your graveyard to the battlefield with a "
            "finality counter on it.\nFlashback {3}{W}{W}{B}",
            r"Rite of the Moth\tFlashback {3}{W}{W}{B}",
        ),
        (
            "Dread Return",
            "Return target creature card from your graveyard to the battlefield.\n"
            "Flashback—Sacrifice three creatures.",
            r"Dread Return\tFlashback ",
        ),
        (
            "Chainer's Edict",
            "Target player sacrifices a creature.\nFlashback—{1}{B}, Pay 3 life.",
            r"Chainer's Edict\tFlashback {1}{B}",
        ),
        (
            "Firecat Blitz",
            "Create X 1/1 red Elemental Cat creature tokens with haste.\n"
            "Flashback—{R}{R}, Sacrifice X Mountains.",
            r"Firecat Blitz\tFlashback Sacrifice X ",
        ),
        (
            "Open Communications",
            "Draw a card.\nBeam me up {2}{U} (You may cast this card from your graveyard.)",
            r"Open Communications\tBeam me up {2}{U}",
        ),
    ],
)
def test_a_cast_from_the_graveyard_activates_the_ability_of_its_keyword(
    card: str, oracle_text: str, expected_selector: str
) -> None:
    keyword = "BeamMeUp" if "Beam me up" in expected_selector else "Flashback"
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [
            {"action": "Cast", "player": 0, "card": card, "face": 0, "costs": 1}
        ],
        "cards": {
            card: {
                "faces": [
                    {
                        "name": card,
                        "casting": [
                            {"bit": 0, "keyword": keyword, "alternative": True}
                        ],
                    }
                ]
            }
        },
    }
    faces = xmage_java.Faces(
        back={},
        land_back={},
        loyalty={},
        defense={},
        mana_cost={card: "{1}{B}"},
        sagas=set(),
        oracle={card: oracle_text},
        toughness={},
    )
    export = xmage_java.Export(card=card, scenario="flashback", method="flashback")
    writer = xmage.Exporter(entry, faces, export)
    pos = xmage.Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "decider": 0,
            "kind": "Priority",
            "purpose": "priority",
            "stack": [],
            "flips": [],
            "taps": [],
            "forced": [],
        }
    )
    writer.trace = [pos]
    writer.index = 0
    writer.cast(cast(list[card_facts.Json], entry["actions"])[0], pos)
    assert export.body == [
        "waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);",
        f'activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{expected_selector}");',
    ]


@pytest.mark.parametrize(
    ("costs", "expected"),
    [([], "Flashback {3}"), ([["Introduction to Prophecy", "{1}"]], "Flashback {1}")],
)
def test_granted_flashback_activates_the_ability_with_the_cost_it_was_granted(
    costs: list[list[str]], expected: str
) -> None:
    card = "Introduction to Prophecy"
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [
            {"action": "Cast", "player": 0, "card": card, "face": 0, "costs": 0}
        ],
        "cards": {card: {"faces": [{"name": card, "casting": []}]}},
    }
    faces = xmage_java.Faces(
        back={},
        land_back={},
        loyalty={},
        defense={},
        mana_cost={card: "{3}"},
        sagas=set(),
        oracle={card: "Scry 2, then draw a card."},
        toughness={},
    )
    export = xmage_java.Export(card=card, scenario="flashback", method="flashback")
    writer = xmage.Exporter(entry, faces, export)
    pos = xmage.Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "decider": 0,
            "kind": "Priority",
            "purpose": "priority",
            "stack": [],
            "flips": [],
            "taps": [],
            "forced": [],
            "flashback": [card],
            "flashback_costs": costs,
        }
    )
    writer.trace = [pos]
    writer.index = 0
    writer.cast(cast(list[card_facts.Json], entry["actions"])[0], pos)
    assert export.body == [
        "waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);",
        f'activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{expected}");',
    ]


def test_printed_flashback_rejects_extra_casting_option_and_ability_stack() -> None:
    card = "Rite of the Moth"
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [
            {"action": "Cast", "player": 0, "card": card, "face": 0, "costs": 3}
        ],
        "cards": {
            card: {
                "faces": [
                    {
                        "name": card,
                        "casting": [
                            {"bit": 0, "keyword": "Flashback", "alternative": True},
                            {"bit": 1, "keyword": "Kicker", "alternative": False},
                        ],
                    }
                ]
            }
        },
    }
    faces = xmage_java.Faces(
        back={},
        land_back={},
        loyalty={},
        defense={},
        mana_cost={card: "{1}{W}{B}{B}"},
        sagas=set(),
        oracle={card: "Flashback {3}{W}{W}{B}"},
        toughness={},
    )
    export = xmage_java.Export(card=card, scenario="flashback", method="flashback")
    writer = xmage.Exporter(entry, faces, export)
    pos = xmage.Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "decider": 0,
            "kind": "Priority",
            "purpose": "priority",
            "stack": [],
            "flips": [],
            "taps": [],
            "forced": [],
        }
    )
    writer.trace = [pos]
    writer.index = 0
    with pytest.raises(card_facts.Unsupported, match="another casting option"):
        writer.cast(cast(list[card_facts.Json], entry["actions"])[0], pos)

    ability_stack = replace(
        pos, stack=[{"name": "Snapcaster Mage", "spell": False, "controller": 0}]
    )
    writer.trace = [ability_stack]
    with pytest.raises(card_facts.Unsupported, match="stack of abilities"):
        writer.cast(
            {"action": "Cast", "player": 0, "card": card, "face": 0, "costs": 1},
            ability_stack,
        )


@pytest.mark.parametrize(
    ("name", "oracle", "cost_mana", "expected"),
    [
        (
            "Oboro, Palace in the Clouds",
            "{1}: Return Oboro to its owner's hand.",
            "{1}",
            "{1}: Return",
        ),
        (
            "Eron the Relentless",
            "{R}{R}{R}: Regenerate Eron.",
            "{R}{R}{R}",
            "{R}{R}{R}: Regenerate",
        ),
        (
            "Shivan Gorge",
            "{2}{R}, {T}: Shivan Gorge deals 1 damage to each opponent.",
            "{2}{R}",
            "{2}{R}, {T}:",
        ),
        (
            "Made-Up Creature",
            "{1}: Put a +1/+1 counter on another creature.",
            "{1}",
            "{1}: Put a +1/+1",
        ),
        # XMage's max speed ability grants the ability, whose rule text has no ability word.
        (
            "Made-Up Racer",
            "Max speed — {3}: Draw a card.",
            "{3}",
            "{3}: Draw a card.",
        ),
        # XMage says this as "... unless any player pays {1}".
        (
            "Rhystic Circle",
            "{1}: Any player may pay {1}. If no one does, prevent that damage.",
            "{1}",
            "{1}:",
        ),
    ],
)
def test_ability_text_stops_before_card_self_reference(
    name: str, oracle: str, cost_mana: str, expected: str
) -> None:
    parts: list[card_facts.Json] = []
    if "{T}" in oracle:
        parts.append({"action": "Tap", "of": "This"})
    cards = card_facts.Cards(
        {
            name: {
                "faces": [
                    {
                        "name": name,
                        "abilities": [
                            {
                                "index": "Own 0",
                                "kind": "Activated",
                                "cost": {"mana": cost_mana, "parts": parts},
                            }
                        ],
                    }
                ]
            }
        },
        {name: oracle},
    )
    assert cards.ability_text(name, "Own", 0) == expected


@pytest.mark.parametrize(
    ("oracle", "expected"),
    [
        ("Equip {2}", "Equip {2}"),
        # CR 702.6c: "Equip [quality] creature" may target only such a creature, and
        # XMage's rule text of the ability has the quality.
        ("Equip legendary creature {2}", "Equip legendary creature {2}"),
        (
            "Equip Knight {2} ({2}: Attach to target Knight you control.)",
            "Equip Knight {2}",
        ),
    ],
)
def test_the_selector_of_an_only_equip_line(oracle: str, expected: str) -> None:
    ability: card_facts.Json = {
        "index": "Own 0",
        "kind": "Activated",
        "cost": {"mana": "{2}", "parts": []},
        "instructions": [{"kind": "Attach", "objects": "This"}],
    }
    name = "Made-Up Sword"
    cards = card_facts.Cards(
        {name: {"faces": [{"name": name, "abilities": [ability]}]}},
        {name: oracle},
    )
    assert xmage_costs.ability_text(cards, name, "Own", 0) == expected


@pytest.mark.parametrize(
    ("oracle", "expected"),
    [
        (
            '''Enchanted creature has "{T}: This creature deals 1 damage to any target."''',
            "{T}:",
        ),
        (
            """Equipped creature has "{T}: Scry 1." (To scry, look at a card.)""",
            "{T}: Scry 1",
        ),
    ],
)
def test_the_selector_of_a_granted_ability(oracle: str, expected: str) -> None:
    ability: card_facts.Json = {
        "kind": "Activated",
        "cost": {"parts": [{"action": "Tap", "of": "This"}]},
    }
    name = "Made-Up Aura"
    cards = card_facts.Cards(
        {name: {"faces": [{"name": name, "abilities": [], "grants": [ability]}]}},
        {name: oracle},
    )
    assert xmage_costs.ability_text(cards, name, "Granted", 0) == expected


@pytest.mark.parametrize(
    ("is_hand_put", "expected"),
    [
        (True, ["setChoice(playerA, true);", 'setChoice(playerA, "Plains");']),
        (False, ["setChoice(playerA, true);", 'addTarget(playerA, "Plains");']),
    ],
)
def test_hidden_hand_pick_routes_put_into_play_to_choice_queue(
    monkeypatch: pytest.MonkeyPatch, is_hand_put: bool, expected: list[str]
) -> None:
    source = "Arboreal Grazer" if is_hand_put else "Show and Tell"
    monkeypatch.setattr(
        "vellum_tools.xmage_classes.uses",
        lambda name, effect: (
            is_hand_put
            and name == source
            and effect == "PutCardFromHandOntoBattlefieldEffect"
        ),
    )
    instructions: list[card_facts.Json] = [
        {
            "kind": "Choose",
            "hidden": True,
            "optional": True,
            "objects": "InZoneOf Hand",
        },
        {"kind": "PutOntoBattlefield", "objects": "Those"},
    ]
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
        "cards": {
            source: {
                "faces": [
                    {
                        "name": source,
                        "abilities": [{"kind": "Spell", "instructions": instructions}],
                    }
                ]
            }
        },
    }
    export = xmage_java.Export(card=source, scenario="put", method="put")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    pos = xmage.Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "decider": 0,
            "kind": "ChooseUpTo",
            "stack": [{"name": source, "controller": 0}],
            "flips": [],
            "taps": [],
            "forced": [],
        }
    )
    writer.answer(
        {
            "player": 0,
            "kind": "ChooseUpTo",
            "pick": {"pick": "Card", "card": "Plains"},
        },
        pos,
    )
    assert export.body == expected


@pytest.mark.parametrize(
    ("oracle", "answer", "expected"),
    [
        (
            "Trample\nSoulshift 8 (When this creature dies, you may return target Spirit.)",
            "Yes",
            [],
        ),
        (
            "Soulshift 8\nWhenever this creature attacks, you may draw a card.",
            "Yes",
            ["setChoice(playerA, true);"],
        ),
    ],
)
def test_soulshift_yes_skips_unasked_choice_but_keeps_other_may(
    oracle: str, answer: str, expected: list[str]
) -> None:
    source = "Body of Jukai"
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [],
        "cards": {source: {"faces": [{"name": source, "abilities": []}]}},
    }
    faces = xmage_java.Faces(
        back={},
        land_back={},
        loyalty={},
        defense={},
        mana_cost={source: "{7}{G}{G}"},
        sagas=set(),
        oracle={source: oracle},
        toughness={source: 5},
    )
    export = xmage_java.Export(card=source, scenario="soulshift", method="soulshift")
    writer = xmage.Exporter(entry, faces, export)
    pos = xmage.Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "decider": 0,
            "kind": "YesNo",
            "stack": [{"name": source, "controller": 0}],
            "flips": [],
            "taps": [],
            "forced": [],
        }
    )
    writer.answer(
        {"player": 0, "kind": "YesNo", "pick": {"pick": answer}},
        pos,
    )
    assert export.body == expected


@pytest.mark.parametrize("card", ["Venerable Kumo", "Generated"])
def test_declining_soulshift_is_unsupported_in_a_random_scenario(card: str) -> None:
    # XMage returns the card without asking, so the scripted no would go unused.
    kumo = "Venerable Kumo"
    faces = xmage_java.Faces(
        back={},
        land_back={},
        loyalty={},
        defense={},
        mana_cost={},
        sagas=set(),
        oracle={kumo: "Reach\nSoulshift 4 (You may return target Spirit.)"},
        toughness={},
    )
    setup: card_facts.Json = {"turn": 1, "active": 0, "step": "PrecombatMain"}
    entry: card_facts.Json = {"setup": setup, "actions": [], "cards": {}}
    export = xmage_java.Export(card=card, scenario="soulshift", method="soulshift")
    writer = xmage.Exporter(entry, faces, export)
    assert xmage_costs.unasked_soulshift(writer, kumo, "Yes")
    if card == "Generated":
        with pytest.raises(card_facts.Unsupported, match="soulshift"):
            xmage_costs.unasked_soulshift(writer, kumo, "No")
    else:
        assert not xmage_costs.unasked_soulshift(writer, kumo, "No")


def test_a_player_passes_for_each_object_resolved_before_their_response() -> None:
    # Player B activates Oboro in response to Soured Springs' trigger, not to the Arid Mesa
    # that player A activated and resolved before it.
    passes = xmage_guards.MissedPasses()
    waiting = {"playerB"}
    passes.resolved(waiting, 2)  # Arid Mesa's ability
    assert passes.before("playerA", waiting, stacked=False) == []
    assert passes.before("playerB", waiting, stacked=True) == [2]
    assert passes.before("playerB", set(), stacked=True) == []


@pytest.mark.parametrize(
    ("ability", "costly"),
    [
        ({"kind": "Mana", "cost": {"parts": [{"action": "Tap"}]}}, False),
        (
            {
                "kind": "Mana",
                "cost": {"parts": [{"action": "Tap"}, {"action": "Sacrifice"}]},
            },
            True,
        ),
        ({"kind": "Mana", "instructions": [{"kind": "DealDamage"}]}, True),
        ({"kind": "Activated", "instructions": [{"kind": "DealDamage"}]}, False),
    ],
)
def test_mana_that_costs_more_than_a_tap(
    ability: card_facts.Json, costly: bool
) -> None:
    assert xmage_guards.costs_more_than_a_tap(ability) == costly


def test_a_three_color_lands_tap_is_replayed_beside_an_any_color_land() -> None:
    # Vellum pays with Mystic Monastery's {R}. Left to XMage, the payment could tap
    # Gateway Plaza instead, whose color the script has no choice queued to answer.
    monastery = "Mystic Monastery"
    cards = card_facts.Cards(
        {
            monastery: {
                "faces": [
                    {
                        "name": monastery,
                        "abilities": [
                            {
                                "kind": "Mana",
                                "cost": {"parts": [{"action": "Tap", "of": "This"}]},
                                "produces": {
                                    "colors": ["White", "Blue", "Red"],
                                    "amount": 1,
                                },
                            }
                        ],
                    }
                ]
            }
        },
        {monastery: "{T}: Add {U}, {R}, or {W}."},
    )
    mana: list[card_facts.Json] = [
        {"source": monastery, "color": "Red", "amount": 1, "restricted": False}
    ]

    assert xmage_payment.Payments(cards).pay(
        "playerA", "1, PhaseStep.PRECOMBAT_MAIN", False, [monastery], mana, None
    ) == [
        'tapSource(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mystic Monastery", "{T}: Add {R}");'
    ]


def test_a_priced_tap_is_paid_with_the_mana_vellum_spent_on_it() -> None:
    # Capital City's {1} was paid with Forest's {G}. Tapped after Swamp, XMage could pay
    # it with the {B} the spell needs.
    tap = {"action": "Tap", "of": "This"}
    cards = card_facts.Cards(
        {
            name: {
                "faces": [
                    {
                        "name": name,
                        "abilities": [
                            {
                                "kind": "Mana",
                                "cost": {"parts": [tap], **price},
                                "produces": {"colors": colors, "amount": 1},
                            }
                        ],
                    }
                ]
            }
            for name, price, colors in (
                ("Forest", {}, ["Green"]),
                ("Swamp", {}, ["Black"]),
                (
                    "Capital City",
                    {"mana": "{1}"},
                    ["White", "Blue", "Black", "Red", "Green"],
                ),
            )
        },
        {
            "Forest": "{T}: Add {G}.",
            "Swamp": "{T}: Add {B}.",
            "Capital City": "{1}, {T}: Add one mana of any color.",
        },
    )
    made: list[card_facts.Json] = []
    for i, (name, color) in enumerate(
        (("Forest", "Green"), ("Swamp", "Black"), ("Capital City", "Black"))
    ):
        production = {"color": color, "amount": 1, "restricted": False}
        made.append({"source": name, "tap": i, **production})
    mana = xmage_pool.priced_mana(
        {"mana": made, "tap_payments": [{"tap": 2, "spent": [0, 0, 0, 0, 1, 0]}]}
    )
    taps = ["Forest", "Swamp", "Capital City"]

    commands = xmage_payment.Payments(cards).as_made_taps(
        "playerA", "1, PhaseStep.PRECOMBAT_MAIN", taps, mana
    )

    assert [c.split('"')[1] for c in commands if c.startswith("tapSource(")] == [
        "Forest",
        "Capital City",
        "Swamp",
    ]


def test_a_token_xmage_names_otherwise_is_written_by_its_name() -> None:
    assert xmage_java.java_string("Human Citizen Token") == '"Human Token"'
    # An activation names its source before a tab and the ability's text after it.
    activation = xmage_java.java_string("Jace Token\t-1: Surveil 1")
    assert json.loads(activation) == "Jace\t-1: Surveil 1"


@pytest.mark.parametrize(
    ("parts", "cost", "activations"),
    [([], "{1}", 1), ([{"action": "Tap", "of": "This"}], "{1}", 0), ([], "", 0)],
)
def test_a_priced_mana_ability_that_taps_nothing_is_replayed(
    parts: list[dict[str, str]], cost: str, activations: int
) -> None:
    # Barrels of Blasting Jelly's "{1}: Add one mana of any color" taps nothing, so the trace
    # records its mana and no tap of it.
    ability: card_facts.Json = {"kind": "Mana", "cost": {"mana": cost, "parts": parts}}
    assert mana_symbols.untapped_taps([ability], {"source": "Jelly"}) == activations


@pytest.mark.parametrize(("paid", "with_life"), [(3, 0), (2, 1), (1, 2), (0, 2)])
def test_phyrexian_symbols_the_mana_did_not_pay_are_paid_with_life(
    paid: int, with_life: int
) -> None:
    lines: list[str] = []
    payment = replace(at_priority(), mana=[{"amount": 1}] * paid)
    exporter = SimpleNamespace(
        payment=lambda: payment,
        emit=lines.append,
        index=0,
        actions=[{"action": "Cast", "player": 0}],
        trace=[at_priority()],
    )
    xmage_costs.phyrexian_life(cast(Any, exporter), "playerA", "{1}{B/P}{B/P}")
    assert lines == ["setChoice(playerA, true);"] * with_life


def test_a_filter_spends_one_mana_before_the_phyrexian_cost() -> None:
    mana = xmage_pool.priced_mana(
        {
            "mana": [{"tap": i, "amount": 1} for i in (0, 1, 2, 2)],
            "tap_payments": [{"tap": 2, "spent": [0, 1, 0, 0, 0, 0]}],
        }
    )
    assert xmage_costs.mana_spent(0, mana, 0) == 3


def test_a_creature_tapped_for_station_is_not_a_mana_source() -> None:
    station: card_facts.Json = {
        "purpose": "station",
        "pick": {"pick": "Card", "card": "Greenhouse Propagator"},
    }
    position: card_facts.Json = {
        "taps": ["Greenhouse Propagator", "Greenhouse Propagator", "Forest"],
        "forced": [station],
    }
    # One of the two was tapped for mana.
    assert payment_trace.mana_taps(position) == ["Greenhouse Propagator", "Forest"]


@pytest.mark.parametrize(
    ("text", "targets"),
    [
        ("−11: Search your library for any number of colorless nonland cards", True),
        ("search your library and/or graveyard for an artifact card", False),
        ("Search its owner's graveyard, hand, and library for any number", False),
    ],
)
def test_a_search_of_only_your_library_takes_targets(text: str, targets: bool) -> None:
    abilities: list[card_facts.Json] = [{"instructions": [{"kind": "SearchZones"}]}]
    faces: list[card_facts.Json] = [{"name": "Searcher", "abilities": abilities}]
    described: card_facts.Json = {"Searcher": {"shape": "Single", "faces": faces}}
    cards = card_facts.Cards(described, {"Searcher": text})
    assert cards.choices_as_targets("Searcher") is targets
    # A creature tapped for station is a cost, not something the search finds.
    exporter = cast(Any, SimpleNamespace(cards=cards))
    station = xmage_take.choice_command(exporter, "Searcher", "ChooseObject", "station")
    assert station == "setChoice"


def test_a_search_that_leaves_the_found_card_in_a_library_takes_targets() -> None:
    search: card_facts.Json = {"kind": "SearchZones", "rest": "KeepWithoutShuffle"}
    faces: list[card_facts.Json] = [
        {"name": "Searcher", "abilities": [{"instructions": [search]}]}
    ]
    described: card_facts.Json = {"Searcher": {"shape": "Single", "faces": faces}}
    text = "search that player's library for a card"
    cards = card_facts.Cards(described, {"Searcher": text})
    assert cards.choices_as_targets("Searcher")


@pytest.mark.parametrize(
    ("asks", "card", "lines"),
    [
        (False, None, ["setChoice(playerA, TestPlayer.CHOICE_SKIP);"]),
        (False, "Ox", ['setChoice(playerA, "Ox");']),
        (True, None, ["setChoice(playerA, false);"]),
        (True, "Ox", ["setChoice(playerA, true);", 'setChoice(playerA, "Ox");']),
    ],
)
def test_a_granted_put_from_hand_asks_as_its_effect_does(
    asks: bool, card: str | None, lines: list[str], monkeypatch: pytest.MonkeyPatch
) -> None:
    granted: card_facts.Json = {"instructions": [{"kind": "Choose", "hidden": True}]}
    faces: list[card_facts.Json] = [{"name": "Grimoire", "grants": [granted]}]
    cards = card_facts.Cards({"Grimoire": {"shape": "Single", "faces": faces}})
    assert xmage_optional.granted_hand_put(cards, "Grizzly Bears") == "Grimoire"
    monkeypatch.setattr(xmage_classes, "uses", lambda *_: asks)
    emitted: list[str] = []
    xmage_optional.pick_hand_put(
        cast(Any, SimpleNamespace(emit=emitted.append)),
        "playerA",
        cast(Any, SimpleNamespace(object_name=str)),
        card,
        "Grimoire",
    )
    assert emitted == lines


@pytest.mark.parametrize(
    ("changed", "answers"), [("Ox", ["true"]), ("Bear", ["false", "true"])]
)
def test_spellskite_declines_each_target_before_the_one_it_changes(
    changed: str, answers: list[str], monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(xmage_classes, "uses", lambda *_: True)
    ox: card_facts.Json = {"kind": "Target", "pick": {"pick": "Card", "card": "Ox"}}
    bear: card_facts.Json = {"kind": "Target", "pick": {"pick": "Card", "card": "Bear"}}
    casting = SimpleNamespace(purpose="target", stack=[{"name": "Frost Breath"}])
    resolving = SimpleNamespace(
        purpose="change-target",
        stack=[{"name": "Frost Breath"}, {"name": "Spellskite"}],
    )
    change: card_facts.Json = {"pick": {"pick": "Card", "card": changed}}
    lines: list[str] = []
    exporter = SimpleNamespace(
        actions=[ox, bear, change],
        trace=[casting, casting, resolving],
        index=2,
        lines=lines,
    )
    assert xmage_retarget.retargets(
        cast(Any, exporter), change, cast(Any, resolving), "Spellskite", "playerB"
    )
    assert lines == [f"setChoice(playerB, {a});" for a in answers]


@pytest.mark.parametrize(
    ("source", "targets"),
    [
        ("new DiscardEachPlayerEffect()", True),
        ("new TargetDiscard(1, 1); player.chooseTarget(target)", True),
        ("new TargetDiscard(1, 1); player.choose(target)", False),
        ("player.discard(1)", False),
    ],
)
def test_each_player_discards_from_the_queue_the_class_reads(
    source: str, targets: bool, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(xmage_classes, "uses", lambda _, name: name in source)
    assert xmage_take.discards_as_targets("Aclazotz, Deepest Betrayal") is targets


@pytest.mark.parametrize("with_life", [0, 1, 2])
def test_phyrexian_life_follows_the_answer_under_a_tax(with_life: int) -> None:
    # Thalia adds {1} to Dismember, so the mana paid does not say how many symbols it paid.
    answer: card_facts.Json = {
        "action": "Answer",
        "pick": {"pick": "Number", "n": with_life},
    }
    lines: list[str] = []
    exporter = SimpleNamespace(
        index=0,
        actions=[{"action": "Cast"}, answer],
        trace=[
            SimpleNamespace(forced=[]),
            SimpleNamespace(purpose="phyrexian-cost", forced=[]),
        ],
        emit=lines.append,
    )
    xmage_costs.phyrexian_life(cast(Any, exporter), "playerA", "{1}{B/P}{B/P}")
    assert lines == ["setChoice(playerA, true);"] * with_life


def test_life_paid_for_a_colors_symbols_is_answered_once_for_each() -> None:
    # K'rrik lets life pay for {B}. Vellum records the one way to pay with no lands.
    pick: card_facts.Json = {"pick": "Number", "n": 2}
    forced: card_facts.Json = {
        "action": "Answer",
        "player": 0,
        "purpose": "phyrexian-cost",
        "pick": pick,
    }
    lines: list[str] = []

    def exporter(action: str) -> Any:
        return SimpleNamespace(
            index=1,
            actions=[{"action": action}, {"action": "Resolve"}],
            trace=[
                SimpleNamespace(purpose=None, forced=[]),
                SimpleNamespace(purpose=None, forced=[forced]),
            ],
            emit=lines.append,
            player=lambda seat: "playerA",
        )

    casting = exporter("Cast")
    casting.index = 0
    xmage_costs.phyrexian_life(casting, "playerA", "{B}{B}")
    assert lines == ["setChoice(playerA, true);"] * 2
    # The cast answered them already, and an effect that resolves has not.
    lines.clear()
    xmage_costs.life_in_resolution(exporter("Cast"), forced)
    assert not lines
    xmage_costs.life_in_resolution(exporter("Resolve"), forced)
    assert lines == ["setChoice(playerA, true);"] * 2


@pytest.mark.parametrize(
    ("before", "taps", "refused"),
    [("TurnFaceUp", ["Plains"], True), ("Cast", [], True), ("Cast", ["Plains"], False)],
)
def test_a_plan_the_trace_does_not_say_is_refused(
    before: str, taps: list[str], refused: bool
) -> None:
    exporter = SimpleNamespace(
        index=1,
        actions=[{"action": before}, {"action": "Answer"}],
        trace=[None, None, SimpleNamespace(taps=taps, mana=[])],
    )
    if refused:
        with pytest.raises(card_facts.Unsupported):
            xmage_guards.refuse_unsaid_plan(cast(Any, exporter))
    else:
        xmage_guards.refuse_unsaid_plan(cast(Any, exporter))


def test_ending_a_search_of_three_zones_skips_each_of_them() -> None:
    zones = "Search its owner's graveyard, hand, and library for any number of cards"
    exporter = SimpleNamespace(
        faces=SimpleNamespace(
            oracle={"Extraction": zones, "Tutor": "Search your library"}
        ),
        at=lambda _: "1, PhaseStep.UPKEEP",
    )
    skip = "setOptionalChoice(playerA, 1, PhaseStep.UPKEEP, TestPlayer.CHOICE_SKIP);"
    for card, lines in {"Extraction": [skip, skip], "Tutor": []}.items():
        found = xmage_optional.skipped_zones(
            cast(Any, exporter), "playerA", card, cast(Any, None)
        )
        assert found == lines


def test_crewing_ends_with_an_optional_skip() -> None:
    pick: card_facts.Json = {
        "action": "Answer",
        "kind": "ChooseObject",
        "pick": {"pick": "Card", "card": "Graceful Adept"},
    }
    # Vellum makes the last pick without asking where only one creature will do.
    forced: card_facts.Json = {
        "purpose": "crew",
        "pick": {"pick": "Card", "card": "Ox"},
    }
    lines: list[str] = []
    taken: set[int] = set()
    exporter = SimpleNamespace(
        index=0,
        actions=[{"action": "Activate"}, pick, {"action": "Resolve"}],
        trace=[
            None,
            SimpleNamespace(object_name=str, forced=[]),
            SimpleNamespace(object_name=str, forced=[forced]),
        ],
        emit=lines.append,
        taken=taken,
        at=lambda _: "1, PhaseStep.PRECOMBAT_MAIN",
    )
    xmage_costs.crew_picks(cast(Any, exporter), "playerA", cast(Any, None))
    assert lines == [
        'setChoice(playerA, "Graceful Adept");',
        'setChoice(playerA, "Ox");',
        "setOptionalChoice(playerA, 1, PhaseStep.PRECOMBAT_MAIN, TestPlayer.CHOICE_SKIP);",
    ]
    assert taken == {id(pick), id(forced)}


def test_a_cost_of_a_chosen_object_is_named_by_its_first_word() -> None:
    def ability(index: int, action: str, zone: str) -> dict[str, object]:
        part = {"action": action, "of": "Chosen", "zone": zone, "count": 1}
        return {"index": f"Own {index}", "kind": "Activated", "cost": {"parts": [part]}}

    described: dict[str, object] = {
        "Made-Up Altar": {
            "faces": [
                {
                    "name": "Made-Up Altar",
                    "abilities": [
                        ability(0, "Sacrifice", "Battlefield"),
                        ability(1, "Sacrifice", "Battlefield"),
                        ability(2, "Discard", "Hand"),
                        ability(3, "Exile", "Graveyard"),
                        {
                            "index": "Own 4",
                            "kind": "Activated",
                            "cost": {
                                "mana": "{2}",
                                "parts": [{"action": "Discard", "of": "This"}],
                            },
                            "instructions": [{"kind": "Search"}],
                        },
                    ],
                }
            ]
        }
    }
    oracle = {
        "Made-Up Altar": "Sacrifice a creature: Draw a card.\n"
        "Sacrifice a land: You gain 1 life.\n"
        "Discard a card: Draw a card.\n"
        "Exile a card from your graveyard: Draw a card.\n"
        "Swampcycling {2} ({2}, Discard this card: Search.)"
    }
    cards = card_facts.Cards(described, oracle)
    assert [cards.ability_text("Made-Up Altar", "Own", i) for i in range(5)] == [
        "Sacrifice a creature: Draw a card.",
        "Sacrifice a land: You gain 1",
        "Discard",
        "Exile",
        "Swampcycling {2}",
    ]


def position(**fields: object) -> Any:
    given: dict[str, Any] = {
        "turn": 1,
        "step": "PrecombatMain",
        "kind": "Priority",
        "forced": [],
    }
    return SimpleNamespace(**given | fields)


def stacked(name: str, spell: bool = False) -> card_facts.Json:
    return {"name": name, "spell": spell, "controller": 0}


def at_priority(*stack: card_facts.Json) -> xmage_trace.Position:
    """A real position, so the exporter can call any of its methods."""
    return xmage_trace.Position(
        turn=1,
        step="PrecombatMain",
        decider=None,
        kind="Priority",
        purpose=None,
        stack=list(stack),
        flips=[],
        taps=[],
        forced=[],
        flashback=[],
        face_down=[],
        creatures=[],
    )


@pytest.mark.parametrize(("earlier", "waits"), [("Mire", True), ("Temple", False)])
def test_a_response_to_an_ability_waits_for_it_to_be_on_top(
    earlier: str, waits: bool
) -> None:
    # The player would otherwise respond over the fetch land's ability, which XMage gives
    # them priority on first, rather than over the land's trigger that followed it.
    top = at_priority(stacked("Temple"))
    lines: list[str] = []
    exporter = SimpleNamespace(
        index=1,
        actions=[{"action": "Resolve"}, {"action": "Activate", "player": 1}],
        trace=[at_priority(stacked(earlier)), top],
        emit=lines.append,
        at=lambda _: "1, PhaseStep.PRECOMBAT_MAIN",
    )
    xmage_stack.wait_for_top(cast(Any, exporter), "playerB", top)
    expected = 'waitStackTop(1, PhaseStep.PRECOMBAT_MAIN, playerB, 0, 1, "Temple");'
    assert lines == [expected] * waits


def test_a_response_to_a_permanents_own_trigger_waits_for_its_spell_to_resolve() -> (
    None
):
    # The spell and the trigger share a name: the responder would otherwise tap its mana over
    # the spell, which hands the caster a priority that runs their next command too early.
    top = at_priority(stacked("Temple"))
    lines: list[str] = []
    exporter = SimpleNamespace(
        index=1,
        actions=[{"action": "Resolve"}, {"action": "Cast", "player": 1}],
        trace=[at_priority(stacked("Temple", spell=True)), top],
        emit=lines.append,
        at=lambda _: "1, PhaseStep.PRECOMBAT_MAIN",
    )
    xmage_stack.wait_for_top(cast(Any, exporter), "playerB", top)
    assert lines == [
        'waitStackTop(1, PhaseStep.PRECOMBAT_MAIN, playerB, 0, 1, "Temple");'
    ]


@pytest.mark.parametrize("passed_trigger", [False, True])
def test_a_response_only_passes_an_earlier_matching_ability_once(
    passed_trigger: bool,
) -> None:
    # The spell, its trigger, and then its activation. A pass for the spell
    # alone doesn't advance XMage past the earlier trigger.
    top = at_priority(stacked("Temple"))
    lines: list[str] = []
    exporter = SimpleNamespace(
        index=3,
        actions=[
            {"action": "Resolve"},
            {"action": "Resolve"},
            {"action": "Activate", "player": 0},
            {"action": "Cast", "player": 1},
        ],
        trace=[at_priority(stacked("Temple", True)), top, at_priority(), top],
        emit=lines.append,
        at=lambda _: "1, PhaseStep.PRECOMBAT_MAIN",
    )
    xmage_stack.wait_for_top(
        cast(Any, exporter),
        "playerB",
        top,
        missed_passes=[0, 1] if passed_trigger else [0],
    )
    resolve = "resolveTop(1, PhaseStep.PRECOMBAT_MAIN, playerB);"
    wait = 'waitStackTop(1, PhaseStep.PRECOMBAT_MAIN, playerB, 0, 1, "Temple");'
    assert lines == ([wait] if passed_trigger else [resolve, wait])


def test_a_response_after_a_resolve_replaces_an_ability_of_the_same_source() -> None:
    # Dark Depths activates {3} to remove its last ice counter, Resolve pops that ability,
    # and the state trigger goes straight on the stack with the same source name and
    # spell=False. PlayerB must let the first ability resolve before responding to the trigger.
    top = at_priority(stacked("Dark Depths"))
    lines: list[str] = []
    exporter = SimpleNamespace(
        index=3,
        actions=[
            {"action": "Activate", "player": 0},
            {"action": "Resolve"},
            {"action": "Answer", "kind": "Priority", "player": 0},
            {"action": "Cast", "player": 1},
        ],
        trace=[at_priority(), top, top, top],
        emit=lines.append,
        at=lambda _: "1, PhaseStep.PRECOMBAT_MAIN",
    )
    xmage_stack.wait_for_top(cast(Any, exporter), "playerB", top)
    assert lines == [
        "resolveTop(1, PhaseStep.PRECOMBAT_MAIN, playerB);",
        'waitStackTop(1, PhaseStep.PRECOMBAT_MAIN, playerB, 0, 1, "Dark Depths");',
    ]


@pytest.mark.parametrize("activated", [0, 1])
def test_trigger_order_and_activation_identify_each_copy(activated: int) -> None:
    card = "Connecting the Dots"
    permanent = {"card": card, "tapped": False, "face": 0, "counters": None}
    player = {"life": 20, "hand": [], "library": [], "graveyard": [], "exile": []}
    abilities = [
        {"index": "Own 0", "kind": "Triggered", "trigger": "Attacks"},
        {
            "index": "Own 1",
            "kind": "Activated",
            "cost": {
                "mana": "{1}{R}",
                "parts": [
                    {"action": "DiscardHand"},
                    {"action": "Sacrifice", "of": "This"},
                ],
            },
        },
    ]
    order = {
        "kind": "TriggerOrder",
        "player": 0,
        "purpose": "trigger-order",
        "pick": {"pick": "Card", "card": card},
    }
    # Both answers are automatic in Vellum. XMage asks only for the first.
    first = {**order, "source_ref": {"player": 0, "index": 1}}
    priority = {
        "turn": 1,
        "step": "PrecombatMain",
        "decider": 0,
        "kind": "Priority",
        "stack": [],
        "flips": [],
        "taps": [],
        "forced": [],
    }
    entry: card_facts.Json = {
        "card": card,
        "name": "two linked piles",
        "cards": {card: {"faces": [{"name": card, "abilities": abilities}]}},
        "setup": {
            "seed": 0,
            "turn": 1,
            "step": "PrecombatMain",
            "active": 0,
            "players": [
                {**player, "battlefield": [permanent, permanent]},
                {**player, "battlefield": []},
            ],
        },
        "actions": [
            {"action": "Activate", "player": 0, "card": card, "ability": {"Own": 1}},
            {"action": "Resolve"},
        ],
        "trace": [
            {
                **priority,
                "forced": [first, order],
                "source_ref": {"player": 0, "index": activated},
            },
            {**priority, "stack": [stacked(card)]},
        ],
    }
    faces = xmage_java.Faces.load(card_store.STORE, [card])
    export = xmage_export.export_one(entry, 1, faces, {card})
    assert export.unsupported is None, export.unsupported
    setup = [
        line for line in export.body if line.startswith("addCard(Zone.BATTLEFIELD")
    ]
    assert f"{card}@vellum_source_playerA_1" in setup[1]
    assert f"{card}@vellum_source_playerA_{activated}" in setup[activated]
    assert [line for line in export.body if line.startswith("setChoice(")] == [
        'setChoice(playerA, "vellum-trigger\\tvellum_source_playerA_1\\ttext\\t");'
    ]
    (activate,) = [line for line in export.body if line.startswith("activateAbility(")]
    assert f'"vellum_source_playerA_{activated}\\t' in activate


def test_identical_triggers_in_one_stack_entry_are_unsupported() -> None:
    order = {"kind": "TriggerOrder", "pick": {"card": "Urza's Saga"}}
    merged = position(forced=[order, order], stack=[stacked("Urza's Saga")])
    with pytest.raises(card_facts.Unsupported, match="one stack entry"):
        xmage_forced.refuse_merged_triggers(merged)
    apart = position(forced=[order, order], stack=[stacked("Urza's Saga")] * 2)
    xmage_forced.refuse_merged_triggers(apart)


def test_an_unanswered_scry_at_the_end_is_unsupported() -> None:
    with pytest.raises(card_facts.Unsupported, match="unanswered scry"):
        xmage_guards.refuse_unanswered_scry([position(purpose="scry")])
    xmage_guards.refuse_unanswered_scry([position(purpose="priority")])


def counted(card: str) -> card_facts.Json:
    assertion = {"assert": "Count", "card": card}
    return {"action": "Assert", "assertion": assertion}


RANDOM_THEN_CHOSEN = "Target opponent discards a card at random, then discards a card."


@pytest.mark.parametrize(
    ("text", "later", "choice"),
    [
        (RANDOM_THEN_CHOSEN, [counted("Forest")], '"vellum:or-another:Island"'),
        ("Target opponent discards a card.", [], '"Island"'),
        (RANDOM_THEN_CHOSEN, [{"action": "Cast"}], '"Island"'),
        (RANDOM_THEN_CHOSEN, [counted("Island")], '"Island"'),
    ],
)
def test_a_pick_a_random_discard_may_have_taken_accepts_another(
    text: str, later: list[card_facts.Json], choice: str
) -> None:
    exporter = SimpleNamespace(
        index=0,
        actions=[{"action": "Answer"}, *later],
        faces=SimpleNamespace(oracle={"Stupor": text}),
    )
    given = xmage_optional.discard_or_another(cast(Any, exporter), "Stupor", "Island")
    assert given == choice


@pytest.mark.parametrize(("forced", "found"), [([], False), (["discard"], True)])
def test_a_discard_that_may_empty_the_hand_is_answered_optionally(
    forced: list[str], found: bool
) -> None:
    exporter = SimpleNamespace(
        index=0,
        trace=[
            position(purpose="discard"),
            position(purpose="discard"),
            position(purpose="priority", forced=[{"purpose": p} for p in forced]),
        ],
    )
    assert xmage_optional.forced_to_discard_next(cast(Any, exporter)) is found


@pytest.mark.parametrize(("entered", "text"), [("Ascension", True), ("Mole", False)])
def test_a_trigger_of_a_permanent_that_did_not_enter_is_named_by_its_source(
    entered: str, text: bool
) -> None:
    abilities = [
        {"index": f"Own {i}", "kind": "Triggered", "trigger": "Enters"}
        for i in range(2)
    ]
    facts = card_facts.Cards(
        {"Ascension": {"faces": [{"name": "Ascension", "abilities": abilities}]}},
        {"Ascension": "When this enchantment enters, airbend."},
    )
    exporter = SimpleNamespace(
        cards=facts,
        index=1,
        actions=[{"action": "Resolve"}, {"action": "Answer"}],
        trace=[position(stack=[stacked(entered, spell=True)]), position(stack=[])],
    )
    named = xmage_order.order_by_card(cast(Any, exporter), "Ascension")
    assert named == ("When {this} enters, airbend." if text else None)


@pytest.mark.parametrize(("power", "asked"), [(4, False), (5, True)])
def test_a_trampler_with_only_lethal_damage_is_not_asked_to_divide_it(
    power: int, asked: bool
) -> None:
    faces = SimpleNamespace(oracle={}, toughness={})
    combatants: list[card_facts.Json] = [
        {"card": "Rampager", "trample": True, "power": power, "lethal": 4},
        {"card": "Mentor", "trample": False, "power": 3, "lethal": 4},
    ]
    share = xmage_trample.trample_amount(
        cast(Any, faces), "Rampager", "Mentor", combatants
    )
    assert share == (4 if asked else None)


@pytest.mark.parametrize(("purposes", "yes"), [(["sacrifice"], True), ([], False)])
def test_a_sacrifice_taken_without_asking_as_a_cost_says_yes_to_xmage(
    purposes: list[str], yes: bool
) -> None:
    lines: list[str] = []
    exporter = SimpleNamespace(
        cards=SimpleNamespace(first_cost=lambda *_: "Sacrifice"),
        index=0,
        actions=[{}] + [{"action": "Answer"}] * len(purposes),
        trace=[None] + [position(kind="ChooseObject", purpose=p) for p in purposes],
        emit=lines.append,
        player=lambda _: "playerA",
    )
    cast_action: card_facts.Json = {"card": "Bargain", "face": 0, "player": 0}
    xmage_costs.settled_first_cost(cast(Any, exporter), cast_action, cast(Any, None))
    assert lines == ["setChoice(playerA, true);"] * yes


@pytest.mark.parametrize(("purposes", "yes"), [([], True), (["cost-choice"], False)])
@pytest.mark.parametrize("first", ["Behold", "Reveal"])
def test_a_behold_or_reveal_cost_says_yes_only_if_xmage_alone_asks(
    purposes: list[str], yes: bool, first: str
) -> None:
    lines: list[str] = []
    exporter = SimpleNamespace(
        cards=SimpleNamespace(first_cost=lambda *_: first),
        index=0,
        actions=[{}] + [{"action": "Answer"}] * len(purposes),
        trace=[None] + [position(kind="Mode", purpose=p) for p in purposes],
        emit=lines.append,
        player=lambda _: "playerA",
        at=lambda _: "1, PhaseStep.PRECOMBAT_MAIN",
    )
    cast_action: card_facts.Json = {"card": "Exhale", "face": 0, "player": 0}
    before = SimpleNamespace(creatures=[0, 0])
    xmage_costs.settled_first_cost(cast(Any, exporter), cast_action, cast(Any, before))
    asked = 'setOptionalChoice(playerA, 1, PhaseStep.PRECOMBAT_MAIN, "Yes");'
    assert lines == [asked] * yes


@pytest.mark.parametrize("exile", [False, True])
def test_cast_replays_scripted_and_forced_cost_picks(exile: bool) -> None:
    name = "March of Otherworldly Light" if exile else "Crop Rotation"
    first, second = ("Oust", "Path to Exile") if exile else ("Forest", "Island")
    purpose = "exile-cost" if exile else "sacrifice"
    kind = "ChooseUpTo" if exile else "ChooseObject"
    facts = (
        {
            "casting": [
                {"bit": 0, "keyword": "ReducingExileFromHand", "alternative": False}
            ]
        }
        if exile
        else {"additional_cost": [{"action": "Sacrifice", "of": "Chosen"}]}
    )
    action: card_facts.Json = {
        "action": "Cast",
        "card": name,
        "face": 0,
        "player": 0,
        "costs": int(exile),
    }
    pick: card_facts.Json = {
        "action": "Answer",
        "kind": kind,
        "player": 0,
        "pick": {"pick": "Card"},
    }
    scripted: card_facts.Json = pick | {"pick": {"pick": "Card", "card": first}}
    forced: card_facts.Json = pick | {
        "purpose": purpose,
        "pick": {"pick": "Card", "card": second},
    }
    done: card_facts.Json = pick | {"purpose": purpose, "pick": {"pick": "Done"}}
    before = at_priority()
    paying = replace(before, kind=kind, purpose=purpose)
    after = replace(before, forced=[forced, done] if exile else [])
    entry: card_facts.Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": [action, scripted],
        "cards": {name: {"faces": [{"name": name, **facts}]}},
    }
    export = xmage_java.Export(name, "payment", "payment")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    writer.trace = [before, paying, after]
    xmage_costs.prepare_cast_costs(writer, action, before)
    writer.answer(scripted, paying)
    for answer in after.forced:
        writer.forced(answer, after)

    assert export.body == [
        *(["setCastExileCount(playerA, 2);"] if exile else []),
        f'setChoice(playerA, "{first}");',
        *([f'setChoice(playerA, "{second}");'] if exile else []),
    ]


def test_a_blocker_after_a_tapped_one_of_its_name_is_named_by_index() -> None:
    def setup(*tapped: bool) -> card_facts.Json:
        battlefield = [{"card": "Wetland Sambar", "tapped": t} for t in tapped]
        return {"players": [{"battlefield": []}, {"battlefield": battlefield}]}

    name = "Wetland Sambar"
    assert xmage_trample.blocking_name(setup(True, False), 1, name) == f"{name}:1"
    assert xmage_trample.blocking_name(setup(False, True), 1, name) == name


def test_a_cost_xmage_words_differently_is_named_as_xmage_writes_it() -> None:
    tap = {"action": "Tap", "of": "This"}
    food = {"mana": "{2}", "parts": [tap, {"action": "Sacrifice", "of": "This"}]}
    evidence = {
        "action": "Exile",
        "of": "Chosen",
        "zone": "Graveyard",
        "total_mana_value": 3,
    }
    name = "Made-Up Snack"
    abilities = [
        {"index": f"Own {i}", "kind": "Activated", "cost": cost}
        for i, cost in enumerate((food, food, {"parts": [tap, evidence]}))
    ]
    cards = card_facts.Cards(
        {name: {"faces": [{"name": name, "abilities": abilities}]}},
        {
            name: "{2}, {T}, Sacrifice this artifact: You gain 3 life.\n"
            "{2}, {T}, Sacrifice this artifact: Target opponent loses 3 life.\n"
            "{T}, Collect evidence 3: Tap target creature."
        },
    )
    assert [cards.ability_text(name, "Own", i) for i in range(3)] == [
        "{2}, {T}, Sacrifice {this}: You gain 3",
        "{2}, {T}, Sacrifice {this}: Target opponent loses",
        "{T}, Collect evidence 3",
    ]


def test_a_mana_value_cost_of_only_some_cards_is_no_evidence() -> None:
    """The Capitoline Triad's "Exile any number of historic cards" is named by its own words."""
    part: card_facts.Json = {"action": "Exile", "of": "Chosen", "total_mana_value": 30}
    ability: card_facts.Json = {"kind": "Activated"}
    assert mana_symbols.cost_text(ability, {}, [part]) == "Collect evidence 30"
    some: card_facts.Json = {**part, "filtered": True}
    assert mana_symbols.cost_text(ability, {}, [some]) == "Exile any number of"


def test_a_die_rolled_as_a_cost_is_named_by_its_words() -> None:
    """Clay Golem's "{6}, Roll a d8"."""
    part: card_facts.Json = {"action": "RollDie", "count": 8}
    ability: card_facts.Json = {"kind": "Activated"}
    assert mana_symbols.cost_text(ability, {"mana": "{6}"}, [part]) == "{6}, Roll a d8:"


def test_revealing_a_secretly_chosen_opponent_is_named_by_its_words() -> None:
    """Stalking Leonin's "Reveal the player you chose", whose engine name says no such words."""
    part: card_facts.Json = {"action": "RevealChosenOpponent", "of": "This"}
    ability: card_facts.Json = {"kind": "Activated"}
    assert mana_symbols.cost_text(ability, {}, [part]) == "Reveal the player you chose"


@pytest.mark.parametrize(
    ("text", "asks"),
    [
        ("{T}: Add one mana of any color", True),
        ("{T}: Add X mana of any one color, where X is the greatest power", True),
        ("{T}: Add {G}", False),
    ],
)
def test_a_tap_for_mana_of_one_chosen_color_asks_which(text: str, asks: bool) -> None:
    assert xmage_payment.asks_which_color(text) is asks


def test_xmage_is_told_to_stop_after_fewer_targets_than_the_most() -> None:
    # "Up to two target players", of which the player chose one, or two one after the other.
    lines: list[str] = []
    exporter = cast(xmage.Exporter, SimpleNamespace(targets_short=1, emit=lines.append))
    here = cast(xmage_trace.Position, None)
    xmage_unasked.stop_short_of_most(exporter, "playerA", {}, here, None)
    assert lines == ["addTarget(playerA, TestPlayer.TARGET_SKIP);"]
    xmage_unasked.stop_short_of_most(exporter, "playerA", {}, here, None)
    assert len(lines) == 1


def test_a_scenario_that_ends_with_a_discard_cost_unpaid_is_unsupported() -> None:
    exporter = cast(
        xmage.Exporter, SimpleNamespace(take_pending=None, rolled_takes=set())
    )
    last = cast(
        xmage_trace.Position,
        SimpleNamespace(kind="ChooseObject", purpose="discard", paying_objects=True),
    )
    with pytest.raises(card_facts.Unsupported, match="not fully paid"):
        xmage_take.settle_unfinished(exporter, [last])


@pytest.mark.parametrize(
    ("take", "asked"),
    [
        ({"count": 1, "up_to": True}, (True, "addTarget")),
        # Of the cards an earlier instruction looked at, XMage asks for up to one.
        ({"count": 1, "up_to": True, "looked": True}, (False, "setChoice")),
        ({"count": 2, "up_to": True}, None),
        ({"count": 1}, None),
    ],
)
def test_one_optional_card_of_a_look_is_a_yes_or_no_and_a_target(
    take: card_facts.Json, asked: tuple[bool, str] | None
) -> None:
    # "You may put a creature card from among them onto the battlefield", with one such card.
    name = "Made-Up Scout"
    dig = {"kind": "Dig", "player": "You", "count": 5, "take": take}
    ability = {"index": "Own 0", "kind": "Triggered", "instructions": [dig]}
    faces: card_facts.Json = {name: {"faces": [{"name": name, "abilities": [ability]}]}}
    assert card_facts.Cards(faces).may_choose(name) == asked


def test_counters_that_need_the_card_cast_are_not_added_by_add_card() -> None:
    myojin = "This enters with a divinity counter on it if you cast it from your hand."
    assert xmage_java.entering_counters(myojin, "Divinity") == 0


@pytest.mark.parametrize(
    ("ability", "asked"),
    [
        ({"index": "Own 0", "kind": "Static", "casts_for_life": True}, 0),
        ({"index": "Own 0", "kind": "Static"}, card_facts.FREE),
    ],
)
def test_a_card_cast_only_for_life_leaves_xmage_no_cost_to_choose(
    ability: dict[str, Any], asked: int
) -> None:
    cards = card_facts.Cards(
        {
            "Eater": {
                "shape": "Single",
                "faces": [{"name": "Eater", "abilities": [ability]}],
            }
        }
    )
    assert xmage_exile.asked_costs(cards, card_facts.FREE) == asked


def test_a_name_starting_with_a_digit_still_names_a_java_class() -> None:
    name = xmage_java.class_name("70,000 Light-Years from Home")
    assert name == "Card70000LightYearsFromHomeVellumTest"


@pytest.mark.parametrize("asks", [True, False])
def test_a_card_in_exile_to_copy_is_taken_as_a_target(
    monkeypatch: pytest.MonkeyPatch, asks: bool
) -> None:
    # "You may have ~ become a copy of a creature card exiled with it" is a yes or no and then a
    # target, and "you may choose a creature card from among them" is up to one target.
    name = "Made-Up Shapeshifter"
    instructions = [
        {"kind": "Choose", "objects": "Matching", "optional": True},
        {"kind": "BecomeCopy", "objects": "This"},
    ]
    ability = {"index": "Own 0", "kind": "Triggered", "instructions": instructions}
    faces: card_facts.Json = {name: {"faces": [{"name": name, "abilities": [ability]}]}}
    exporter = cast(xmage.Exporter, SimpleNamespace(cards=card_facts.Cards(faces)))

    def uses(_card: str, _name: str) -> bool:
        return asks

    monkeypatch.setattr(xmage_optional.xmage_classes, "uses", uses)
    assert xmage_optional.optional_pick(exporter, name) == (asks, "addTarget")


@pytest.mark.parametrize(
    ("chooses", "queue"), [(True, "setChoice"), (False, "addTarget")]
)
def test_a_card_to_put_back_on_top_is_queued_where_xmage_asks_for_it(
    monkeypatch: pytest.MonkeyPatch, chooses: bool, queue: str
) -> None:
    # XMage's Thassa's Oracle asks `player.choose` for the card, where a card using one of
    # its shared look effects takes it as a target.
    name = "Made-Up Oracle"
    instructions = [{"kind": "Dig", "top": 1, "optional": True}]
    ability = {"index": "Own 0", "kind": "Triggered", "instructions": instructions}
    faces: card_facts.Json = {name: {"faces": [{"name": name, "abilities": [ability]}]}}
    exporter = cast(xmage.Exporter, SimpleNamespace(cards=card_facts.Cards(faces)))

    def uses(_card: str, _name: str) -> bool:
        return chooses

    monkeypatch.setattr(xmage_optional.xmage_classes, "uses", uses)
    assert xmage_optional.optional_pick(exporter, name) == (False, queue)


def test_champion_asks_whether_to_exile_and_then_which_permanent() -> None:
    name = "Made-Up Champion"
    ability = {
        "index": "Own 0",
        "kind": "Triggered",
        "instructions": [{"kind": "Champion"}],
    }
    faces: card_facts.Json = {name: {"faces": [{"name": name, "abilities": [ability]}]}}
    exporter = cast(xmage.Exporter, SimpleNamespace(cards=card_facts.Cards(faces)))
    assert xmage_optional.optional_pick(exporter, name) == (True, "setChoice")


def test_a_card_exiled_from_a_graveyard_is_a_choice_unless_another_is_open() -> None:
    name = "Made-Up Warden"
    instructions = [
        {"kind": "Choose", "objects": "All Graveyard"},
        {"kind": "Exile", "objects": "Those"},
    ]
    ability = {"index": "Own 0", "kind": "Loyalty", "instructions": instructions}
    faces: card_facts.Json = {name: {"faces": [{"name": name, "abilities": [ability]}]}}
    cards = card_facts.Cards(faces)
    for open_choice, expected in ((None, True), ("addTarget", False)):
        exporter = cast(
            xmage.Exporter, SimpleNamespace(cards=cards, may_choose=open_choice)
        )
        assert xmage_optional.exiles_chosen_graveyard_card(exporter, name) == expected


def test_a_choice_of_another_graveyard_card_is_one_pick_with_no_yes_or_no() -> None:
    # "If you sacrificed a permanent this way, you may return another permanent card from your
    # graveyard to your hand": XMage asks for up to one card.
    name = "Made-Up Brew"
    instructions = [
        {"kind": "SacrificeChosen", "player": "EachPlayer", "count": 1},
        {"kind": "Choose", "objects": "ExceptThoseOf", "optional": True},
        {"kind": "ReturnToHand", "objects": "Those"},
    ]
    ability = {"index": "Own 0", "kind": "Spell", "instructions": instructions}
    faces: card_facts.Json = {name: {"faces": [{"name": name, "abilities": [ability]}]}}
    exporter = cast(xmage.Exporter, SimpleNamespace(cards=card_facts.Cards(faces)))
    assert xmage_optional.optional_pick(exporter, name) == (False, "setChoice")


def test_an_optional_permanent_to_turn_face_up_is_one_pick_with_no_yes_or_no(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    # "You may turn a face-down creature you control face up" (Ugin's Mastery).
    name = "Made-Up Mastery"
    instructions = [
        {"kind": "Choose", "objects": "All Battlefield", "optional": True},
        {"kind": "TurnFaceUp", "objects": "Those"},
    ]
    ability = {"index": "Own 0", "kind": "Triggered", "instructions": instructions}
    faces: card_facts.Json = {name: {"faces": [{"name": name, "abilities": [ability]}]}}
    exporter = cast(xmage.Exporter, SimpleNamespace(cards=card_facts.Cards(faces)))
    source = "new TargetPermanent(0, 1, filter); player.choose(outcome, target, source)"
    monkeypatch.setattr(xmage_classes, "uses", lambda _, text: text in source)
    assert xmage_optional.optional_pick(exporter, name) == (False, "setChoice")


def test_one_optional_card_of_a_hand_looked_at_is_asked_without_a_yes(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    name = "Made-Up Recruiter"
    instructions = [
        {"kind": "LookAt", "player": "You", "objects": "InZoneOf Hand"},
        {
            "kind": "Choose",
            "player": "You",
            "objects": "InZoneOf Hand",
            "optional": True,
        },
        {"kind": "PutOntoBattlefield", "objects": "Those"},
    ]
    ability = {"index": "Own 0", "kind": "Triggered", "instructions": instructions}
    faces: card_facts.Json = {name: {"faces": [{"name": name, "abilities": [ability]}]}}
    exporter = cast(xmage.Exporter, SimpleNamespace(cards=card_facts.Cards(faces)))

    def uses(_card: str, text: str) -> bool:
        return text == "new TargetCard(0, 1, Zone.HAND,"

    monkeypatch.setattr(xmage_optional.xmage_classes, "uses", uses)
    assert xmage_optional.optional_pick(exporter, name) == (False, "setChoice")


@pytest.mark.parametrize("wrapper", ["DoWhenCostPaid", "DoIfCostPaid"])
def test_optional_tap_cost_asks_yes_or_no_then_set_choice(
    monkeypatch: pytest.MonkeyPatch, wrapper: str
) -> None:
    name = "Made-Up Guide"
    instructions = [
        {"kind": "Choose", "player": "You", "objects": "Other", "optional": True},
        {"kind": "Tap", "objects": "Those"},
    ]
    ability = {"index": "Own 0", "kind": "Triggered", "instructions": instructions}
    faces: card_facts.Json = {name: {"faces": [{"name": name, "abilities": [ability]}]}}
    exporter = cast(xmage.Exporter, SimpleNamespace(cards=card_facts.Cards(faces)))

    def uses(_card: str, text: str) -> bool:
        return text in (wrapper, "TapTargetCost")

    monkeypatch.setattr(xmage_optional.xmage_classes, "uses", uses)
    assert xmage_optional.optional_pick(exporter, name) == (True, "setChoice")


def test_a_counted_mana_tap_is_not_replayed_by_an_opponents_grant() -> None:
    cradle, guide = "Gaea's Cradle", "Great Divide Guide"
    cost: card_facts.Json = {"parts": [{"action": "Tap", "of": "This"}]}

    def tap(colors: list[str], amount: int) -> card_facts.Json:
        produces = {"colors": colors, "amount": amount}
        return {"kind": "Mana", "cost": cost, "produces": produces}

    colors = ["White", "Blue", "Black", "Red", "Green"]
    cards = card_facts.Cards(
        {
            cradle: {"faces": [{"name": cradle, "abilities": [tap([], 0)]}]},
            guide: {
                "faces": [{"name": guide, "abilities": [], "grants": [tap(colors, 1)]}]
            },
        },
        {cradle: "{T}: Add {G} for each creature you control."},
    )
    payment = xmage_payment.Payments(cards, {"playerA": {cradle}, "playerB": {guide}})
    mana: list[card_facts.Json] = [
        {"source": cradle, "color": "Green", "amount": 1, "restricted": False}
    ]

    assert payment.pay("playerA", "1, at", False, [cradle], mana, None) == [
        f'tapSource(1, at, playerA, "{cradle}", "{{T}}: Add {{G}}");'
    ]


def test_declining_a_siege_cast_is_unsupported() -> None:
    # XMage makes the whole defeated trigger optional, so declining the cast there also
    # skips the exile that CR 310.12b makes mandatory.
    entry: card_facts.Json = {
        "setup": {
            "turn": 3,
            "active": 0,
            "step": "PrecombatMain",
            "players": [{"battlefield": []}, {"battlefield": []}],
        },
        "actions": [],
        "cards": {},
    }
    export = xmage_java.Export(card="Invasion", scenario="siege", method="siege")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    writer.cards.oracle["Invasion"] = (
        "(As a Siege enters, choose an opponent to protect it.)"
    )
    with pytest.raises(card_facts.Unsupported, match="declining the exile"):
        xmage_guards.refuse_declined_siege_cast(writer, "Invasion")
    # Other offers to cast are declined as XMage asks them.
    xmage_guards.refuse_declined_siege_cast(writer, "Lantern")


@pytest.mark.parametrize(
    ("face", "name"), [(0, "Attic"), (1, "Cellar"), (2, "Attic // Cellar")]
)
def test_a_room_is_chosen_by_its_unlocked_doors(face: int, name: str) -> None:
    permanent: card_facts.Json = {"card": "Attic // Cellar", "face": face}
    setup: card_facts.Json = {"players": [{"battlefield": [permanent]}]}
    assert xmage_rooms.chosen_name(setup, 0, "Attic // Cellar") == name


@pytest.mark.parametrize(("costs", "picks"), [(0, "Island"), (1, "Island^Island")])
def test_a_silent_take_of_identical_cards_is_queued(costs: int, picks: str) -> None:
    card = "Consult the Star Charts"
    entry: card_facts.Json = {
        "setup": {
            "turn": 3,
            "active": 0,
            "step": "PrecombatMain",
            "players": [{"battlefield": []}, {"battlefield": []}],
        },
        "actions": [
            {"action": "Cast", "player": 0, "card": card, "face": 0, "costs": costs},
            {"action": "Resolve"},
            {"action": "Assert"},
        ],
        "cards": {
            card: {
                "faces": [
                    {
                        "name": card,
                        "abilities": [
                            {
                                "kind": "Spell",
                                "instructions": [
                                    {
                                        "kind": "Dig",
                                        "take": {"base": 1, "instead": 2},
                                        "rest": "Random",
                                    }
                                ],
                            }
                        ],
                        "casting": [{"bit": 0, "keyword": "Kicker"}],
                    }
                ]
            }
        },
    }
    export = xmage_java.Export(card=card, scenario="take", method="take")
    writer = xmage.Exporter(entry, fixture_faces(), export)
    writer.cards.oracle[card] = (
        "If this spell was kicked, put two of those cards into your hand instead."
    )
    before = xmage_trace.Position(
        turn=3,
        step="PrecombatMain",
        decider=0,
        kind="Priority",
        purpose="priority",
        stack=[{"name": card}],
        flips=[],
        taps=[],
        forced=[],
        flashback=[],
        face_down=[],
        creatures=[0, 0],
    )
    arranged: card_facts.Json = {
        "player": 0,
        "purpose": "arrange",
        "pick": {"card": "Island"},
    }
    after = replace(before, stack=[], forced=[arranged])
    writer.trace = [before, before, after]
    writer.index = 2
    xmage_forced.identical_take(writer, after)
    assert writer.lines == [f'addTarget(playerA, "{picks}");']


def test_entering_counters_reads_a_counter_put_on_her() -> None:
    oracle = "Arwen enters with an indestructible counter on her."
    assert xmage_java.entering_counters(oracle, "Indestructible") == 1


@pytest.mark.parametrize(
    ("card", "expected"),
    [
        (
            "Barrensteppe Siege",
            [
                'setChoice(playerB, "Abzan");',
                'clearModeAtStart(playerB, "Barrensteppe Siege");',
            ],
        ),
        (
            "Sorcerous Spyglass",
            [
                'setChoice(playerB, "PlayerA");',
                "setChoice(playerB, true);",
                'setChoice(playerB, "Black Lotus");',
            ],
        ),
        (
            "Corrupted Shapeshifter",
            ['addCard(Zone.GRAVEYARD, playerB, "Corrupted Shapeshifter");'],
        ),
    ],
)
def test_xmage_answers_what_a_setup_permanent_asks_as_it_enters(
    card: str, expected: list[str]
) -> None:
    """Vellum's setup puts a permanent on the battlefield without entering it, so it makes no
    choice there, where XMage's `addCard` enters it and asks."""
    faces = xmage_java.Faces.load(card_store.STORE, [card])
    cards = card_facts.Cards({}, faces.oracle)
    permanent: card_facts.Json = {
        "card": card,
        "tapped": False,
        "face": 0,
        "counters": None,
    }
    lines = xmage_java.battlefield_card(
        faces, cards, "playerB", permanent, "PrecombatMain", 0
    )
    assert all(line in lines for line in expected), lines


def test_a_search_names_a_card_that_is_also_a_face_down_permanent() -> None:
    entry = next(
        e for e in json.loads(FIXTURE.read_text()) if e["card"] == "Mana Drain"
    )
    export = xmage_java.Export(entry["card"], entry["name"], "search")
    exporter = xmage.Exporter(entry, fixture_faces(), export)
    at = xmage_trace.Position.of(
        entry["trace"][0] | {"purpose": "search", "face_down": ["Island"]}
    )
    action: card_facts.Json = {
        "action": "Answer",
        "player": 0,
        "kind": "ChooseUpTo",
        "pick": {"pick": "Card", "card": "Island"},
    }
    xmage_answer.queue_answer(exporter, action, at)
    assert any(line.endswith('"Island");') for line in export.body), export.body


def test_an_unanswered_surveil_at_the_end_is_unsupported() -> None:
    with pytest.raises(card_facts.Unsupported, match="unanswered surveil"):
        xmage_guards.refuse_unanswered_scry([position(purpose="surveil")])


def test_setup_refuses_ixidron_on_the_battlefield() -> None:
    setup: card_facts.Json = {
        "players": [
            {"battlefield": []},
            {"battlefield": [{"card": "Ixidron"}]},
        ]
    }
    oracle = {
        "Ixidron": "As this creature enters, turn all other nontoken creatures face down."
    }
    with pytest.raises(xmage.Unsupported, match="face down"):
        xmage_start.refuse_day_made_by_setup(setup, oracle)


def test_forced_library_pick_answers_the_spell_that_just_resolved() -> None:
    entomb = stacked("Entomb")
    boomerang = stacked("Trusty Boomerang")
    exporter = SimpleNamespace(
        actions=[{"action": "Resolve"}],
        index=1,
        trace=[position(stack=[boomerang, entomb])],
        cards=SimpleNamespace(choices_as_targets=lambda name: name == "Entomb"),
    )
    assert xmage_forced.searching(cast(Any, exporter), "Trusty Boomerang")


def test_madness_offer_can_follow_the_rest_of_a_discard() -> None:
    trace = [
        position(purpose="discard"),
        position(purpose="discard"),
        position(kind="Priority", purpose="priority"),
        position(kind="YesNo", purpose="madness"),
    ]
    assert xmage_guards.next_non_discard_purpose(trace, 0) == "madness"


@pytest.mark.parametrize(
    ("text", "made", "extra"),
    [
        ("{T}: Add one mana of any color", [("White", 1)], []),
        ("{T}: Add one mana of any color", [("White", 2)], ["White"]),
        ("{T}: Add {C}", [("Colorless", 1)], []),
        ("{T}: Add {C}", [("Colorless", 1), ("Blue", 1)], ["Blue"]),
    ],
)
def test_extra_mana_choices_exclude_the_sources_own_mana(
    monkeypatch: pytest.MonkeyPatch,
    text: str,
    made: list[tuple[str, int]],
    extra: list[str],
) -> None:
    monkeypatch.setattr(
        xmage_tap_colors, "_has_any_color_mana_change", lambda cards: True
    )
    mana = [
        cast(card_facts.Json, {"source": "Source", "color": color, "amount": amount})
        for color, amount in made
    ]
    assert (
        xmage_tap_colors.extra_any_color_choices(cast(Any, None), "Source", text, mana)
        == extra
    )


def test_a_discard_cost_may_be_unpayable_before_xmage_asks(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    source = "Ecstatic Electromancer"
    export = xmage_java.Export(card=source, scenario="empty hand", method="discard")
    writer = xmage.Exporter(
        {"setup": {"turn": 1, "active": 0, "step": "PrecombatMain"}, "actions": []},
        fixture_faces(),
        export,
    )
    monkeypatch.setattr(
        xmage_classes,
        "uses",
        lambda card, text: card == source
        and text in ("new DoIfCostPaid(", "new DiscardCardCost("),
    )
    p = xmage.Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "decider": 0,
            "kind": "YesNo",
            "purpose": "may",
            "stack": [stacked(source)],
            "flips": [],
            "taps": [],
            "forced": [],
        }
    )
    writer.answer({"player": 0, "kind": "YesNo", "pick": {"pick": "Yes"}}, p)
    assert export.body == [
        'setOptionalChoice(playerA, 1, PhaseStep.PRECOMBAT_MAIN, "Yes");'
    ]


def test_forced_discard_precedes_the_madness_decline(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    source = "Bazaar of Baghdad"
    export = xmage_java.Export(card=source, scenario="final discard", method="discard")
    writer = xmage.Exporter(
        {
            "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
            "actions": [{"action": "Answer"}, {"action": "Resolve"}],
        },
        fixture_faces(),
        export,
    )
    monkeypatch.setattr(
        xmage_classes,
        "uses",
        lambda card, text: card == source and text == "DrawDiscardControllerEffect(",
    )
    pick = {
        "action": "Answer",
        "player": 0,
        "turn": 1,
        "step": "PrecombatMain",
        "kind": "ChooseObject",
        "purpose": "discard",
        "pick": {"pick": "Card", "card": "Island"},
    }
    p = xmage.Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "decider": 0,
            "kind": "Priority",
            "purpose": "priority",
            "stack": [stacked("Murderous Compulsion")],
            "flips": [],
            "taps": [],
            "forced": [pick],
        }
    )
    writer.trace = [replace(p, purpose="discard", stack=[stacked(source)]), p]
    writer.index = 1
    writer.hand_cards.unoffered_madness.append("playerA")
    xmage_unasked.forced_answers(writer, p)
    assert export.body == [
        'setOptionalChoice(playerA, 1, PhaseStep.PRECOMBAT_MAIN, "Island");',
        "setChoice(playerA, false);",
    ]


def test_a_cast_offer_says_whose_card_it_takes_among_two_of_one_name() -> None:
    # Etali can offer each player's Portable Hole, and XMage offers them in no fixed order.
    def answer(owner: int | None) -> str:
        exporter = SimpleNamespace(
            at=lambda _: "1, PhaseStep.PRECOMBAT_MAIN",
            player=lambda seat: ("playerA", "playerB")[seat],
        )
        position = SimpleNamespace(cast_owner=owner)
        return xmage_optional.offered_card(
            cast(Any, exporter),
            "playerA",
            cast(Any, position),
            None,
            "Portable Hole",
        )

    asked = "setOptionalChoice(playerA, 1, PhaseStep.PRECOMBAT_MAIN, "
    assert answer(None) == asked + '"Portable Hole");'
    assert answer(1) == asked + '"owned\\tplayerB\\tPortable Hole");'


def test_a_morph_that_reveals_a_card_is_named_by_its_printed_cost() -> None:
    reveal = {"action": "Reveal", "of": "Chosen", "zone": "Hand", "count": 1}
    morph = {"bit": 0, "keyword": "Morph", "turn_up": {"parts": [reveal]}}
    cards = card_facts.Cards(
        {"Watcher": {"faces": [{"name": "Watcher", "casting": [morph]}]}},
        {"Watcher": "Flying\nMorph—Reveal a white card in your hand. (Reminder.)"},
    )
    assert (
        xmage_java.turn_face_up_rule(cards, "Watcher", "{2}{W}", morphed=True)
        == "Reveal a white card in your hand: Turn"
    )


def copy_order_export(first: str, *, renamed: bool = False) -> xmage_java.Export:
    """The export of a spell that copies Shock and Lightning Bolt, `first` before the other."""
    text = (Path(__file__).parent / "fixtures" / "copy-orders.json").read_text()
    if renamed:
        text = text.replace('"Shock"', '"Lightning Bolt"')
    [entry] = [e for e in json.loads(text) if f"copies {first} before" in e["name"]]
    names = card_facts.named_cards([entry])
    faces = xmage_java.Faces.load(card_store.STORE, names)
    [export] = xmage_export.export_all([entry], faces, set(names))
    return export


@pytest.mark.parametrize(
    ("first", "second"), [("Lightning Bolt", "Shock"), ("Shock", "Lightning Bolt")]
)
def test_xmage_targets_spells_in_the_order_their_copies_go_on_the_stack(
    first: str, second: str, monkeypatch: pytest.MonkeyPatch
) -> None:
    # XMage copies each target in the order they were chosen and never asks for another.
    monkeypatch.setattr(xmage_classes, "uses", lambda card, name: True)
    export = copy_order_export(first)
    assert export.unsupported is None, export.unsupported
    targets = [
        line
        for line in export.body
        if line.startswith("addTarget(") and "player" not in line.split(", ")[1]
    ]
    assert targets == [
        f'addTarget(playerA, "{first}");',
        f'addTarget(playerA, "{second}");',
    ]
    assert not any(
        line.startswith(f'setChoice(playerA, "{first}"') for line in export.body
    )


def test_xmage_refuses_a_copy_order_it_cannot_play(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(xmage_classes, "uses", lambda card, name: True)
    like = copy_order_export("Lightning Bolt", renamed=True).unsupported
    assert like is not None and "share a name" in like
    # A class that doesn't copy its targets one by one says nothing of its order.
    monkeypatch.setattr(xmage_classes, "uses", lambda card, name: False)
    other = copy_order_export("Lightning Bolt").unsupported
    assert other is not None and "doesn't take from targets" in other


@pytest.mark.parametrize(
    ("picks", "taken"),
    [
        (["Shock", "Bolt", "Pinger"], True),
        (["Bolt"], False),
        (["Shock", "Bolt", "Herald"], False),
    ],
)
def test_xmage_copies_all_of_a_players_spells_then_abilities_from_the_top(
    picks: list[str], taken: bool
) -> None:
    def item(name: str, *, spell: bool, controller: int = 0) -> card_facts.Json:
        return {"name": name, "spell": spell, "controller": controller}

    originals = [
        item("Growth", spell=True),
        item("Bolt", spell=True),
        item("Herald", spell=False),
        item("Pinger", spell=False),
        item("Shock", spell=True),
        item("Counterspell", spell=True, controller=1),
    ]
    copied = [item(name, spell=True) for name in ("Shock", "Bolt", "Growth")]
    trace = []
    for index in range(len(picks)):
        # The two asks of the spells come before the one of the abilities.
        copies = copied[:index] if index < 2 else copied
        trace.append(
            SimpleNamespace(
                purpose="copy-order",
                decider=0,
                stack=[*originals, *copies, item("Echo", spell=False)],
            )
        )
    exporter = SimpleNamespace(
        index=len(picks) - 1,
        trace=trace,
        actions=[{"pick": {"pick": "Card", "card": name}} for name in picks],
    )
    found = xmage_order.copied_from_the_top(
        cast(Any, exporter), picks[-1], cast(Any, trace[-1])
    )
    assert found is taken


def test_waterbend_picks_next_skips_assertions_before_x() -> None:
    exporter = SimpleNamespace(
        index=0,
        actions=[
            {"action": "Activate"},
            {"action": "Assert"},
            {"kind": "X"},
            {"kind": "ManaPayment"},
        ],
        trace=[
            position(purpose="priority"),
            position(purpose="x"),
            position(purpose="x"),
            position(purpose="waterbend"),
        ],
    )
    assert xmage_waterbend.picks_next(cast(Any, exporter))


def test_tapped_setup_permanent_uses_an_alias_for_tap_at_start() -> None:
    cards = card_facts.Cards(
        {"Tormod's Crypt": {"shape": "Single", "faces": [{"name": "Tormod's Crypt"}]}}
    )
    lines = xmage_java.battlefield_card(
        fixture_faces(),
        cards,
        "playerA",
        {"card": "Tormod's Crypt", "face": 0, "tapped": True, "counters": None},
        "PrecombatMain",
        1,
    )
    assert (
        'addCard(Zone.BATTLEFIELD, playerA, "Tormod\'s Crypt@vellum_tap_playerA_1", 1, false);'
        in lines
    )
    assert (
        'tapAtStart(playerA, PhaseStep.PRECOMBAT_MAIN, "vellum_tap_playerA_1");'
        in lines
    )

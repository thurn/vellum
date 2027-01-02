import json
import re
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import (
    card_store,
    forge,
    forge_card_bugs,
    forge_casting,
    forge_positions,
    mana_symbols,
    oracle_runner,
    oracle_summary,
    oracles,
    paths,
)
from vellum_tools.card_facts import Cards, ESCAPE, Unsupported
from vellum_tools.casting_facts import GIVEN_WARP, KEYED
from vellum_tools.payment_trace import paying_position, payment_position
from vellum_tools.forge_abilities import activate_step
from vellum_tools.forge_payment import (
    retargets_as_it_resolves,
    floating_mana,
    record_payment_pick,
    refuse_payment_choice,
    resolve_after_activation,
    resolve_after_cast,
    resolve_after_choice,
)
from vellum_tools.forge_sources import taps
from vellum_tools.xmage_tap_colors import reflected_tap

Json = dict[str, object]

# The machine's cache, read before `own_cache` gives each test an empty one: the Forge build
# is there.
MACHINE_CACHE: Path = paths.cache_root()

FIXTURE: Path = Path(__file__).parent / "fixtures" / "scenarios-forge.json"

Json = dict[str, object]


COMMANDER_FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "scenarios-forge-commander.json"
)


def commander_pod() -> Json:
    """The four-seat Commander scenario of `COMMANDER_FIXTURE`, exported for Forge."""
    scenarios, skipped = forge.export(
        json.loads(COMMANDER_FIXTURE.read_text()), card_store.STORE
    )
    assert skipped == []
    return scenarios[0]


def dumped() -> list[dict[str, object]]:
    """Three scenarios as `vellum_scenario dump` writes them."""
    return json.loads(FIXTURE.read_text())


def steps(scenario: Json) -> list[Json]:
    return cast(list[Json], scenario["steps"])


def exported() -> dict[str, Json]:
    scenarios, skipped = forge.export(dumped(), card_store.STORE)
    assert skipped == []
    return {str(s["card"]): s for s in scenarios}


def lines(state: object) -> dict[str, str]:
    return dict(line.split("=", 1) for line in str(state).splitlines())


def test_setup_is_a_game_state_with_loyalty_spelled_out() -> None:
    state = lines(exported()["Jace, Vryn's Prodigy"]["state"])
    assert state["turn"] == "1"
    assert state["activeplayer"] == "p0"
    assert state["activephase"] == "MAIN1"
    # Transformed, so its loyalty is Jace, Telepath Unbound's printed 5: GameState gives a
    # permanent only the counters it lists.
    assert (
        state["p0battlefield"]
        == "Jace, Vryn's Prodigy|NoETBTrigs|Transformed|Counters:LOYALTY=5"
    )
    assert state["p1battlefield"] == "Jace, Vryn's Prodigy|NoETBTrigs"
    # Zones are top first in both formats.
    assert state["p0library"] == "Island;Island"
    assert state["p0hand"] == ""


def test_linked_exile_distinguishes_permanents_and_plain_exile() -> None:
    entry = dumped()[0]
    setup = cast(Json, entry["setup"])
    players = cast(list[Json], setup["players"])
    players[0]["exile"] = ["Forest"]
    for player in players:
        permanent = cast(list[Json], player["battlefield"])[0]
        permanent["exiled_with"] = ["Forest"]
    [scenario], skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    state = lines(scenario["state"])
    assert (
        state["p0battlefield"]
        .split(";")[0]
        .endswith("|Id:1|Imprinting:2|RememberedCards:2")
    )
    assert (
        state["p1battlefield"]
        .split(";")[0]
        .endswith("|Id:3|Imprinting:4|RememberedCards:4")
    )
    assert state["p0exile"] == "Forest|Id:2|ExiledWith:1;Forest"
    assert state["p1exile"] == "Forest|Id:4|ExiledWith:3"


def test_dungeons_are_not_loaded_as_cards_in_the_forge_sideboard() -> None:
    entry = dumped()[0]
    setup = cast(Json, entry["setup"])
    players = cast(list[Json], setup["players"])
    players[0]["sideboard"] = ["Undercity", "Forest"]
    [scenario], skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    assert lines(scenario["state"])["p0sideboard"] == "Forest"


def test_a_game_for_ante_says_which_cards_start_in_the_ante_zone() -> None:
    entry = dumped()[0]
    setup = cast(Json, entry["setup"])
    setup["ante"] = True
    players = cast(list[Json], setup["players"])
    players[1]["ante"] = ["Forest"]
    players[1]["exile"] = ["Island"]
    entry["actions"] = [
        *cast(list[Json], entry["actions"]),
        {
            "action": "Assert",
            "assertion": {
                "assert": "Count",
                "player": 1,
                "zone": "Ante",
                "card": "Forest",
                "count": 1,
            },
        },
    ]
    entry.pop("trace", None)
    [scenario], skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    assert scenario["ante"] == [[], ["Forest"]]
    # GameState has no line for the ante zone, so the harness takes the card from exile.
    assert lines(scenario["state"])["p1exile"] == "Island;Forest"
    assert cast(Json, steps(scenario)[-1]["assertion"])["zone"] == "Ante"


def test_a_game_not_for_ante_says_nothing_of_it() -> None:
    assert not any("ante" in scenario for scenario in exported().values())


@pytest.mark.parametrize(
    ("kind", "oracle_kind"),
    [
        ("Burden", "BURDEN"),
        ("Flying", "Flying"),
        ("Lifelink", "Lifelink"),
        ("Menace", "Menace"),
        ("Deathtouch", "Deathtouch"),
        ("Oil", "OIL"),
        ("Spore", "SPORE"),
        ("MinusZeroMinusOne", "M0M1"),
    ],
)
def test_counter_assertion_is_exported(kind: str, oracle_kind: str) -> None:
    entry = dumped()[2]
    actions = cast(list[Json], entry["actions"])
    assertion = next(
        cast(Json, a["assertion"])
        for a in actions
        if cast(Json, a.get("assertion", {})).get("assert") == "Counters"
    )
    assertion.update(kind=kind, count=2)
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    assert any(
        cast(Json, s.get("assertion", {})).get("kind") == oracle_kind
        and cast(Json, s["assertion"])["count"] == 2
        for s in steps(scenarios[0])
    )


def test_the_trigger_of_a_players_speed_has_forges_name() -> None:
    entry = dumped()[2]
    entry["actions"] = [
        {
            "action": "Assert",
            "assertion": {
                "assert": "StackObject",
                "depth": 0,
                "name": "Speed",
                "spell": spell,
                "controller": 0,
            },
        }
        for spell in (False, True)
    ]
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    assert [
        cast(Json, s["assertion"])["name"]
        for s in steps(scenarios[0])
        if "assertion" in s
    ] == ["Start Your Engines!", "Speed"]


def test_spell_state_checkpoint_is_sent_to_the_harness() -> None:
    entry = dumped()[0]
    assertion = {
        "assert": "SpellState",
        "depth": 0,
        "state": {
            "colors": ["Blue"],
            "types": ["CREATURE"],
            "subtypes": ["Merfolk", "Rogue"],
            "all_creature_types": False,
            "mana_value": 2,
            "pt": [2, 1],
        },
    }
    actions = cast(list[Json], entry["actions"])
    after_x = next(
        i + 1 for i, action in enumerate(actions) if action.get("kind") == "X"
    )
    actions.insert(after_x, {"action": "Assert", "assertion": assertion})
    [scenario], skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    exported_steps = steps(scenario)
    check = exported_steps.index({"op": "assert", "assertion": assertion})
    cast_step = next(i for i, step in enumerate(exported_steps) if step["op"] == "cast")
    resolve_step = next(
        i for i, step in enumerate(exported_steps) if step["op"] == "resolve"
    )
    assert cast_step < check < resolve_step


def test_counter_setup_and_missing_counter_in_mixed_batch() -> None:
    supported = dumped()[2]
    supported["name"] = "supported-lifelink"
    perm = cast(
        list[Json],
        cast(list[Json], cast(Json, supported["setup"])["players"])[0]["battlefield"],
    )[0]
    perm["counters"] = {"kind": "Lifelink", "count": 2}
    for action in cast(list[Json], supported["actions"]):
        assertion = cast(Json | None, action.get("assertion"))
        if assertion is not None and assertion.get("assert") == "Counters":
            assertion.update(kind="Lifelink", count=2)

    missing_setup = dumped()[2]
    missing_setup["name"] = "missing-setup"
    bad_perm = cast(
        list[Json],
        cast(list[Json], cast(Json, missing_setup["setup"])["players"])[0][
            "battlefield"
        ],
    )[0]
    bad_perm["counters"] = {"kind": "Book", "count": 1}

    missing_assert = dumped()[2]
    missing_assert["name"] = "missing-assert"
    for action in cast(list[Json], missing_assert["actions"]):
        assertion = cast(Json | None, action.get("assertion"))
        if assertion is not None and assertion.get("assert") == "Counters":
            assertion.update(kind="Book", count=1)

    scenarios, skipped = forge.export(
        [supported, missing_setup, missing_assert], card_store.STORE
    )
    assert [s["name"] for s in scenarios] == ["supported-lifelink"]
    assert "Counters:Lifelink=2" in lines(scenarios[0]["state"])["p0battlefield"]
    assert [(s["name"], "Book" in str(s["reason"])) for s in skipped] == [
        ("missing-setup", True),
        ("missing-assert", True),
    ]


def test_starting_rad_counters_are_left_to_the_harness() -> None:
    entry = dumped()[2]
    player = cast(list[Json], cast(Json, entry["setup"])["players"])[1]
    player["counters"] = [
        {"kind": "Energy", "count": 3},
        {"kind": "Rad", "count": 2},
    ]
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    assert lines(scenarios[0]["state"])["p1counters"] == "ENERGY=3"
    assert scenarios[0]["rad"] == [0, 2]


def test_player_counters_are_set_up_and_asserted_for_the_correct_seat() -> None:
    entry = dumped()[2]
    player = cast(list[Json], cast(Json, entry["setup"])["players"])[1]
    player["counters"] = [
        {"kind": "Energy", "count": 3},
        {"kind": "Experience", "count": 2},
    ]
    actions = cast(list[Json], entry["actions"])
    action = next(
        a
        for a in actions
        if cast(Json, a.get("assertion", {})).get("assert") == "Counters"
    )
    action["assertion"] = {
        "assert": "PlayerCounters",
        "player": 1,
        "kind": "Energy",
        "count": 3,
    }
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    state = lines(scenarios[0]["state"])
    assert state["p1counters"] == "ENERGY=3,EXPERIENCE=2"
    assert "p0counters" not in state
    assert {
        "op": "assert",
        "assertion": {
            "assert": "PlayerCounters",
            "player": 1,
            "kind": "ENERGY",
            "count": 3,
        },
    } in steps(scenarios[0])


def test_steps_carry_forge_names() -> None:
    skydiver = steps(exported()["Thieving Skydiver"])
    assert skydiver[0] == {
        "op": "cast",
        "player": 0,
        "card": "Thieving Skydiver",
        "cost": "Kicker",
    }
    ops = [s["op"] for s in skydiver]
    assert ops == ["cast", "answer", "resolve", "assert", "assert", "advance", "assert"]
    assert skydiver[5] == {"op": "advance", "turn": 1, "phase": "END_OF_TURN"}
    # The decision assert, about Vellum's own decision surface, is left out and counted.
    assert exported()["Thieving Skydiver"]["unchecked"] == 1


@pytest.mark.parametrize("stop_early", [True, False])
def test_distinct_type_picks_are_separate_from_ordinary_card_picks(
    stop_early: bool,
) -> None:
    entry = dumped()[0]
    entry.pop("snapshot", None)
    picks = [
        {"pick": "Card", "card": "Gold Myr"},
        {"pick": "Card", "card": "Wetland Sambar"},
    ]
    if stop_early:
        picks.append({"pick": "Done"})
    limit = 3 if stop_early else 2
    entry["actions"] = [
        {"action": "Answer", "kind": "ChooseUpTo", "player": 0, "pick": pick}
        for pick in [{"pick": "Done"}, *picks]
    ]
    entry["trace"] = [
        {"purpose": "search", "flips": []},
        *[
            {"purpose": "take-by-type", "take_by_type_limit": limit, "flips": []}
            for _ in picks
        ],
    ]
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    ordinary, *by_type = steps(scenarios[0])
    assert ordinary["kind"] == "ChooseUpTo"
    assert "limit" not in ordinary
    assert by_type == [
        {
            "op": "answer",
            "kind": "TakeByType",
            "player": 0,
            "purpose": "take-by-type",
            "pick": pick,
            "limit": limit,
        }
        for pick in picks
    ]


def test_spell_resolved_after_its_target_before_a_scripted_resolve() -> None:
    """Vellum resolves a spell cast at a player who could only pass as soon as its target is
    chosen, so the next Resolve resolves what lay under it. Forge still holds the spell, so the
    harness resolves down to the stack Vellum had as the Resolve began."""
    entry = dumped()[0]
    entry["actions"] = [
        {
            "action": "Cast",
            "player": 1,
            "card": "Sink into Stupor",
            "face": 0,
            "costs": 0,
        },
        {
            "action": "Answer",
            "player": 1,
            "kind": "Target",
            "pick": {"pick": "Card", "card": "Ornithopter"},
        },
        {"action": "Resolve"},
    ]
    trigger = {"name": "Venerated Loxodon", "spell": False, "controller": 0}
    spell = {"name": "Sink into Stupor", "spell": True, "controller": 1}
    entry["trace"] = [
        {"kind": "Priority", "stack": [trigger], "flips": []},
        {"kind": "Target", "stack": [trigger, spell], "flips": []},
        {"kind": "Priority", "stack": [trigger], "flips": []},
        {"kind": "Priority", "stack": [], "flips": []},
    ]
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    replay = steps(scenarios[0])
    assert [action["op"] for action in replay] == ["cast", "answer", "resolve"]
    assert replay[2] == {"op": "resolve", "stack": 1}


def test_a_cast_records_the_stack_it_was_held_over() -> None:
    """Vellum resolves the first spell with no Resolve action where both players could only
    pass, so the second is cast on an empty stack and Forge must resolve the first before it.
    A player who cast the second while the first waited held priority instead."""
    entry = dumped()[0]
    cast_step = {
        "action": "Cast",
        "player": 0,
        "card": "Ornithopter",
        "face": 0,
        "costs": 0,
    }
    entry["actions"] = [cast_step, cast_step]
    spell = {"name": "Ornithopter", "spell": True, "controller": 0}
    trigger = {"name": "Badgermole Cub", "spell": False, "controller": 0}
    for stack, held in (([], None), ([spell], 1), ([trigger], 1)):
        entry["trace"] = [
            {"kind": "Priority", "stack": [], "flips": []},
            {"kind": "Priority", "stack": stack, "flips": []},
        ]
        scenarios, skipped = forge.export([entry], card_store.STORE)
        assert skipped == []
        first, second = steps(scenarios[0])
        assert "held" not in first
        assert second.get("held") == held
        # A spell Vellum resolved unasked can leave its trigger on the stack: the same size,
        # so the harness must know that the top is not the spell Forge still has there.
        assert second.get("held_ability", False) == (stack == [trigger])


def test_a_scenario_that_opens_with_a_resolve_names_its_opening_stack() -> None:
    """A GameState has no stack, so Forge's opening stack can only hold the triggers of
    loading it: the harness must find them there before it resolves."""
    entry = dumped()[0]
    entry["actions"] = [{"action": "Resolve"}]
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    assert scenarios[0]["opening_stack"] == 1


def test_a_melded_permanent_starts_on_its_melded_face() -> None:
    """Forge finds Brisela's name on Gisela's card, and placed Gisela herself."""
    fading: Json = {"shape": "Meld", "faces": [{"name": "Bruna, the Fading Light"}]}
    broken: Json = {
        "shape": "Meld",
        "faces": [
            {
                "name": "Gisela, the Broken Blade",
                "abilities": [
                    {"kind": "Triggered", "instructions": [{"kind": "Meld"}]}
                ],
            }
        ],
    }
    brisela: Json = {
        "shape": "Melded",
        "faces": [{"name": "Brisela, Voice of Nightmares"}],
    }
    described: Json = {
        "Brisela, Voice of Nightmares": brisela,
        "Bruna, the Fading Light": fading,
        "Gisela, the Broken Blade": broken,
    }
    melded = forge_casting.melded
    cards = Cards(described)
    assert melded(cards, "Brisela, Voice of Nightmares") == (
        "|Meld:Bruna^ the Fading Light"
    )
    assert melded(cards, "Gisela, the Broken Blade") == ""
    alone = Cards({"Brisela, Voice of Nightmares": brisela})
    with pytest.raises(Unsupported, match="starting melded"):
        melded(alone, "Brisela, Voice of Nightmares")


def test_activations_name_forge_abilities() -> None:
    first = steps(exported()["Jace, Vryn's Prodigy"])[0]
    assert first == {
        "op": "activate",
        "player": 0,
        "card": "Jace, Telepath Unbound",
        "ability": "+1:",
    }


def test_an_ability_vellum_resolved_as_it_was_activated_is_resolved() -> None:
    """Vellum gives no priority to a player with nothing left after sacrificing Potion of
    Healing, so the ability has resolved by the first assertion. Forge still holds it.
    """
    entry = dumped()[0]
    cost = {
        "mana": "{W}",
        "parts": [
            {"action": "Tap", "of": "This"},
            {"action": "Sacrifice", "of": "This"},
        ],
    }
    ability = {
        "index": "Own 0",
        "kind": "Activated",
        "cost": cost,
        "instructions": [{"kind": "GainLife", "player": "You", "count": 3}],
    }
    cast(Json, entry["cards"])["Potion of Healing"] = {
        "shape": "Single",
        "faces": [{"name": "Potion of Healing", "abilities": [ability]}],
    }
    entry["actions"] = [
        {
            "action": "Activate",
            "player": 0,
            "card": "Potion of Healing",
            "ability": {"Own": 0},
        },
        {
            "action": "Assert",
            "assertion": {"assert": "Life", "player": 0, "life": 23},
        },
    ]
    priority: Json = {"kind": "Priority", "stack": [], "flips": []}
    priority |= {"turn": 3, "step": "PrecombatMain"}
    entry["trace"] = [priority, priority]
    entry.pop("snapshot", None)
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    replay = steps(scenarios[0])
    assert [action["op"] for action in replay] == ["activate", "resolve", "assert"]
    assert replay[1] == {"op": "resolve", "stack": 1, "activation": True}


@pytest.mark.parametrize(
    ("activation", "after"),
    [
        ({"op": "activate", "mana": True}, {}),
        ({"op": "activate"}, {"stack": [{"name": "Potion of Healing"}]}),
        ({"op": "activate"}, {"kind": "Target"}),
        ({"op": "activate"}, {"step": "End"}),
    ],
)
def test_an_activation_forge_resolves_itself_gets_no_resolve(
    activation: Json, after: Json
) -> None:
    before: Json = {"kind": "Priority", "turn": 3, "step": "PrecombatMain", "stack": []}
    assert resolve_after_activation([activation], before, before | after) is None


def played_in_forge(
    scenario: Json, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> Json:
    """The Forge harness's result for one scenario, or a skip where Forge isn't built."""
    [result] = all_played_in_forge([scenario], tmp_path, monkeypatch)
    return result


def all_played_in_forge(
    played: list[Json], tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> list[Json]:
    """The harness's results for several scenarios, which start Forge only once."""
    monkeypatch.setenv("VELLUM_CACHE", str(MACHINE_CACHE))
    try:
        jar, java = oracles.forge_jar(), oracles.java_home()
    except oracles.StepFailed as error:
        pytest.skip(str(error))
        raise  # Unreachable: `skip` raises.
    scenarios = tmp_path / "scenarios.json"
    scenarios.write_text(json.dumps(played))
    return oracle_runner.run_forge_harness(
        java,
        jar,
        tmp_path / "harness",
        oracles.checkout(oracles.FORGE) / "forge-gui",
        scenarios,
        tmp_path / "results.json",
        tmp_path / "harness.log",
        tmp_path / "harness.jsa",
    )


def controls(player: int, card: str, **state: object) -> Json:
    """An assertion that `player` has one `card` on the battlefield."""
    return {
        "op": "assert",
        "assertion": {
            "assert": "Controls",
            "player": player,
            "card": card,
            "count": 1,
            **state,
        },
    }


def test_forge_leaves_the_colors_recorded_by_a_payment_plan(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    land = "Simic Growth Chamber"
    spell = "Glasses of Urza"
    remaining = [0, 0, 0, 0, 1, 0]
    checked = {"assert": "ManaPool", "player": 0, "amounts": remaining}
    opening: Json = {"life": 20, "graveyard": [], "exile": [], "library": ["Island"]}
    priority: Json = {
        "kind": "Priority",
        "turn": 3,
        "step": "PrecombatMain",
        "flips": [],
    }
    entry: Json = {
        "card": spell,
        "name": "Spend the blue mana and leave the green",
        "setup": {
            "seed": 1,
            "turn": 3,
            "active": 0,
            "step": "PrecombatMain",
            "players": [
                {
                    **opening,
                    "hand": [spell],
                    "battlefield": [
                        {"card": land, "tapped": False, "face": 0, "counters": None}
                    ],
                },
                {**opening, "hand": [], "battlefield": []},
            ],
        },
        "cards": {
            land: {
                "shape": "Single",
                "faces": [
                    {
                        "name": land,
                        "abilities": [
                            {
                                "kind": "Mana",
                                "cost": {"parts": [{"action": "Tap", "of": "This"}]},
                                "produces": {"colors": [], "amount": 0},
                            }
                        ],
                    }
                ],
            }
        },
        "actions": [
            {"action": "Cast", "player": 0, "card": spell, "face": 0, "costs": 0},
            {
                "action": "Answer",
                "player": 0,
                "kind": "PaymentPlan",
                "pick": {"pick": "Plan", "i": 1},
            },
            {"action": "Resolve"},
            {"action": "Assert", "assertion": checked},
        ],
        "trace": [
            priority,
            {**priority, "kind": "PaymentPlan", "purpose": "mana"},
            {
                **priority,
                "taps": [land],
                "mana": [
                    {"source": land, "color": color, "amount": 1, "restricted": False}
                    for color in ("Blue", "Green")
                ],
                "pools": [[0, remaining]],
            },
            priority,
        ],
    }
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    [scenario] = scenarios
    assert steps(scenario)[0]["keep_mana"] == remaining
    assert steps(scenario)[-1]["assertion"] == checked
    result = played_in_forge(scenario, tmp_path, monkeypatch)
    assert result["status"] == "pass", result


def test_forge_replays_choices_during_resolution(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    def cast_spell(card: str, *taps: str) -> Json:
        return {"op": "cast", "player": 0, "card": card, "taps": list(taps)}

    def answer(player: int, kind: str, purpose: str, pick: Json) -> Json:
        return {
            "op": "answer",
            "player": player,
            "kind": kind,
            "purpose": purpose,
            "pick": pick,
        }

    def check(kind: str, **fields: object) -> Json:
        return {"op": "assert", "assertion": {"assert": kind, **fields}}

    def count(who: int, zone: str, card: str, amount: int = 1) -> Json:
        return check("Count", player=who, zone=zone, card=card, count=amount)

    resolve: Json = {"op": "resolve"}
    cases: dict[str, tuple[str, list[Json]]] = {
        "a declined counter removal": (
            "p0hand=Medicine Runner\np0battlefield=Forest;Forest\np1battlefield=Island",
            [
                cast_spell("Medicine Runner", "Forest", "Forest"),
                resolve,
                answer(0, "Target", "target", {"pick": "Card", "card": "Island"}),
                resolve,
                answer(0, "YesNo", "may", {"pick": "No"}),
                controls(0, "Medicine Runner"),
            ],
        ),
        "a raised life bid": (
            "p0hand=Pain's Reward\np0battlefield=Swamp;Swamp;Swamp\n"
            "p1library=Island;Island;Island;Island",
            [
                cast_spell("Pain's Reward", "Swamp", "Swamp", "Swamp"),
                resolve,
                answer(0, "Mode", "bid-life", {"pick": "Number", "n": 1}),
                answer(1, "Mode", "bid-life", {"pick": "Number", "n": 3}),
                answer(0, "Mode", "bid-life", {"pick": "Number", "n": 3}),
                check("Life", player=1, life=17),
                count(1, "Hand", "Island", 4),
            ],
        ),
        "sacrificing a land then declining the copy": (
            "p0hand=Chain of Vapor\np0battlefield=Island\np1battlefield=Grizzly Bears;Forest",
            [
                cast_spell("Chain of Vapor", "Island"),
                answer(
                    0, "Target", "target", {"pick": "Card", "card": "Grizzly Bears"}
                ),
                resolve,
                answer(
                    1, "ChooseUpTo", "may-sacrifice", {"pick": "Card", "card": "Forest"}
                ),
                answer(1, "YesNo", "may", {"pick": "No"}),
                count(1, "Hand", "Grizzly Bears"),
                count(1, "Graveyard", "Forest"),
            ],
        ),
        "an untap choice from an end step sacrifice": (
            "p0battlefield=Impetuous Devils;Hellrider|Tapped;Vexing Devil\n"
            "p1battlefield=Faces of the Past",
            [
                {
                    **answer(1, "Mode", "one-of", {"pick": "Number", "n": 1}),
                    "turn": 3,
                    "phase": "END_OF_TURN",
                },
                check("Tapped", player=0, card="Hellrider", count=0),
            ],
        ),
    }
    opening: str = "turn=3\nactiveplayer=p0\nactivephase=MAIN1\np0life=20\np1life=20"

    def scenario(name: str, state: str, script: list[Json]) -> Json:
        return {
            "card": "Island",
            "name": name,
            "seed": 0,
            "state": f"{opening}\n{state}",
            "steps": script,
        }

    scenarios = [scenario(name, *case) for name, case in cases.items()]
    results = all_played_in_forge(scenarios, tmp_path, monkeypatch)
    assert {r["name"]: r["failures"] for r in results} == {name: [] for name in cases}
    assert {r["status"] for r in results} == {"pass"}


def test_forge_replays_recorded_taps_and_entry_choices(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Each scenario once failed in Forge because the harness spent other mana than the trace
    records, or gave an answer to a question that was not the one it answered."""

    def cast_with(card: str, *tapped: object) -> Json:
        return {"op": "cast", "player": 0, "card": card, "taps": list(tapped)}

    def pool(amounts: list[int]) -> Json:
        return {
            "op": "assert",
            "assertion": {"assert": "ManaPool", "player": 0, "amounts": amounts},
        }

    def tap(card: str, color: str, **more: object) -> Json:
        return {"card": card, "color": color, "restricted": False, **more}

    def target_card(card: str) -> Json:
        return {
            "op": "answer",
            "player": 0,
            "kind": "Target",
            "purpose": "target",
            "pick": {"pick": "Card", "card": card},
        }

    def count_in(zone: str, card: str, count: int = 1) -> Json:
        return {
            "op": "assert",
            "assertion": {
                "assert": "Count",
                "player": 0,
                "zone": zone,
                "card": card,
                "count": count,
            },
        }

    def exiled_pile(player: int, number: int) -> Json:
        return {
            "op": "answer",
            "player": player,
            "kind": "Mode",
            "purpose": "exiled-piles",
            "pick": {"pick": "Number", "n": number},
        }

    exile_part = {"action": "Exile", "of": "Chosen", "zone": "Hand", "count": 1}
    shoal = {
        "faces": [
            {
                "name": "Nourishing Shoal",
                "casting": [
                    {
                        "bit": 0,
                        "keyword": "Alternative",
                        "alternative": True,
                        "cost": {"parts": [exile_part]},
                    }
                ],
            }
        ]
    }
    shoal_cast = forge.step(
        {
            "action": "Cast",
            "player": 0,
            "card": "Nourishing Shoal",
            "face": 0,
            "costs": 1,
        },
        Cards({"Nourishing Shoal": shoal}, {}),
    )
    assert shoal_cast is not None
    assert record_payment_pick(
        shoal_cast,
        {
            "action": "Answer",
            "player": 0,
            "pick": {"pick": "Card", "card": "Arbalest Engineers"},
        },
        "exile-cost",
    )
    graveyard_exile = {
        "faces": [
            {
                "name": "Analyze the Pollen",
                "casting": [
                    {
                        "bit": 0,
                        "keyword": "Additional",
                        "cost": {
                            "parts": [
                                {
                                    "action": "Exile",
                                    "of": "Chosen",
                                    "zone": "Graveyard",
                                    "total_mana_value": 8,
                                }
                            ]
                        },
                    }
                ],
            }
        ]
    }
    pollen_cast = forge.step(
        {
            "action": "Cast",
            "player": 0,
            "card": "Analyze the Pollen",
            "face": 0,
            "costs": 1,
        },
        Cards({"Analyze the Pollen": graveyard_exile}, {}),
    )
    assert pollen_cast is not None
    assert "exile-cost" not in pollen_cast

    discard: Json = {
        "op": "answer",
        "player": 0,
        "kind": "ChooseObject",
        "purpose": "discard",
        "pick": {"pick": "Card", "card": "Island"},
    }
    forge_positions.place(discard, {"kind": "ChooseObject", "turn": 3, "step": "End"})

    portal = {"zone": "Battlefield", "player": 0, "name": "Thran Portal", "index": 0}
    cases: dict[str, tuple[str, list[Json]]] = {
        "a filter doubles its mana under Heartbeat of Spring": (
            "p0hand=Viashino Pyromancer\np1battlefield=Heartbeat of Spring\n"
            "p0battlefield=Twisted Landscape;Cave of Temptation;Lindblum, Industrial Regency|NoETBTrigs",
            [
                cast_with(
                    "Viashino Pyromancer",
                    tap("Twisted Landscape", "C"),
                    {
                        "card": "Cave of Temptation",
                        "ability": "{1}, {T}: Add one mana of any color",
                        "colors": "R R",
                        "spent": [0, 0, 0, 0, 0, 1],
                    },
                ),
                {
                    "op": "assert",
                    "assertion": {
                        "assert": "Tapped",
                        "player": 0,
                        "card": "Lindblum, Industrial Regency",
                        "count": 0,
                    },
                },
            ],
        ),
        "a filter makes two chosen colors of restricted mana": (
            "p0hand=Fblthp, Lost on the Range\np0battlefield=Island;Plains;Great Hall of the Citadel",
            [
                cast_with(
                    "Fblthp, Lost on the Range",
                    tap("Island", "U"),
                    tap("Plains", "W"),
                    {
                        "card": "Great Hall of the Citadel",
                        "ability": "{1}, {T}: Add two mana in any combination of colors",
                        "colors": "W U",
                        "spent": [1, 0, 0, 0, 0, 0],
                    },
                ),
                {"op": "resolve"},
                controls(0, "Fblthp, Lost on the Range"),
            ],
        ),
        "a player casts a creature and accepts its drawback": (
            "p0hand=Crypt Champion\np0battlefield=Swamp;Wastes;Wastes;Wastes",
            [
                cast_with("Crypt Champion", "Swamp", "Wastes", "Wastes", "Wastes"),
                count_in("Stack", "Crypt Champion"),
                {"op": "resolve"},
            ],
        ),
        "a player pays life for a nonlethal spell": (
            "p0hand=Gut Shot",
            [
                {"op": "cast", "player": 0, "card": "Gut Shot"},
                {
                    "op": "answer",
                    "player": 0,
                    "kind": "Target",
                    "purpose": "target",
                    "pick": {"pick": "Player", "player": 0},
                },
                {"op": "resolve"},
                {
                    "op": "assert",
                    "assertion": {"assert": "Life", "player": 0, "life": 17},
                },
            ],
        ),
        "the mana color depends on whether a land was played": (
            "p0hand=Yavimaya, Cradle of Growth;Diregraf Ghoul\n"
            "p0battlefield=River of Tears",
            [
                {"op": "play_land", "player": 0, "card": "Yavimaya, Cradle of Growth"},
                cast_with("Diregraf Ghoul", tap("River of Tears", "B")),
                {"op": "resolve"},
                controls(0, "Diregraf Ghoul"),
                pool([0, 0, 0, 0, 0, 0]),
            ],
        ),
        # Burn Together is red, so White Knight's protection from black does not stop the target.
        "an Adventure chooses targets using its spell color": (
            "p0hand=Callous Sell-Sword\np0battlefield=Callous Sell-Sword;Mountain\n"
            "p1battlefield=Silver Knight;White Knight",
            [
                cast_with("Callous Sell-Sword", "Mountain")
                | {"spell": "Burn Together"},
                target_card("Callous Sell-Sword"),
                target_card("White Knight"),
                {"op": "resolve"},
                controls(1, "White Knight"),
            ],
        ),
        # The answer about the land type was once taken as which of the land's two entering
        # effects (CR 616.1e) applies first, and the AI named the type of the library's Islands.
        "a land that enters tapped and chooses a type": (
            "p0hand=Thran Portal\np0library=Island;Island;Island",
            [
                {"op": "play_land", "player": 0, "card": "Thran Portal"},
                {
                    "op": "answer",
                    "player": 0,
                    "kind": "ChooseObject",
                    "purpose": "basic-land-type",
                    "pick": {"pick": "Named", "name": "Mountain"},
                },
                {
                    "op": "assert",
                    "assertion": {
                        "assert": "PermanentState",
                        "object": portal,
                        "state": {
                            "colors": [],
                            "types": ["LAND"],
                            "subtypes": ["Gate", "Mountain"],
                            "all_creature_types": False,
                            "keywords": [],
                            "damage": 0,
                            "attached_to": None,
                            "pt": None,
                        },
                    },
                },
            ],
        ),
        "declining to tap or untap as an ability resolves": (
            "p0battlefield=Puppeteer;Island;Runeclaw Bear",
            [
                {
                    "op": "activate",
                    "player": 0,
                    "card": "Puppeteer",
                    "ability": "You may tap",
                    "taps": ["Island"],
                },
                target_card("Runeclaw Bear"),
                {"op": "resolve"},
                {
                    "op": "answer",
                    "player": 0,
                    "kind": "YesNo",
                    "purpose": "may",
                    "pick": {"pick": "No"},
                },
                {
                    "op": "assert",
                    "assertion": {
                        "assert": "Tapped",
                        "player": 0,
                        "card": "Runeclaw Bear",
                        "count": 0,
                    },
                },
            ],
        ),
        # The {C} that pays for Mossfire Valley is Turtle Lair's, so the Bastion's snow {C} is
        # left for {S} (CR 107.4h).
        "snow mana kept for a snow cost": (
            "p0battlefield=Mossfire Valley;Frostwalk Bastion;Turtle Lair",
            [
                {
                    "op": "activate",
                    "player": 0,
                    "card": "Frostwalk Bastion",
                    "ability": "Until end of",
                    "taps": [
                        tap("Frostwalk Bastion", "C"),
                        tap("Turtle Lair", "C", units=1),
                        {
                            "card": "Mossfire Valley",
                            "ability": "{1}, {T}: Add {R}{G}",
                            "colors": "R G",
                            "spent": [0, 0, 0, 0, 0, 1],
                        },
                    ],
                },
                {"op": "resolve"},
            ],
        ),
        "a land sacrificed for two mana that a grant could make": (
            "p0hand=Runeclaw Bear\np0battlefield=Havenwood Battleground",
            [
                cast_with("Runeclaw Bear", tap("Havenwood Battleground", "G", units=2)),
                {"op": "resolve"},
                {
                    "op": "assert",
                    "assertion": {
                        "assert": "Count",
                        "player": 0,
                        "zone": "Graveyard",
                        "card": "Havenwood Battleground",
                        "count": 1,
                    },
                },
            ],
        ),
        "white mana pays a hybrid filter after sacrificing a land": (
            "p0hand=Trumpet Blast\np0battlefield=Ruins of Trokair;Rugged Prairie",
            [
                cast_with(
                    "Trumpet Blast",
                    tap("Ruins of Trokair", "W", amount=2, sacrifice=True),
                    {
                        "card": "Rugged Prairie",
                        "ability": "{R/W}, {T}: Add {R}{R}, {R}{W}, or {W}{W}",
                        "colors": "W R",
                        "spent": [1, 0, 0, 0, 0, 0],
                    },
                ),
                {"op": "resolve"},
                count_in("Graveyard", "Trumpet Blast"),
                pool([0, 0, 0, 0, 0, 0]),
            ],
        ),
        "a card exiled from hand sets the value of X": (
            "p0hand=Nourishing Shoal;Arbalest Engineers",
            [
                shoal_cast,
                {"op": "resolve"},
                count_in("Exile", "Arbalest Engineers"),
                {
                    "op": "assert",
                    "assertion": {"assert": "Life", "player": 0, "life": 23},
                },
            ],
        ),
        "an opponent chooses the second pile after the caster reveals the first": (
            "p0hand=Hostile Negotiations\np0battlefield=Swamp;Swamp;Swamp;Swamp\n"
            "p0library=Forest;Forest;Forest;Plains;Plains;Plains",
            [
                cast_with("Hostile Negotiations", "Swamp", "Swamp", "Swamp", "Swamp"),
                {"op": "resolve"},
                exiled_pile(0, 0),
                exiled_pile(1, 0),
                count_in("Hand", "Plains", 3),
                count_in("Graveyard", "Forest", 3),
            ],
        ),
        "a draw and discard trigger at the end step": (
            "p0battlefield=Canyon Crab\np0hand=Forest\np0library=Island;Plains\n"
            "p1library=Island;Plains",
            [
                {"op": "advance", "turn": 3, "phase": "COMBAT_BEGIN"},
                discard,
                {"op": "advance", "turn": 4, "phase": "MAIN1", "stack": 0},
                count_in("Graveyard", "Island"),
                count_in("Hand", "Forest"),
            ],
        ),
        # Left to choose, the AI names white, the color of its greatest devotion.
        "a color chosen as a priced mana ability resolves": (
            "p0hand=Llanowar Elves\n"
            "p0battlefield=Nykthos, Shrine to Nyx;Wastes;Wastes;"
            "White Knight;Runeclaw Bear",
            [
                cast_with(
                    "Llanowar Elves",
                    "Wastes",
                    "Wastes",
                    {
                        "card": "Nykthos, Shrine to Nyx",
                        "ability": "{2}, {T}: Choose a color",
                        "colors": "G",
                        "spent": [0, 0, 0, 0, 0, 2],
                    },
                ),
                {"op": "resolve"},
                controls(0, "Llanowar Elves"),
                pool([0, 0, 0, 0, 0, 0]),
            ],
        ),
        "one mana of each color among permanents": (
            "p0hand=Selesnya Guildmage\np0battlefield=Bloom Tender;White Knight",
            [
                cast_with(
                    "Selesnya Guildmage",
                    {
                        "card": "Bloom Tender",
                        "ability": "{T}: For each color among",
                        "colors": "W G",
                    },
                ),
                {"op": "resolve"},
                controls(0, "Selesnya Guildmage"),
                pool([0, 0, 0, 0, 0, 0]),
            ],
        ),
    }
    opening: str = "turn=3\nactiveplayer=p0\nactivephase=MAIN1\np0life=20\np1life=20"

    def scenario(name: str, state: str, played: list[Json]) -> Json:
        return {
            "card": "Island",
            "name": name,
            "seed": 0,
            "state": f"{opening}\nremovesummoningsickness=true\n{state}",
            "steps": played,
        }

    scenarios = [scenario(name, *case) for name, case in cases.items()]
    results = all_played_in_forge(scenarios, tmp_path, monkeypatch)
    assert {r["name"]: r["failures"] for r in results} == {name: [] for name in cases}
    assert {r["status"] for r in results} == {"pass"}


def test_a_card_the_forge_build_lacks_makes_the_scenario_unsupported(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A card newer than the pinned Forge has no script, so GameState leaves it out of the
    opening. That is nothing for Forge to disagree with."""
    scenario: Json = {
        "card": "A Card Forge Lacks",
        "name": "cast from hand",
        "seed": 0,
        "state": "turn=3\nactiveplayer=p0\nactivephase=MAIN1\np0hand=A Card Forge Lacks",
        "steps": [],
    }
    result = played_in_forge(scenario, tmp_path, monkeypatch)
    assert result["status"] == "unsupported"
    assert (
        result["reason"] == "the Forge build has no card script for A Card Forge Lacks"
    )


@pytest.mark.parametrize(
    ("state", "steps"),
    [
        # CR 514.1: the discard comes in cleanup, several priorities after the script
        # reaches it.
        (
            "activeplayer=p0\nactivephase=MAIN1\n"
            "p0hand=Island;Island;Island;Island;Island;Island;Island;Island",
            [
                {
                    "op": "answer",
                    "player": 0,
                    "kind": "ChooseObject",
                    "purpose": "cleanup",
                    "pick": {"pick": "Card", "card": "Island"},
                },
                {
                    "op": "assert",
                    "assertion": {
                        "assert": "Count",
                        "player": 0,
                        "zone": "Graveyard",
                        "card": "Island",
                        "count": 1,
                    },
                },
            ],
        ),
        # "You may discard a card" as combat begins comes after the main phase's priority.
        (
            "activeplayer=p0\nactivephase=MAIN1\np0battlefield=Furyblade Vampire\n"
            "p0hand=Island\np0library=Island\np1library=Island",
            [
                {
                    "op": "answer",
                    "player": 0,
                    "kind": "YesNo",
                    "purpose": "discard",
                    "pick": {"pick": "No"},
                },
                {
                    "op": "assert",
                    "assertion": {
                        "assert": "Count",
                        "player": 0,
                        "zone": "Hand",
                        "card": "Island",
                        "count": 1,
                    },
                },
            ],
        ),
        # CR 702.62a: the offer comes in the owner's next upkeep.
        (
            "activeplayer=p1\nactivephase=MAIN1\np0library=Island;Island\n"
            "p0exile=Durkwood Baloth|Counters:TIME=1",
            [
                {
                    "op": "answer",
                    "player": 0,
                    "kind": "CastOffer",
                    "purpose": "cast-offer",
                    "pick": {
                        "pick": "Cast",
                        "card": "Durkwood Baloth",
                        "face": 0,
                        "costs": 0,
                    },
                },
                {"op": "resolve"},
                {
                    "op": "assert",
                    "assertion": {
                        "assert": "Controls",
                        "player": 0,
                        "card": "Durkwood Baloth",
                        "count": 1,
                    },
                },
            ],
        ),
    ],
)
def test_forge_passes_until_it_asks_the_choice_vellum_answered_next(
    state: str,
    steps: list[Json],
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    scenario: Json = {
        "card": "Island",
        "name": "a later choice",
        "seed": 0,
        "state": f"turn=3\np0life=20\np1life=20\n{state}",
        "steps": steps,
    }
    result = played_in_forge(scenario, tmp_path, monkeypatch)
    assert result["status"] == "pass", result


@pytest.mark.parametrize(
    ("card", "state", "opening_stack", "zone"),
    [
        # CR 704.5m: the Aura goes to the graveyard, and its trigger returns it.
        ("Aspect of Mongoose", "Aspect of Mongoose", 1, "Hand"),
        # A disturbed Aura is exiled instead of going to the graveyard.
        ("Binding Geist", "Binding Geist|Transformed", 0, "Exile"),
    ],
)
def test_an_unattached_aura_in_a_setup_leaves_as_its_abilities_say(
    card: str,
    state: str,
    opening_stack: int,
    zone: str,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    count: Json = {
        "assert": "Count",
        "player": 0,
        "zone": zone,
        "card": card,
        "count": 1,
    }
    scenario: Json = {
        "card": card,
        "name": "unattached",
        "seed": 0,
        "state": "turn=3\nactiveplayer=p0\nactivephase=MAIN1\np0life=20\n"
        f"p0battlefield={state}\np1life=20",
        "opening_stack": opening_stack,
        "steps": [{"op": "resolve"}] * opening_stack
        + [{"op": "assert", "assertion": count}],
    }
    result = played_in_forge(scenario, tmp_path, monkeypatch)
    assert result["status"] == "pass", result


def test_coin_flips_come_from_the_trace() -> None:
    crypt = exported()["Mana Crypt"]
    assert crypt["flips"] == [{"player": 0, "won": False}]
    assert steps(crypt)[2] == {
        "op": "assert",
        "assertion": {"assert": "Life", "player": 0, "life": 17},
    }


def test_die_rolls_come_from_the_trace() -> None:
    entries = dumped()
    crypt = next(e for e in entries if e["card"] == "Mana Crypt")
    trace = cast(list[Json], crypt["trace"])
    roll = {"player": 0, "sides": 20, "result": 15}
    trace[-1]["rolls"] = [roll]
    scenarios, _ = forge.export(entries, card_store.STORE)
    rolls = {str(s["card"]): s.get("rolls") for s in scenarios}
    assert rolls["Mana Crypt"] == [roll]


def test_without_a_trace_flips_are_unknown() -> None:
    entries = [{k: v for k, v in e.items() if k != "trace"} for e in dumped()]
    scenarios, _ = forge.export(entries, card_store.STORE)
    assert all("flips" not in s and "rolls" not in s for s in scenarios)


def test_forge_advances_to_the_snapshot_after_a_silent_turn_change() -> None:
    entry = next(e for e in dumped() if e["card"] == "Thieving Skydiver")
    assertion = {
        "assert": "Count",
        "player": 1,
        "zone": "Hand",
        "card": None,
        "count": 1,
    }
    entry["actions"] = [
        {"action": "Resolve"},
        {"action": "Assert", "assertion": assertion},
    ]
    entry["snapshot"] = 1
    entry["trace"] = [
        {"kind": "Priority", "turn": turn, "step": "PrecombatMain", "flips": []}
        for turn in (1, 2)
    ]
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    assert steps(scenarios[0]) == [
        {"op": "resolve"},
        {"op": "advance", "turn": 2, "phase": "MAIN1", "stack": 0},
        {"op": "assert", "assertion": assertion},
    ]


def test_forge_stops_for_snapshot_assertions_after_a_land_play() -> None:
    entry = next(e for e in dumped() if e["card"] == "Thieving Skydiver")
    assertion = {"assert": "Controls", "player": 0, "card": "Island", "count": 1}
    check_land = {"action": "Assert", "assertion": assertion}
    entry["actions"] = [
        {"action": "PlayLand", "player": 0, "card": "Island"},
        check_land,
        check_land,
    ]
    entry["snapshot"] = 2
    priority = {
        "turn": 1,
        "step": "PrecombatMain",
        "kind": "Priority",
        "active": 0,
        "decider": 0,
        "stack": [],
        "flips": [],
    }
    entry["trace"] = [priority, priority, priority]

    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    assert steps(scenarios[0]) == [
        {
            "op": "play_land",
            "player": 0,
            "card": "Island",
            "turn": 1,
            "phase": "MAIN1",
            "empty_stack": True,
        },
        {"op": "advance", "turn": 1, "phase": "MAIN1", "stack": 0, "decider": 0},
        {"op": "assert", "assertion": assertion},
        {"op": "assert", "assertion": assertion},
    ]


@pytest.mark.parametrize("remaining", [[], [{"name": "Counterspell"}]])
def test_forge_stops_at_the_recorded_stack_depth_after_a_resolution_choice(
    remaining: list[Json],
) -> None:
    phase: Json = {"turn": 3, "step": "PrecombatMain"}
    actions: list[Json] = [{"action": "Answer"}, {"action": "Assert"}]
    trace: list[Json] = [
        {
            **phase,
            "kind": "ChooseUpTo",
            "stack": [*remaining, {"name": "Flooded Strand"}],
        },
        {**phase, "kind": "Priority", "stack": remaining},
    ]
    assert forge.advance_to_snapshot(actions, trace, 1) == (
        1,
        {"op": "advance", "turn": 3, "phase": "MAIN1", "stack": len(remaining)},
    )


@pytest.mark.parametrize(
    ("purpose", "resolves"),
    [
        ("mode", {"op": "resolve", "stack": 1}),
        ("choose-pile", None),
        ("choose-revealed-pile", None),
        ("sector", None),
        ("search-zone", None),
        ("bid-life", None),
    ],
)
def test_choosing_as_an_ability_resolves_leaves_nothing_for_forge_to_resolve(
    purpose: str, resolves: Json | None
) -> None:
    """A mode chosen as a spell is cast leaves it on Forge's stack. A pile, or the zones
    to search, are chosen as the ability resolves, by a prompt of the same kind."""
    phase: Json = {"turn": 3, "step": "PrecombatMain"}
    before: Json = {
        **phase,
        "kind": "Mode",
        "purpose": purpose,
        "stack": [{"name": "Curator of Destinies"}],
    }
    after: Json = {**phase, "kind": "Priority", "stack": []}
    assert resolve_after_choice(before, after) == resolves


@pytest.mark.parametrize(("purpose", "stops"), [("search", True), ("may", False)])
def test_forge_checks_a_paid_cost_before_the_search_a_scenario_ends_in(
    purpose: str, stops: bool
) -> None:
    # Forge passed the activation's priority and checked the asserts two turns later.
    phase: Json = {"turn": 2, "step": "PrecombatMain", "decider": 1}
    actions: list[Json] = [
        {"action": "Activate"},
        {"action": "Answer"},
        {"action": "Assert"},
        {"action": "Assert"},
    ]
    asked: Json = {**phase, "kind": "ChooseUpTo", "purpose": purpose, "stack": [{}]}
    trace: list[Json] = [
        {**phase, "kind": "Priority"},
        {**phase, "kind": "ChooseObject", "stack": [{}]},
        asked,
        asked,
    ]
    step = {"op": "advance", "turn": 2, "phase": "MAIN1", "stack": 1, "decider": 1}
    assert forge.advance_to_snapshot(actions, trace, 3) == (
        (2, step) if stops else None
    )


def test_forge_does_not_replay_evidence_collected_for_an_activation() -> None:
    evidence = {**chosen("Exile", "Graveyard"), "total_mana_value": 3}
    cards = chosen_cost_cards((evidence, "Collect evidence 3: Draw a card."))
    with pytest.raises(Unsupported, match="collects evidence"):
        forge.ability_selector(cards, "Made-Up Altar", "Own", 0)


def test_forge_waits_for_resolution_before_explicit_snapshot_assertions() -> None:
    entry = next(e for e in dumped() if e["card"] == "Jace, Vryn's Prodigy")
    activation = cast(list[Json], entry["actions"])[0]
    target_count = {
        "action": "Answer",
        "kind": "TargetCount",
        "player": 0,
        "pick": {"pick": "Number", "n": 1},
    }
    target = {
        "action": "Answer",
        "kind": "Target",
        "player": 0,
        "pick": {"pick": "Card", "card": "Ornithopter"},
        "purpose": "target",
    }
    life = {"assert": "Life", "player": 0, "life": 20}
    assert_life = {"action": "Assert", "assertion": life}
    phase = {"turn": 1, "step": "PrecombatMain", "flips": []}
    priority = {**phase, "kind": "Priority", "stack": []}
    entry["actions"] = [activation, target_count, assert_life, assert_life]
    entry["trace"] = [
        priority,
        {**phase, "kind": "TargetCount", "stack": [{"name": "Jace, Telepath Unbound"}]},
        {**priority, "forced": [target]},
        priority,
    ]
    entry["snapshot"] = 3

    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    replay = steps(scenarios[0])
    assert replay[0]["op"] == "activate"
    assert [step.get("kind") for step in replay[1:3]] == ["TargetCount", "Target"]
    assert replay[3] == {"op": "advance", "turn": 1, "phase": "MAIN1", "stack": 0}
    assert [step["op"] for step in replay[4:]] == ["assert", "assert"]


@pytest.mark.parametrize("stack", [[], [{"name": "Dark Depths"}]])
def test_priority_action_records_whether_the_stack_should_be_empty(
    stack: list[Json],
) -> None:
    entry = dumped()[0]
    entry["trace"] = [{"kind": "Priority", "stack": stack, "flips": [], "forced": []}]
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    assert steps(scenarios[0])[0].get("empty_stack", False) == (not stack)


def test_a_step_says_which_priority_vellum_took_it_at() -> None:
    main: Json = {
        "kind": "Priority",
        "turn": 3,
        "step": "PrecombatMain",
        "active": 0,
        "stack": [{"name": "New Benalia"}],
    }
    # The other player held priority, with a filter land that Forge counts no mana from.
    resolve: Json = {"op": "resolve"}
    forge_positions.place(resolve, {**main, "decider": 1})
    assert resolve == {"op": "resolve", "decider": 1}
    own: Json = {"op": "resolve"}
    forge_positions.place(own, {**main, "decider": 0})
    assert own == {"op": "resolve"}
    # Forge skips the priority of a damage step in which no damage is dealt.
    passed: Json = {"op": "answer", "kind": "Priority"}
    forge_positions.place(passed, {**main, "decider": 0, "step": "CombatDamage"})
    assert passed["phase"] == "COMBAT_DAMAGE"


@pytest.mark.parametrize(
    ("opening", "expected"),
    [
        ({"purpose": "priority", "stack": [{"name": "Arcbound Bruiser"}]}, 1),
        ({"purpose": "trigger-order", "stack": []}, 1),
        ({"purpose": "attack", "stack": []}, None),
    ],
)
def test_choices_for_setup_triggers_are_marked(
    opening: Json, expected: int | None
) -> None:
    choice: Json = {"op": "answer", "kind": "Target"}
    passed: Json = {"op": "answer", "kind": "Priority"}
    script = [choice, choice, passed, choice]
    assert forge_positions.last_setup_choice(script, opening) == expected


def paid_cast(taps: list[str], mana: list[Json], forced: list[Json]) -> list[Json]:
    priority: Json = {"kind": "Priority", "stack": []}
    return [priority, {**priority, "taps": taps, "mana": mana, "forced": forced}]


def test_a_payment_the_export_does_not_replay_is_named() -> None:
    cast_spell: Json = {"action": "Cast", "player": 0, "card": "Tor Wauki"}
    made: Json = {"source": "Barrels of Blasting Jelly", "color": "Red", "amount": 1}
    trace = paid_cast(["Swamp"], [made], [])
    actions: list[Json] = [cast_spell, {"action": "Resolve"}]
    doubt = forge_positions.payment_doubt(cast_spell, actions, trace, 0, ["Swamp"])
    assert doubt == "a payment with Barrels of Blasting Jelly"
    trace = paid_cast(["Swamp"], [{**made, "source": "Swamp"}], [])
    assert (
        forge_positions.payment_doubt(cast_spell, actions, trace, 0, ["Swamp"]) is None
    )


def test_mana_from_sacrificing_the_target_is_unsupported() -> None:
    cast_spell: Json = {"action": "Cast", "player": 0, "card": "Earth Rift"}
    dig = "Archaeological Dig"
    target: Json = {"purpose": "target", "pick": {"pick": "Card", "card": dig}}
    trace = paid_cast([dig], [{"source": dig, "color": "Red", "amount": 1}], [target])
    tap: Json = {"card": dig, "color": "R", "sacrifice": True}
    with pytest.raises(Unsupported, match="sacrificing the target"):
        forge_positions.payment_doubt(
            cast_spell, [cast_spell, {"action": "Resolve"}], trace, 0, [tap]
        )


@pytest.mark.parametrize(
    ("pick", "answers"),
    [
        ({"pick": "Done"}, [("may", {"pick": "No"})]),
        (
            {"pick": "Number", "n": 1},
            [("may", {"pick": "Yes"}), ("one-of", {"pick": "Number", "n": 1})],
        ),
    ],
)
def test_optional_branch_replays_the_decision_to_act(
    pick: Json, answers: list[tuple[str, Json]]
) -> None:
    entry = dumped()[0]
    entry["actions"] = [{"action": "Answer", "player": 0, "kind": "Mode", "pick": pick}]
    entry["trace"] = [
        {
            "kind": "Mode",
            "purpose": "one-of",
            "turn": 3,
            "step": "End",
            "offer": {"count": 2, "optional": True},
            "forced": [],
            "flips": [],
        }
    ]
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    assert [(s["purpose"], s["pick"]) for s in steps(scenarios[0])] == answers
    assert all(
        (s["turn"], s["phase"]) == (3, "END_OF_TURN") for s in steps(scenarios[0])
    )


def test_unless_payment_replays_the_source_used_before_the_next_spell() -> None:
    entry = dumped()[0]
    entry["actions"] = [
        {"action": "Answer", "player": 0, "kind": "YesNo", "pick": {"pick": "Yes"}},
        {
            "action": "Cast",
            "player": 0,
            "card": "Thieving Skydiver",
            "face": 0,
            "costs": 0,
        },
    ]
    entry["trace"] = [
        {"kind": "YesNo", "purpose": "unless-pays", "forced": [], "flips": []},
        {
            "kind": "Priority",
            "forced": [],
            "flips": [],
            "taps": ["Plains"],
            "mana": [{"source": "Plains", "color": "White", "restricted": False}],
        },
    ]
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    assert steps(scenarios[0])[0]["pick"] == {
        "pick": "Yes",
        "taps": [{"card": "Plains", "color": "W", "restricted": False}],
    }


def test_an_assertion_about_an_open_payment_question_pays_nothing() -> None:
    entry = dumped()[0]
    decision = {"assert": "Decision", "player": 0, "kind": "Mode", "candidates": 2}
    entry["actions"] = [
        {"action": "Assert", "assertion": decision},
        {"action": "Answer", "player": 0, "kind": "Mode", "pick": {"pick": "Done"}},
    ]
    question: Json = {
        "kind": "Mode",
        "purpose": "reroll-dice",
        "forced": [],
        "flips": [],
    }
    after: Json = {
        "kind": "Priority",
        "forced": [],
        "flips": [],
        "taps": ["Plains"],
        "mana": [{"source": "Plains", "color": "White", "restricted": False}],
    }
    entry["trace"] = [question, question, after]
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    answers = [s for s in steps(scenarios[0]) if s["op"] == "answer"]
    assert [s["pick"] for s in answers] == [
        {
            "pick": "Done",
            "taps": [{"card": "Plains", "color": "W", "restricted": False}],
        }
    ]


def test_opening_priority_pass_requires_the_setup_trigger() -> None:
    entry = dumped()[0]
    entry["actions"] = [
        {"action": "Answer", "player": 0, "kind": "Priority", "pick": {"pick": "Pass"}},
        {"action": "PlayLand", "player": 0, "card": "Island"},
    ]
    priority: Json = {"kind": "Priority", "flips": [], "forced": []}
    entry["trace"] = [
        {**priority, "stack": [{"name": "Purple-Crystal Crab", "spell": False}]},
        {**priority, "stack": []},
    ]

    scenarios, skipped = forge.export([entry], card_store.STORE)

    assert skipped == []
    assert scenarios[0]["opening_stack"] == 1
    assert [s["op"] for s in steps(scenarios[0])] == ["answer", "play_land"]


def test_a_decision_answered_for_a_controlled_player_is_scripted_as_theirs() -> None:
    # While player 1 controls player 0 (CR 724.5), the scenario names player 1 as the one who
    # casts, but Forge gives player 0 a controller of its own, which casts from player 0's hand.
    entry = next(e for e in dumped() if e["card"] == "Thieving Skydiver")
    actions = cast(list[Json], entry["actions"])
    actions[0] = {**actions[0], "player": 1}
    entry["trace"] = [
        {"kind": "Priority", "stack": [], "flips": [], "forced": [], "decides_for": 0}
    ]
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    assert steps(scenarios[0])[0]["player"] == 0


@pytest.mark.parametrize("accept", ["Yes", "No"])
def test_optional_hand_move_answers_the_card_pick_instead_of_the_trigger(
    accept: str,
) -> None:
    entry = dumped()[0]
    source = str(entry["card"])
    entry["cards"] = {
        source: {
            "faces": [
                {
                    "name": source,
                    "abilities": [
                        {
                            "instructions": [
                                {"kind": "Draw"},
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
    }
    entry["actions"] = [
        {"action": "Answer", "player": 0, "kind": "YesNo", "pick": {"pick": accept}},
    ]
    entry["trace"] = [
        {
            "kind": "YesNo",
            "purpose": "look",
            "stack": [{"name": source, "spell": False}],
            "flips": [],
        },
    ]
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    assert steps(scenarios[0]) == [
        {
            "op": "answer",
            "player": 0,
            "kind": "ChooseUpTo",
            "purpose": "look",
            "pick": {"pick": accept},
        },
    ]


def test_a_forced_attacker_is_scripted_before_the_next_step() -> None:
    entry = dumped()[0]
    attacker = {
        "action": "Answer",
        "kind": "Attacker",
        "player": 0,
        "pick": {"pick": "Card", "card": "Wetland Sambar"},
    }
    entry["actions"] = [{"action": "AdvanceTo", "turn": 1, "step": "DeclareAttackers"}]
    entry["trace"] = [
        {"kind": "Priority", "stack": [], "flips": [], "forced": [attacker]}
    ]
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    assert steps(scenarios[0])[0]["pick"] == attacker["pick"]


def test_a_forced_defending_player_is_not_scripted_as_a_declaration() -> None:
    entry = dumped()[0]
    target = {
        "action": "Answer",
        "kind": "AttackTarget",
        "player": 0,
        "pick": {"pick": "DefendingPlayer"},
    }
    entry["actions"] = [{"action": "AdvanceTo", "turn": 1, "step": "DeclareAttackers"}]
    entry["trace"] = [
        {"kind": "Priority", "stack": [], "flips": [], "forced": [target]}
    ]
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    assert all(step.get("kind") != "AttackTarget" for step in steps(scenarios[0]))


def test_cleanup_discard_is_exported_as_a_choice_for_the_active_player() -> None:
    entry = dumped()[0]
    pick = {"pick": "Card", "card": "Abandon Reason"}
    entry["actions"] = [
        {"action": "AdvanceTo", "turn": 1, "step": "End"},
        {"action": "Answer", "kind": "ChooseObject", "player": 0, "pick": pick},
    ]
    entry["trace"] = [
        {"kind": "Priority", "flips": []},
        {"kind": "ChooseObject", "purpose": "cleanup", "flips": []},
    ]

    scenarios, skipped = forge.export([entry], card_store.STORE)

    assert skipped == []
    assert steps(scenarios[0]) == [
        {"op": "advance", "turn": 1, "phase": "END_OF_TURN"},
        {
            "op": "answer",
            "kind": "ChooseObject",
            "player": 0,
            "purpose": "cleanup",
            "pick": pick,
        },
    ]


def test_legend_rule_pick_precedes_the_trigger_target() -> None:
    entry = dumped()[0]
    legend = {
        "action": "Answer",
        "kind": "ChooseObject",
        "player": 0,
        "pick": {"pick": "Card", "card": "Jace, Vryn's Prodigy"},
        "purpose": "legend-rule",
    }
    target = {
        "action": "Answer",
        "kind": "Target",
        "player": 0,
        "pick": {"pick": "Player", "player": 1},
    }
    entry["actions"] = [target]
    ability = {"name": "Jace, Vryn's Prodigy", "spell": False, "controller": 0}
    entry["trace"] = [
        {"kind": "Target", "stack": [ability], "flips": [], "forced": [legend]}
    ]
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    assert scenarios[0]["setup_target"] == 1
    legend_step, target_step = steps(scenarios[0])
    assert legend_step["purpose"] == "legend-rule"
    assert legend_step["pick"] == legend["pick"]
    assert target_step["pick"] == target["pick"]


@pytest.mark.parametrize("card", ["Island", None])
def test_a_cast_keeps_exactly_its_recorded_delve_cards(card: str | None) -> None:
    entry = dumped()[0]
    spell = {
        "action": "Cast",
        "player": 0,
        "card": "Tasigur's Cruelty",
        "face": 0,
        "costs": 0,
    }
    pick = {"pick": "Done"} if card is None else {"pick": "Card", "card": card}
    entry["actions"] = [
        spell,
        {"action": "Answer", "kind": "ChooseUpTo", "player": 0, "pick": pick},
        {"action": "Resolve"},
    ]
    entry["trace"] = [
        {"kind": "Priority", "stack": [], "flips": []},
        {"kind": "ChooseUpTo", "purpose": "delve", "flips": []},
        {"kind": "Priority", "flips": []},
    ]
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    cast_step, resolve_step = steps(scenarios[0])
    assert cast_step["delve"] == ([] if card is None else [pick])
    assert resolve_step == {"op": "resolve"}


@pytest.mark.parametrize("exile_purpose", ["exile-cost", "exile-other-cost"])
def test_granted_escape_keeps_delve_and_exile_picks_on_the_cast(
    exile_purpose: str,
) -> None:
    entry = dumped()[0]
    spell = {
        "action": "Cast",
        "player": 0,
        "card": "Gurmag Angler",
        "face": 0,
        "costs": ESCAPE,
    }
    delve = {"pick": "Card", "card": "Swamp"}
    exile = {"pick": "Card", "card": "Island"}
    answer = {"action": "Answer", "kind": "ChooseObject", "player": 0}
    entry["actions"] = [spell, {**answer, "pick": exile}, {"action": "Resolve"}]
    entry["trace"] = [
        {"kind": "Priority", "stack": [], "flips": [], "flashback": [spell["card"]]},
        {
            "kind": "ChooseObject",
            "purpose": exile_purpose,
            "flips": [],
            "forced": [
                {**answer, "kind": "ChooseUpTo", "purpose": "delve", "pick": delve}
            ],
        },
        {
            "kind": "Priority",
            "flips": [],
            "forced": [{**answer, "purpose": exile_purpose, "pick": exile}] * 2,
        },
    ]
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    assert steps(scenarios[0]) == [
        {
            "op": "cast",
            "player": 0,
            "card": "Gurmag Angler",
            "cost": "Escape",
            "empty_stack": True,
            "delve": [delve],
            "exile-cost": [exile] * 3,
        },
        {"op": "resolve"},
    ]


@pytest.mark.parametrize("forced", [False, True])
def test_unknown_escape_payment_choice_is_not_left_to_forge(forced: bool) -> None:
    entry = dumped()[0]
    spell = {
        "action": "Cast",
        "player": 0,
        "card": "Gurmag Angler",
        "face": 0,
        "costs": ESCAPE,
    }
    answer = {
        "action": "Answer",
        "kind": "ChooseObject",
        "player": 0,
        "pick": {"pick": "Card", "card": "Island"},
    }
    choice = {"kind": "ChooseObject", "purpose": "new-exile-purpose", "flips": []}
    entry["actions"] = [spell, {"action": "Resolve"} if forced else answer]
    entry["trace"] = [
        {"kind": "Priority", "stack": [], "flips": [], "flashback": [spell["card"]]},
        (
            {
                "kind": "Priority",
                "flips": [],
                "forced": [{**answer, "purpose": "new-exile-purpose"}],
            }
            if forced
            else choice
        ),
    ]
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert scenarios == []
    assert "unexported escape payment choice" in str(skipped[0]["reason"])


@pytest.mark.parametrize("purpose", ["convoke", "improvise"])
def test_spell_payment_replays_asked_and_forced_picks(purpose: str) -> None:
    entry = dumped()[0]
    answer = {"action": "Answer", "kind": "ManaPayment", "player": 0}
    pick = {"pick": "Card", "card": "Grizzly Bears"}
    entry["actions"] = [
        {
            "action": "Cast",
            "player": 0,
            "card": "Chord of Calling",
            "face": 0,
            "costs": 0,
        },
        {**answer, "pick": pick},
        {"action": "Resolve"},
    ]
    entry["trace"] = [
        {"kind": "Priority", "stack": [], "flips": []},
        {"kind": "ManaPayment", "purpose": purpose, "flips": []},
        {
            "kind": "Priority",
            "flips": [],
            "forced": [{**answer, "purpose": purpose, "pick": pick}],
        },
    ]
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    assert [s.get("purpose") for s in steps(scenarios[0])] == [
        None,
        purpose,
        purpose,
        None,
    ]


@pytest.mark.parametrize("forced", [False, True])
def test_return_to_hand_pick_is_attached_to_the_alternate_cast(forced: bool) -> None:
    entry = dumped()[0]
    entry["cards"] = {
        "Daze": {
            "faces": [
                {"name": "Daze", "casting": [{"bit": 0, "keyword": "Alternative"}]}
            ]
        }
    }
    spell: Json = {"action": "Cast", "player": 0, "card": "Daze", "face": 0, "costs": 1}
    target: Json = {
        "action": "Answer",
        "player": 0,
        "kind": "Target",
        "pick": {"pick": "Card", "card": "Ornithopter"},
    }
    pick = {"pick": "Card", "card": "Breeding Pool"}
    answer: Json = {
        "action": "Answer",
        "player": 0,
        "kind": "ChooseObject",
        "pick": pick,
    }
    purpose = "return-to-hand-cost"
    actions: list[Json] = [spell, target]
    trace: list[Json] = [{"kind": "Priority"}, {"kind": "Target"}]
    priority: Json = {"kind": "Priority"}
    if forced:
        priority["forced"] = [{**answer, "purpose": purpose}]
    else:
        actions.append(answer)
        trace.append({"kind": "ChooseObject", "purpose": purpose})
    entry["actions"] = [*actions, {"action": "Resolve"}]
    entry["trace"] = [{"flips": [], **position} for position in [*trace, priority]]

    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    assert steps(scenarios[0]) == [
        {
            "op": "cast",
            "player": 0,
            "card": "Daze",
            "cost": "Alternative",
            "empty_stack": True,
            purpose: [pick],
        },
        {
            "op": "answer",
            "player": 0,
            "kind": "Target",
            "purpose": None,
            "pick": target["pick"],
        },
        {"op": "resolve"},
    ]


@pytest.mark.parametrize("forced", [False, True])
def test_the_exiled_card_that_pays_is_attached_to_the_cast(forced: bool) -> None:
    entry = dumped()[0]
    entry["cards"] = {"Processor Assault": {"faces": [{"name": "Processor Assault"}]}}
    spell: Json = {
        "action": "Cast",
        "player": 0,
        "card": "Processor Assault",
        "face": 0,
        "costs": 0,
    }
    pick = {"pick": "Card", "card": "Grizzly Bears"}
    answer: Json = {
        "action": "Answer",
        "player": 0,
        "kind": "ChooseObject",
        "pick": pick,
    }
    paid: Json = {**answer, "purpose": "process"}
    entry["actions"] = [spell, *([] if forced else [answer]), {"action": "Resolve"}]
    entry["trace"] = [
        {"kind": "Priority", "flips": []},
        *([] if forced else [{**paid, "flips": []}]),
        {"kind": "Priority", "flips": [], "forced": [paid] if forced else []},
    ]
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    cast_step, resolve = steps(scenarios[0])
    assert cast_step["process"] == [pick]
    assert resolve == {"op": "resolve"}


@pytest.mark.parametrize("forced", [False, True])
def test_sacrifice_pick_is_attached_to_the_cast(forced: bool) -> None:
    entry = dumped()[0]
    entry["cards"] = {
        "Cabal Therapy": {
            "faces": [
                {
                    "name": "Cabal Therapy",
                    "casting": [{"bit": 0, "keyword": "Flashback"}],
                }
            ]
        }
    }
    spell: Json = {
        "action": "Cast",
        "player": 0,
        "card": "Cabal Therapy",
        "face": 0,
        "costs": 1,
    }
    target: Json = {
        "action": "Answer",
        "player": 0,
        "kind": "Target",
        "pick": {"pick": "Player", "player": 1},
    }
    pick = {"pick": "Card", "card": "Wetland Sambar"}
    answer: Json = {
        "action": "Answer",
        "player": 0,
        "kind": "ChooseObject",
        "pick": pick,
    }
    actions: list[Json] = [spell, target]
    trace: list[Json] = [{"kind": "Priority"}, {"kind": "Target"}]
    priority: Json = {"kind": "Priority"}
    if forced:
        priority["forced"] = [{**answer, "purpose": "sacrifice"}]
    else:
        actions.append(answer)
        trace.append(
            {"kind": "ChooseObject", "purpose": "sacrifice", "paying_objects": True}
        )
    entry["actions"] = [*actions, {"action": "Resolve"}]
    entry["trace"] = [{"flips": [], **position} for position in [*trace, priority]]

    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    assert steps(scenarios[0]) == [
        {
            "op": "cast",
            "player": 0,
            "card": "Cabal Therapy",
            "cost": "Flashback",
            "empty_stack": True,
            "sacrifice-cost": [pick],
        },
        {
            "op": "answer",
            "player": 0,
            "kind": "Target",
            "purpose": None,
            "pick": target["pick"],
        },
        {"op": "resolve"},
    ]


def test_station_pick_is_attached_to_the_activation() -> None:
    # Forge's AI would choose which creature pays station's tap cost (CR 702.184a), so the
    # creature the player picked travels on the activation for the harness to replay.
    pick = {"pick": "Card", "card": "Wetland Sambar"}
    answer: Json = {"action": "Answer", "player": 0, "pick": pick}
    paying: Json = {"op": "activate", "player": 0, "card": "Galvanizing Sawship"}
    assert record_payment_pick(paying, answer, "station")
    assert paying["station"] == [pick]


def test_the_cost_chosen_for_a_mana_ability_is_attached_to_it() -> None:
    pick = {"pick": "Card", "card": "Ornithopter"}
    answer: Json = {"action": "Answer", "player": 0, "pick": pick}
    outlet: Json = {"op": "activate", "player": 0, "mana": True}
    assert record_payment_pick(outlet, answer, "sacrifice")
    assert outlet["sacrifice-cost"] == [pick]
    druid: Json = {"op": "activate", "player": 0, "mana": True, "taps_chosen": True}
    assert record_payment_pick(druid, answer, "choose")
    assert druid["tap-chosen"] == [pick]


@pytest.mark.parametrize(
    ("before", "answer", "position", "stack", "reason"),
    [
        ("Cast", "PaymentPlan", {"mana": [{}]}, [], "mana made while paying"),
        ("TurnFaceUp", "PaymentPlan", {}, [], "turning a card face up"),
        (
            "Cast",
            "Mode",
            {
                "purpose": "phyrexian-cost",
                "stack": [{"name": "Dismember", "spell": True}],
            },
            [],
            "resolved with the answer",
        ),
    ],
)
def test_a_payment_the_taps_do_not_say_is_refused(
    before: str, answer: str, position: Json, stack: list[Json], reason: str
) -> None:
    actions: list[Json] = [{"action": before}, {"action": "Answer", "kind": answer}]
    trace: list[Json] = [{}, position, {"stack": stack}]
    with pytest.raises(Unsupported, match=reason):
        refuse_payment_choice(actions, trace, 1)


def test_a_stationing_mana_creature_is_not_tapped_for_mana() -> None:
    pick = {"pick": "Card", "card": "Greenhouse Propagator"}
    answer: Json = {"action": "Answer", "player": 0, "pick": pick}
    taps = ["Greenhouse Propagator", "Forest"]
    paying: Json = {"op": "activate", "player": 0, "taps": taps}
    assert record_payment_pick(paying, answer, "station")
    assert paying["taps"] == ["Forest"]


def test_convoke_does_not_float_the_chosen_mana_source() -> None:
    entry = dumped()[0]
    cards = Cards(cast(Json, entry["cards"]))
    spell: Json = {"action": "Cast", "player": 0, "card": "Thieving Skydiver"}
    actions: list[Json] = [spell, {"action": "Resolve"}]
    trace: list[Json] = [
        {"kind": "Priority", "taps": []},
        {
            "kind": "Priority",
            "taps": ["Island", "Island"],
            "forced": [
                {"purpose": "convoke", "pick": {"pick": "Card", "card": "Island"}}
            ],
        },
    ]
    # One of two identical mana sources convoked; the other was tapped for mana.
    assert taps(spell, actions, trace, 0, cards, {"Island"}) == ["Island"]


def test_a_later_convoke_pick_does_not_remove_an_earlier_mana_tap() -> None:
    entry = dumped()[0]
    cards = Cards(cast(Json, entry["cards"]))
    spell: Json = {"action": "Cast", "player": 0, "card": "Thieving Skydiver"}
    actions: list[Json] = [
        spell,
        {
            "action": "Answer",
            "kind": "ManaPayment",
            "pick": {"pick": "Card", "card": "Island"},
        },
        {"action": "Resolve"},
    ]
    trace: list[Json] = [
        {"kind": "Priority", "taps": []},
        {"kind": "ManaPayment", "purpose": "convoke", "taps": ["Island"]},
        {"kind": "Priority", "taps": ["Island"]},
    ]
    assert taps(spell, actions, trace, 0, cards, {"Island"}) == ["Island"]


def test_scenarios_outside_the_vocabulary_are_unsupported() -> None:
    entry = dumped()[0]
    actions = list(cast(list[Json], entry["actions"]))
    actions.insert(
        0, {"action": "Cast", "player": 0, "card": "Oust", "face": 1, "costs": 0}
    )
    scenarios, skipped = forge.export([{**entry, "actions": actions}], card_store.STORE)
    assert scenarios == []
    assert skipped == [
        {
            "card": entry["card"],
            "name": entry["name"],
            "reason": "no castable face 1 of Oust",
        }
    ]


def test_preparation_requires_support_for_spell_copies_in_exile() -> None:
    entry = dumped()[0]
    entry["cards"] = {
        "Test Preparer": {"shape": "Prepared", "faces": [{"name": "Test Preparer"}]}
    }
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert scenarios == []
    assert skipped == [
        {
            "card": entry["card"],
            "name": entry["name"],
            "reason": "the Forge exporter does not model prepared spell copies",
        }
    ]


def test_summary_applies_the_allowlist() -> None:
    results: list[Json] = [
        {"card": "A", "name": "a", "status": "pass", "failures": []},
        {"card": "B", "name": "b", "status": "fail", "failures": ["life 3"]},
        {"card": "C", "name": "c", "status": "fail", "failures": ["life 4"]},
        {"card": "D", "name": "d", "status": "pass", "failures": []},
        {"card": "F", "name": "f", "status": "unsupported", "reason": "a coin flip"},
    ]
    allowed = {
        key: oracle_summary.Divergence(
            "forge", card, name, "CR 704.5a", "Forge is wrong"
        )
        for key, card, name in (("C / c", "C", "c"), ("D / d", "D", "d"))
    }
    skipped: list[Json] = [{"card": "E", "name": "e", "reason": "casting face 1 of E"}]
    summary = oracle_summary.summarize(results, skipped, allowed)
    assert (summary["pass"], summary["fail"]) == (2, 1)
    assert (summary["allowlisted"], summary["unsupported"]) == (1, 2)
    # D passes now, so its allowlist entry is stale.
    assert summary["stale_allowlist"] == 1
    scenarios = cast(list[Json], summary["scenarios"])
    statuses = {s["card"]: s["status"] for s in scenarios}
    assert statuses == {
        "A": "pass",
        "B": "fail",
        "C": "allowlisted",
        "D": "pass",
        "E": "unsupported",
        "F": "unsupported",
    }


def test_the_allowlist_parses() -> None:
    for name in ("oracle-divergences.json", "oracle-unconfirmed.json"):
        oracle_summary.divergences(paths.REPO / "data" / name, "forge")


# A made-up card's description, as the dump gives it, with each kind of ability the rules read.
TAP: Json = {"action": "Tap", "of": "This"}
SACRIFICE: Json = {"action": "Sacrifice", "of": "This"}
SAMPLE: Json = {
    "Made-Up Relic": {
        "faces": [
            {
                "name": "Made-Up Relic",
                "abilities": [
                    {"index": "Own 0", "kind": "Mana", "cost": {"parts": [TAP]}},
                    {
                        "index": "Own 1",
                        "kind": "Activated",
                        "cost": {"mana": "{2}", "parts": [TAP]},
                    },
                    {
                        "index": "Own 2",
                        "kind": "Activated",
                        "cost": {"parts": [TAP, {"action": "Sacrifice", "of": "This"}]},
                    },
                    {
                        "index": "Own 3",
                        "kind": "Activated",
                        "cost": {
                            "mana": "{1}",
                            "parts": [{"action": "Discard", "of": "This"}],
                        },
                        "instructions": [{"kind": "Draw", "count": 1}],
                    },
                    {
                        "index": "Own 6",
                        "kind": "Activated",
                        "cost": {"parts": [{"action": "Sacrifice", "of": "This"}]},
                    },
                    {"index": "Own 7", "kind": "Activated", "cost": {"mana": "{R}"}},
                    {"index": "Own 8", "kind": "Activated", "cost": {"mana": "{2}{R}"}},
                    {
                        "index": "Own 4",
                        "kind": "Loyalty",
                        "cost": {"parts": [{"action": "Loyalty", "amount": -2}]},
                    },
                    {
                        "index": "Own 5",
                        "kind": "Loyalty",
                        "cost": {"parts": [{"action": "Loyalty", "amount": 0}]},
                    },
                ],
                "casting": [
                    {"bit": 1, "keyword": "Kicker", "alternative": False, "cost": {}},
                    {"bit": 0, "keyword": "Evoke", "alternative": True, "cost": {}},
                ],
            }
        ]
    }
}
ORACLE = {
    "Made-Up Relic": "{T}: Add {C}.\n{2}, {T}: Draw a card, then discard a card.\n"
    "{T}, Sacrifice this artifact: Exile target card from a graveyard.\nCycling {1}\n"
    "Sacrifice this artifact: You gain 2 life.\n"
    "{R}: Target creature becomes a Coward until end of turn.\n"
    "{2}{R}: Target creature becomes a Warrior until end of turn."
}


def selector(index: int) -> str:
    return forge.ability_selector(Cards(SAMPLE, ORACLE), "Made-Up Relic", "Own", index)


def test_a_loyalty_ability_is_picked_by_its_loyalty_change() -> None:
    assert selector(4) == "-2:"
    assert selector(5) == "0:"


def test_loyalty_abilities_of_one_change_are_told_apart_by_their_effects() -> None:
    plus_one: Json = {
        "kind": "Loyalty",
        "cost": {"parts": [{"action": "Loyalty", "amount": 1}]},
    }
    twins: list[Json] = [{**plus_one, "index": f"Own {n}"} for n in range(2)]
    face: Json = {"name": "Made-Up Twins", "abilities": twins}
    sample: Json = {"Made-Up Twins": {"faces": [face]}}
    oracle = {
        "Made-Up Twins": "+1: Draw a card, then discard a card.\n"
        "+1: Target creature gets +2/+0 until end of turn."
    }
    cards = Cards(sample, oracle)
    picked = [
        forge.ability_selector(cards, "Made-Up Twins", "Own", n) for n in range(2)
    ]
    assert picked == ["+1: Draw a card", "+1: Target creature gets"]


def test_a_keyword_ability_is_picked_by_its_keyword() -> None:
    assert selector(3) == "Cycling"


def test_an_activated_ability_is_picked_by_its_effect_in_oracle_text() -> None:
    # Found by its cost, not the mana ability's "{T}:"; the effect stops at its first clause.
    assert selector(1) == "Draw a card"
    assert selector(2) == "Exile target card"
    # A cost of words alone is no keyword's.
    assert selector(6) == "You gain 2"

    coward, warrior = ORACLE["Made-Up Relic"].splitlines()[-2:]
    for index, intended, other, creature_type in (
        (7, coward, warrior, "Coward"),
        (8, warrior, coward, "Warrior"),
    ):
        prefix = selector(index)
        assert prefix == f"Target creature becomes a {creature_type}"
        assert prefix in intended
        assert prefix not in other


def test_identical_effects_require_a_unique_cost_selector() -> None:
    oracle = {"Made-Up Relic": ORACLE["Made-Up Relic"].replace("Warrior", "Coward")}
    cards = Cards(SAMPLE, oracle)
    assert forge.ability_selector(cards, "Made-Up Relic", "Own", 8) == "{2}{R}:"
    with pytest.raises(Unsupported, match="effect and cost match another ability"):
        # The shorter cost is also the end of the longer cost.
        forge.ability_selector(cards, "Made-Up Relic", "Own", 7)


def test_an_effect_that_starts_with_its_card_is_picked_by_its_cost() -> None:
    # Forge writes the card's name for "This artifact", and its description starts with the
    # cost, which only this paragraph has.
    oracle = {
        "Made-Up Relic": ORACLE["Made-Up Relic"].replace("Draw a card", "This artifact")
    }
    cards = Cards(SAMPLE, oracle)
    assert forge.ability_selector(cards, "Made-Up Relic", "Own", 1) == "{2}, {T}:"


def test_a_granted_ability_written_in_quotation_marks_is_found_by_its_cost() -> None:
    oracle = {
        "Made-Up Relic": 'All Slivers have "{2}, Sacrifice this permanent: This permanent '
        'deals 2 damage to any target."'
    }
    sample: dict[str, object] = {
        "Made-Up Relic": {
            "faces": [
                {
                    "name": "Made-Up Relic",
                    "grants": [
                        {
                            "kind": "Activated",
                            "cost": {
                                "mana": "{2}",
                                "parts": [{"action": "Sacrifice", "of": "This"}],
                            },
                        }
                    ],
                }
            ]
        }
    }
    cards = Cards(sample, oracle)
    assert (
        forge.ability_selector(cards, "Made-Up Relic", "Granted", 0) == "{2}, Sacrifice"
    )


def test_an_ability_without_a_paragraph_is_unsupported() -> None:
    with pytest.raises(Unsupported):
        forge.ability_selector(Cards(SAMPLE, {}), "Made-Up Relic", "Own", 1)
    with pytest.raises(Unsupported):
        selector(9)


def test_a_casting_option_is_named_by_its_keyword() -> None:
    cards = Cards(SAMPLE, ORACLE)
    assert forge.casting_option(cards, "Made-Up Relic", 0b01) == "Evoke"
    assert forge.casting_option(cards, "Made-Up Relic", 0b10) == "Kicker"
    with pytest.raises(Unsupported):
        forge.casting_option(cards, "Made-Up Relic", 0b11)


def test_a_cost_paid_for_flash_has_forges_name_for_it() -> None:
    casting = [{"bit": 0, "keyword": "AdditionalForFlash", "cost": {"mana": "{2}"}}]
    faces: dict[str, object] = {
        "Made-Up Tide": {"faces": [{"name": "Made-Up Tide", "casting": casting}]}
    }
    assert forge.casting_option(Cards(faces, {}), "Made-Up Tide", 0b01) == "Flash"


def test_a_free_permission_to_cast_at_any_time_names_no_cost_for_forge() -> None:
    casting = [{"bit": 0, "keyword": "FlashUntilCleanup"}]
    faces: dict[str, object] = {
        "Made-Up Aura": {"faces": [{"name": "Made-Up Aura", "casting": casting}]}
    }
    cast_it: dict[str, object] = {
        "action": "Cast",
        "player": 0,
        "card": "Made-Up Aura",
        "face": 0,
        "costs": 1,
    }
    step = forge.step(cast_it, Cards(faces, {}))
    assert step is not None
    assert "cost" not in step


def web_slinging_cards() -> Cards:
    """A card whose rule gives web-slinging, and a spell that lists no option."""
    faces: dict[str, object] = {
        "Giver": {
            "faces": [
                {
                    "name": "Giver",
                    "gives_keyed": [{"keyword": "WebSlinging", "mana": "{W}{U}{G}"}],
                }
            ]
        },
        "Legend": {"faces": [{"name": "Legend"}]},
    }
    return Cards(faces, {})


def test_a_warp_cost_a_rule_gives_is_told_from_the_one_the_card_prints() -> None:
    cards = Cards(
        {
            "Giver": {
                "faces": [
                    {
                        "name": "Giver",
                        "gives_keyed": [{"keyword": "Warp", "mana": "{2}{R}"}],
                    }
                ]
            },
            "Warper": {
                "faces": [
                    {
                        "name": "Warper",
                        "casting": [
                            {
                                "bit": 0,
                                "keyword": "Warp",
                                "alternative": True,
                                "cost": {"mana": "{3}"},
                            }
                        ],
                    }
                ]
            },
        },
        {},
    )
    for costs, mana in ((GIVEN_WARP, "{2}{R}"), (1, "{3}")):
        cast_step = forge.step(
            {
                "action": "Cast",
                "player": 0,
                "card": "Warper",
                "face": 0,
                "costs": costs,
            },
            cards,
        )
        assert cast_step is not None
        assert (cast_step["cost"], cast_step["given_mana"]) == ("Warp", mana)


def test_a_keyword_cost_a_rule_gives_is_named_by_its_keyword() -> None:
    cards = web_slinging_cards()
    assert forge.casting_option(cards, "Legend", KEYED) == "WebSlinging"
    cast_step = forge.step(
        {"action": "Cast", "player": 0, "card": "Legend", "face": 0, "costs": KEYED},
        cards,
    )
    assert cast_step is not None and cast_step["given_mana"] == "{W}{U}{G}"
    with pytest.raises(Unsupported):
        forge.casting_option(cards, "Legend", KEYED | 1)
    with pytest.raises(Unsupported):
        forge.casting_option(Cards(SAMPLE, ORACLE), "Made-Up Relic", KEYED)


def test_dual_kicker_casting_options_are_indexed_and_combinable() -> None:
    dual: Json = {
        "Dual Battlemage": {
            "faces": [
                {
                    "name": "Dual Battlemage",
                    "casting": [
                        {
                            "bit": 0,
                            "keyword": "Kicker",
                            "alternative": False,
                            "cost": {},
                        },
                        {
                            "bit": 1,
                            "keyword": "Kicker",
                            "alternative": False,
                            "cost": {},
                        },
                    ],
                }
            ]
        }
    }
    cards = Cards(dual, {})
    assert forge.casting_option(cards, "Dual Battlemage", 0b01) == "Kicker1"
    assert forge.casting_option(cards, "Dual Battlemage", 0b10) == "Kicker2"
    assert forge.casting_option(cards, "Dual Battlemage", 0b11) == "Kicker1,Kicker2"
    with pytest.raises(Unsupported):
        forge.casting_option(cards, "Dual Battlemage", 0b100)


def test_the_aftermath_half_is_cast_by_name_from_the_graveyard() -> None:
    name = "Cut // Ribbons"
    cards = Cards(
        {
            name: {
                "faces": [
                    {"name": "Cut"},
                    {
                        "name": "Ribbons",
                        "casting": [
                            {
                                "bit": 0,
                                "keyword": "Aftermath",
                                "alternative": False,
                                "cost": {},
                            }
                        ],
                    },
                ]
            }
        }
    )
    action: Json = {"action": "Cast", "player": 0, "card": name, "face": 1, "costs": 1}
    out = forge.step(action, cards)
    assert out is not None
    assert out["spell"] == "Ribbons"
    assert out["from_graveyard"] is True
    assert "cost" not in out


def test_a_payment_names_the_mana_sources_vellum_tapped() -> None:
    # The harness taps these for mana before Forge's AI pays. A source of several
    # colors is tapped for a color the cost needs, and an activated card's own tap
    # pays its cost.
    # A land with no printed mana ability can tap to pay after gaining a basic land type.
    tap: Json = {"parts": [{"action": "Tap", "of": "This"}]}

    def source(*colors: str, amount: int = 1) -> Json:
        abilities = [
            {
                "index": f"Own {i}",
                "kind": "Mana",
                "instructions": [],
                "cost": tap,
                "produces": {"colors": [color], "amount": amount},
            }
            for i, color in enumerate(colors)
        ]
        return {"faces": [{"name": "", "abilities": abilities}]}

    cards = Cards(
        {
            "Swamp": source("Black"),
            "Coast": source("White", "Blue"),
            "Mine": source("Colorless"),
            "Crypt": source("Colorless", amount=2),
            "Command Tower": {
                "faces": [
                    {
                        "name": "Command Tower",
                        "abilities": [
                            {
                                "kind": "Mana",
                                "cost": tap,
                                "produces": {"colors": [], "amount": 0},
                            }
                        ],
                    }
                ]
            },
            "Land Type Grant": {
                "faces": [
                    {
                        "name": "Land Type Grant",
                        "abilities": [{"kind": "Static", "changes_land_types": True}],
                    }
                ]
            },
        }
    )
    activate: Json = {"action": "Activate", "player": 0, "card": "Mine"}
    target: Json = {"action": "Answer", "kind": "Target"}
    actions: list[Json] = [activate, target, {"action": "Resolve"}]
    trace: list[Json] = [
        {"taps": []},
        {"taps": []},
        {"taps": ["Mine", "Swamp", "Coast", "Crypt", "Land Type Grant"]},
    ]
    assert forge.taps(activate, actions, trace, 0, cards, {"Land Type Grant"}) == [
        "Swamp",
        "Coast",
        "Land Type Grant",
    ]
    # The recorded two-mana tap pays the whole cost. If Forge chooses its own
    # sources after the exporter drops that tap, it can leave extra mana floating.
    trace[2] = {
        "taps": ["Crypt"],
        "mana": [
            {"source": "Crypt", "color": "Colorless", "amount": 2, "restricted": False}
        ],
    }
    assert forge.taps(activate, actions, trace, 0, cards, set()) == ["Crypt"]

    # Urborg grants a black mana ability to Command Tower, whose printed
    # ability produces nothing in a game without commanders.
    trace[2] = {
        "taps": ["Command Tower"],
        "mana": [{"source": "Command Tower", "color": "Black", "restricted": False}],
    }
    assert forge.taps(activate, actions, trace, 0, cards, {"Command Tower"}) == [
        {"card": "Command Tower", "color": "B", "restricted": False}
    ]

    # A land can tap for mana to pay its own ability when that ability has no tap cost.
    trace[2] = {
        "taps": ["Mine"],
        "mana": [
            {"source": "Mine", "color": "Colorless", "amount": 1, "restricted": False}
        ],
    }
    assert forge.taps(activate, actions, trace, 0, cards, set()) == ["Mine"]


def test_payment_replays_a_tap_with_variable_mana_output() -> None:
    # Ugin's Labyrinth makes one or two colorless mana. The dump records what this
    # tap made even though the card facts cannot give the ability a fixed product.
    land = "Ugin's Labyrinth"
    ability = {
        "kind": "Mana",
        "cost": {"parts": [{"action": "Tap", "of": "This"}]},
        "produces": {"colors": [], "amount": 0},
    }
    cards = Cards({land: {"faces": [{"name": land, "abilities": [ability]}]}})
    activation: Json = {
        "action": "Activate",
        "player": 1,
        "card": "Talon Gates of Madara",
    }
    actions: list[Json] = [activation, {"action": "Resolve"}]
    trace: list[Json] = [
        {},
        {
            "taps": [land],
            "mana": [
                {"source": land, "color": "Colorless", "amount": 1, "restricted": False}
            ],
        },
    ]
    assert forge.taps(activation, actions, trace, 0, cards, {land}) == [
        {"card": land, "color": "C", "restricted": False}
    ]


@pytest.mark.parametrize(
    ("land", "text", "produces", "made", "tap"),
    [
        # One tap replays both colors from the two recorded mana entries.
        (
            "Boros Garrison",
            "{T}: Add {R}{W}.",
            {"colors": [], "amount": 0},
            [("White", 1), ("Red", 1)],
            {"card": "Boros Garrison", "ability": "{T}: Add {R}{W}", "colors": "W R"},
        ),
        # Gilded Lotus's color is the player's choice, so the tap names it.
        (
            "Gilded Lotus",
            "{T}: Add three mana of any one color.",
            {"colors": ["White", "Blue", "Black", "Red", "Green"], "amount": 3},
            [("Green", 3)],
            {"card": "Gilded Lotus", "color": "G", "restricted": False},
        ),
    ],
)
def test_payment_replays_a_tap_that_makes_several_mana(
    land: str, text: str, produces: Json, made: list[tuple[str, int]], tap: object
) -> None:
    ability = {
        "kind": "Mana",
        "cost": {"parts": [{"action": "Tap", "of": "This"}]},
        "produces": produces,
    }
    cards = Cards(
        {land: {"faces": [{"name": land, "abilities": [ability]}]}},
        {land: text},
    )
    activation: Json = {"action": "Activate", "player": 1, "card": "Mutavault"}
    mana = [
        {"source": land, "color": color, "amount": amount, "restricted": False}
        for color, amount in made
    ]
    trace: list[Json] = [{}, {"taps": [land], "mana": mana}]
    actions: list[Json] = [activation, {"action": "Resolve"}]
    assert forge.taps(activation, actions, trace, 0, cards, {land}) == [tap]


def test_a_source_of_restricted_mana_is_tapped_for_the_mana_vellum_made() -> None:
    # A land like Cavern of Souls makes {C}, or restricted mana of any color: the trace
    # says which it made, so the harness activates the same ability for the same color, and
    # the payment-plan answer that chose it needs no answer of its own.
    tap: Json = {"parts": [{"action": "Tap", "of": "This"}]}
    cavern: Json = {
        "faces": [
            {
                "name": "Cavern",
                "abilities": [
                    {
                        "kind": "Mana",
                        "cost": tap,
                        "produces": {"colors": ["Colorless"], "amount": 1},
                    },
                    {
                        "kind": "Mana",
                        "cost": tap,
                        "restricted": True,
                        "produces": {
                            "colors": ["White", "Blue", "Black", "Red", "Green"],
                            "amount": 1,
                        },
                    },
                ],
            }
        ]
    }
    cards = Cards({"Cavern": cavern})
    cast: Json = {"action": "Cast", "player": 0, "card": "Elk", "costs": 0}
    plan: Json = {"action": "Answer", "kind": "PaymentPlan", "pick": {"pick": "Plan"}}
    actions: list[Json] = [cast, plan, {"action": "Resolve"}]
    made = {"source": "Cavern", "color": "Blue", "restricted": True}
    trace: list[Json] = [
        {"taps": []},
        {"taps": []},
        {"taps": ["Cavern"], "mana": [made]},
    ]
    tapped = forge.taps(cast, actions, trace, 0, cards, set())
    assert tapped == [{"card": "Cavern", "color": "U", "restricted": True, "units": 1}]
    assert forge.replays_plan(plan, paid_as_made=True)
    assert not forge.replays_plan(plan, paid_as_made=False)
    # A trace with no mana of the source can't say which ability it activated.
    trace[2]["mana"] = []
    with pytest.raises(Unsupported):
        forge.taps(cast, actions, trace, 0, cards, set())


def test_forge_replays_the_tap_and_sacrifice_that_paid_for_a_spell() -> None:
    # A land like Svyelunite Temple has {T}: Add {U} and {T}, Sacrifice: Add {U}{U}.
    # Both abilities produce blue mana. The amount identifies the sacrifice.
    tap: Json = {"parts": [{"action": "Tap", "of": "This"}]}
    sac: Json = {
        "parts": [
            {"action": "Tap", "of": "This"},
            {"action": "Sacrifice", "of": "This"},
        ]
    }
    temple: Json = {
        "faces": [
            {
                "name": "Temple",
                "abilities": [
                    {
                        "kind": "Mana",
                        "cost": tap,
                        "produces": {"colors": ["Blue"], "amount": 1},
                    },
                    {
                        "kind": "Mana",
                        "cost": sac,
                        "produces": {"colors": ["Blue"], "amount": 2},
                    },
                ],
            }
        ]
    }
    cards = Cards({"Temple": temple})
    cast: Json = {"action": "Cast", "player": 0, "card": "Elk", "costs": 0}
    actions: list[Json] = [cast, {"action": "Resolve"}]
    trace_one: list[Json] = [
        {"taps": []},
        {
            "taps": ["Temple"],
            "mana": [
                {"source": "Temple", "color": "Blue", "amount": 1, "restricted": False}
            ],
        },
    ]
    assert forge.taps(cast, actions, trace_one, 0, cards, set()) == [
        {"card": "Temple", "color": "U", "restricted": False}
    ]
    trace_two: list[Json] = [
        {"taps": []},
        {
            "taps": ["Temple"],
            "mana": [
                {"source": "Temple", "color": "Blue", "amount": 2, "restricted": False}
            ],
        },
    ]
    assert forge.taps(cast, actions, trace_two, 0, cards, set()) == [
        {
            "card": "Temple",
            "color": "U",
            "restricted": False,
            "amount": 2,
            "sacrifice": True,
        }
    ]


def test_exact_mana_values_reach_the_harness_with_both_snapshot_references() -> None:
    entry = next(e for e in dumped() if e["card"] == "Jace, Vryn's Prodigy")
    facts = [
        {
            "assert": "ManaValue",
            "object": {
                "zone": "Battlefield",
                "player": seat,
                "name": "Jace, Telepath Unbound",
                "index": 0,
            },
            "value": value,
        }
        for seat, value in [(1, 2), (0, 0)]
    ]
    entry["actions"] = [{"action": "Assert", "assertion": a} for a in facts]
    entry.pop("trace", None)
    entry.pop("snapshot", None)
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    assert steps(scenarios[0]) == [{"op": "assert", "assertion": a} for a in facts]

    cast(Json, facts[0]["object"])["zone"] = "Graveyard"
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert scenarios == []
    assert skipped[0]["reason"] == "a mana value assertion outside the battlefield"


def test_shared_scenario_is_unsupported() -> None:
    entry: Json = {
        "card": "Island",
        "name": "shared",
        "setup": {"shared": {"library": ["Island"], "graveyard": []}},
    }
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert scenarios == []
    assert skipped[0]["reason"] == "no oracle plays a shared library"


def test_a_setup_jihad_with_no_chosen_player_is_unsupported() -> None:
    """Vellum keeps a Jihad that starts on the battlefield, and Forge and XMage sacrifice it."""
    entry = dumped()[0]
    setup = cast(Json, entry["setup"])
    cast(list[Json], setup["players"])[0]["battlefield"] = [{"card": "Jihad"}]
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert scenarios == []
    assert "Jihad set up without the player" in str(skipped[0]["reason"])


@pytest.mark.parametrize(
    ("cost", "production", "made", "symbols", "produces", "restricted"),
    [
        (
            "{W/U}",
            "{W}{W}, {W}{U}, or {U}{U}",
            (("White", 1), ("Blue", 1)),
            "W U",
            {},
            False,
        ),
        (
            "{1}",
            "{B} for each Swamp you control",
            (("Black", 4),),
            "B B B B",
            {},
            False,
        ),
        (
            "{1}",
            "two mana in any combination of colors",
            (("White", 1), ("Blue", 1)),
            "W U",
            {},
            True,
        ),
        (
            "{1}",
            "one mana of any color",
            (("Red", 2),),
            "R R",
            {"colors": ["White", "Blue", "Black", "Red", "Green"], "amount": 1},
            False,
        ),
    ],
)
def test_priced_payment_keeps_prerequisite_taps_in_trace_order(
    cost: str,
    production: str,
    made: tuple[tuple[str, int], ...],
    symbols: str,
    produces: Json,
    restricted: bool,
) -> None:
    tap = [{"action": "Tap", "of": "This"}]
    selector = f"{cost}, {{T}}: Add {production}"
    cards = Cards(
        {
            "Filter": {
                "faces": [
                    {
                        "name": "Filter",
                        "abilities": [
                            {
                                "kind": "Mana",
                                "cost": {"parts": tap},
                                "produces": {"colors": ["Colorless"], "amount": 1},
                            },
                            {
                                "kind": "Mana",
                                "cost": {"mana": cost, "parts": tap},
                                "produces": produces or {"colors": [], "amount": 0},
                                "restricted": restricted,
                            },
                        ],
                    }
                ],
            },
            "Prerequisite": {
                "faces": [
                    {
                        "name": "Prerequisite",
                        "abilities": [
                            {
                                "kind": "Mana",
                                "cost": {"parts": tap},
                                "produces": {"colors": ["White"], "amount": 1},
                            },
                        ],
                    }
                ],
            },
        },
        {"Filter": f"{{T}}: Add {{C}}.\n{selector}."},
    )
    cast: Json = {"action": "Cast", "player": 0, "card": "Spell", "costs": 0}
    actions: list[Json] = [cast, {"action": "Resolve"}]
    trace: list[Json] = [
        {},
        {
            "taps": ["Prerequisite", "Filter", "Filter"],
            "tap_payments": [{"tap": 1, "spent": [1, 0, 0, 0, 0, 0]}],
            "mana": [
                {
                    "source": "Prerequisite",
                    "tap": 0,
                    "color": "White",
                    "amount": 1,
                    "restricted": False,
                },
                *[
                    {
                        "source": "Filter",
                        "tap": 1,
                        "color": color,
                        "amount": amount,
                        "restricted": restricted,
                    }
                    for color, amount in made
                ],
                {
                    "source": "Filter",
                    "tap": 2,
                    "color": "Colorless",
                    "amount": 1,
                    "restricted": False,
                },
            ],
        },
    ]
    assert forge.taps(cast, actions, trace, 0, cards, set()) == [
        {"card": "Prerequisite", "color": "W", "restricted": False},
        {
            "card": "Filter",
            "ability": selector,
            "colors": symbols,
            "spent": [1, 0, 0, 0, 0, 0],
        },
        {"card": "Filter", "color": "C", "restricted": False}
        | ({"units": 1} if restricted else {}),
    ]


def test_a_cast_replays_a_mana_tap_that_pays_life() -> None:
    name = "Mount Doom"
    mana_ability = {
        "kind": "Mana",
        "cost": {
            "parts": [{"action": "Tap", "of": "This"}, {"action": "Life", "amount": 1}]
        },
        "produces": {"colors": ["Black", "Red"], "amount": 1},
    }
    cards = Cards({name: {"faces": [{"name": name, "abilities": [mana_ability]}]}}, {})
    spell: Json = {"action": "Cast", "player": 0, "card": "Spell", "costs": 0}
    trace: list[Json] = [
        {},
        {
            "taps": [name],
            "mana": [
                {"source": name, "color": "Red", "amount": 1, "restricted": False}
            ],
        },
    ]

    assert taps(spell, [spell, {"action": "Resolve"}], trace, 0, cards, {name}) == [
        {"card": name, "color": "R", "restricted": False},
    ]


def test_a_cast_replays_a_tap_that_pays_life_for_a_type_lands_could_produce() -> None:
    # Left unnamed, Forge paid with another land and kept the life Vellum paid.
    name = "Horizon of Progress"
    mana_ability: Json = {
        "kind": "Mana",
        "cost": {
            "parts": [{"action": "Tap", "of": "This"}, {"action": "Life", "amount": 1}]
        },
        "produces": {"colors": [], "amount": 0},
    }
    text = "{T}, Pay 1 life: Add one mana of any type that a land you control could produce."
    cards = Cards({name: {"faces": [{"name": name, "abilities": [mana_ability]}]}}, {})
    spell: Json = {"action": "Cast", "player": 0, "card": "Spell", "costs": 0}
    made: Json = {"source": name, "color": "Colorless", "amount": 1}
    trace: list[Json] = [{}, {"taps": [name], "mana": [made | {"restricted": False}]}]

    assert taps(spell, [spell, {"action": "Resolve"}], trace, 0, cards, {name}) == [
        {"card": name, "color": "C", "restricted": False},
    ]
    assert reflected_tap([text]) == text.removesuffix(".")


TAP: Json = {"action": "Tap", "of": "This"}


def mana_of(
    colors: list[str], amount: int, *more: Json, price: str | None = None
) -> Json:
    """A mana ability's facts: its cost is {T}, the parts of `more` and `price`."""
    cost: Json = {"parts": [TAP, *more]}
    if price is not None:
        cost["mana"] = price
    return {
        "kind": "Mana",
        "cost": cost,
        "produces": {"colors": colors, "amount": amount},
    }


@pytest.mark.parametrize(
    ("name", "abilities", "text", "made", "spent", "expected"),
    [
        pytest.param(
            "Crypt of Agadeem",
            [mana_of(["Black"], 1), mana_of([], 0, price="{2}")],
            "{T}: Add {B}.\n"
            "{2}, {T}: Add {B} for each black creature card in your graveyard.",
            [("Black", 1)],
            None,
            {"color": "B", "restricted": False},
            id="no recorded price means the free ability",
        ),
        pytest.param(
            "Nykthos, Shrine to Nyx",
            [mana_of(["Colorless"], 1), mana_of([], 0, price="{2}")],
            "{T}: Add {C}.\n{2}, {T}: Choose a color. Add an amount of mana of that color "
            "equal to your devotion to that color.",
            [("White", 1)],
            [0, 1, 0, 0, 0, 1],
            {
                "ability": "{2}, {T}: Choose a color",
                "colors": "W",
                "spent": [0, 1, 0, 0, 0, 1],
            },
            id="a color chosen as the ability resolves",
        ),
        pytest.param(
            "Nyx Lotus",
            [mana_of([], 0)],
            "{T}: Choose a color. Add an amount of mana of that color equal to your "
            "devotion to that color.",
            [("Blue", 3)],
            None,
            {"ability": "{T}: Choose a color", "colors": "U"},
            id="a color chosen for a free tap",
        ),
        pytest.param(
            "Tarnation Vista",
            [mana_of([], 0), mana_of([], 0, price="{1}")],
            "{T}: Add one mana of the chosen color.\n"
            "{1}, {T}: For each color among monocolored permanents you control, "
            "add one mana of that color.",
            [("White", 1), ("Black", 1)],
            [1, 0, 0, 0, 0, 0],
            {
                "ability": "{1}, {T}: For each color among",
                "colors": "W B",
                "spent": [1, 0, 0, 0, 0, 0],
            },
            id="a priced tap that counts colors",
        ),
        pytest.param(
            "Bloom Tender",
            [mana_of([], 0)],
            "Vivid — {T}: For each color among permanents you control, add one mana of "
            "that color.",
            [("Black", 1), ("Green", 1)],
            None,
            {"ability": "{T}: For each color among", "colors": "B G"},
            id="one mana of each of several colors",
        ),
        pytest.param(
            "Havenwood Battleground",
            [
                mana_of(["Green"], 1),
                mana_of(["Green"], 2, SACRIFICE),
            ],
            "{T}: Add {G}.\n{T}, Sacrifice this land: Add {G}{G}.",
            [("Green", 2)],
            None,
            {"color": "G", "restricted": False, "units": 2},
            id="an amount that a grant or a sacrifice makes",
        ),
    ],
)
def test_a_cast_replays_the_ability_that_made_the_recorded_mana(
    name: str,
    abilities: list[Json],
    text: str,
    made: list[tuple[str, int]],
    spent: list[int] | None,
    expected: Json,
) -> None:
    grant = {"name": "Find the Path", "grants": [mana_of(["Green"], 2)]}
    cards = Cards(
        {
            name: {"faces": [{"name": name, "abilities": abilities}]},
            "Find the Path": {"faces": [grant]},
        },
        {name: text},
    )
    spell: Json = {"action": "Cast", "player": 0, "card": "Spell", "costs": 0}
    after: Json = {
        "taps": [name],
        "mana": [
            {"source": name, "color": color, "amount": amount, "restricted": False}
            for color, amount in made
        ],
    }
    if spent is not None:
        after["tap_payments"] = [{"tap": 0, "spent": spent}]
        for m in cast(list[Json], after["mana"]):
            m["tap"] = 0
    trace: list[Json] = [{}, after]
    replayed = taps(spell, [spell, {"action": "Resolve"}], trace, 0, cards, {name})
    assert replayed == [{"card": name, **expected}]


def test_a_tap_that_pays_life_comes_before_the_priced_tap_that_spends_it() -> None:
    # Ramunap Ruins' {R}, made by paying 1 life, pays Graven Cairns' {B/R}.
    tap = [{"action": "Tap", "of": "This"}]
    selector = "{B/R}, {T}: Add {B}{B}, {B}{R}, or {R}{R}"
    cairns = {
        "kind": "Mana",
        "cost": {"mana": "{B/R}", "parts": tap},
        "produces": {"colors": [], "amount": 0},
    }
    ruins = {
        "kind": "Mana",
        "cost": {"parts": [*tap, {"action": "Life", "amount": 1}]},
        "produces": {"colors": ["Red"], "amount": 1},
    }
    cards = Cards(
        {
            name: {"faces": [{"name": name, "abilities": [ability]}]}
            for name, ability in [("Graven Cairns", cairns), ("Ramunap Ruins", ruins)]
        },
        {"Graven Cairns": f"{selector}."},
    )
    cast: Json = {"action": "Cast", "player": 0, "card": "Spell", "costs": 0}
    red = {"color": "Red", "restricted": False}
    trace: list[Json] = [
        {},
        {
            "taps": ["Ramunap Ruins", "Graven Cairns"],
            "tap_payments": [{"tap": 1, "spent": [0, 0, 0, 1, 0, 0]}],
            "mana": [
                {"source": "Ramunap Ruins", "tap": 0, "amount": 1, **red},
                {"source": "Graven Cairns", "tap": 1, "amount": 2, **red},
            ],
        },
    ]
    taps = forge.taps(cast, [cast, {"action": "Resolve"}], trace, 0, cards, set())
    assert taps == [
        {"card": "Ramunap Ruins", "color": "R", "restricted": False},
        {
            "card": "Graven Cairns",
            "ability": selector,
            "colors": "R R",
            "spent": [0, 0, 0, 1, 0, 0],
        },
    ]


def test_a_priced_tap_paid_from_hand_activates_the_hand_card_first() -> None:
    # Simian Spirit Guide's {R}, made by exiling it from hand, pays Azorius Signet's {1}.
    tap = [{"action": "Tap", "of": "This"}]
    selector = "{1}, {T}: Add {W}{U}"
    signet = {
        "kind": "Mana",
        "cost": {"mana": "{1}", "parts": tap},
        "produces": {"colors": ["White", "Blue"], "amount": 2},
    }
    exile = {"parts": [{"action": "Exile", "of": "This"}]}
    guide = {
        "kind": "Mana",
        "cost": exile,
        "produces": {"colors": ["Red"], "amount": 1},
    }
    cards = Cards(
        {
            "Azorius Signet": {
                "faces": [{"name": "Azorius Signet", "abilities": [signet]}]
            },
            "Simian Spirit Guide": {
                "faces": [{"name": "Simian Spirit Guide", "abilities": [guide]}]
            },
        },
        {"Azorius Signet": f"{selector}."},
    )
    made = [
        {"source": "Simian Spirit Guide", "color": "Red", "amount": 1},
        {"source": "Azorius Signet", "tap": 0, "color": "White", "amount": 1},
        {"source": "Azorius Signet", "tap": 0, "color": "Blue", "amount": 1},
    ]
    sambar: Json = {"action": "Cast", "player": 0, "card": "Wetland Sambar", "costs": 0}
    trace: list[Json] = [
        {},
        {
            "taps": ["Azorius Signet"],
            "tap_payments": [{"tap": 0, "spent": [0, 0, 0, 1, 0, 0]}],
            "mana": [{**m, "restricted": False} for m in made],
        },
    ]
    actions: list[Json] = [sambar, {"action": "Resolve"}]
    assert forge.taps(sambar, actions, trace, 0, cards, set()) == [
        {"card": "Simian Spirit Guide", "hand": True},
        {
            "card": "Azorius Signet",
            "ability": selector,
            "colors": "W U",
            "spent": [0, 0, 0, 1, 0, 0],
        },
    ]
    # Spent on the spell itself, the Guide's mana is left to Forge's AI, as before.
    del trace[1]["tap_payments"]
    assert {"card": "Simian Spirit Guide", "hand": True} not in forge.taps(
        sambar, actions, trace, 0, cards, set()
    )


def test_a_triggered_mana_ability_does_not_hide_a_gained_land_color() -> None:
    # Yavimaya lets Plains tap for green and Mana Flare adds another green.
    white_tap = {
        "kind": "Mana",
        "cost": {"parts": [{"action": "Tap", "of": "This"}]},
        "produces": {"colors": ["White"], "amount": 1},
    }
    yavimaya = {"kind": "Static", "changes_land_types": True}
    cards = Cards(
        {
            "Plains": {"faces": [{"name": "Plains", "abilities": [white_tap]}]},
            "Yavimaya": {"faces": [{"name": "Yavimaya", "abilities": [yavimaya]}]},
        }
    )
    spell: Json = {"action": "Cast", "player": 0, "card": "Spell", "costs": 0}
    actions: list[Json] = [spell, {"action": "Resolve"}]
    made = {"source": "Plains", "color": "Green", "amount": 1, "restricted": False}
    trace: list[Json] = [{}, {"taps": ["Plains"], "mana": [made, made]}]
    assert forge.taps(spell, actions, trace, 0, cards, {"Plains"}) == [
        {"card": "Plains", "color": "G", "restricted": False}
    ]


def test_a_land_with_no_recorded_price_taps_for_its_gained_land_type() -> None:
    # Under Yavimaya, Cradle of Growth, Talon Gates of Madara is a Forest. Its {G} matches the
    # text of "{1}, {T}: Add one mana of any color", but the trace records no price for the
    # tap, so the land tapped as a Forest and the export names the color instead.
    tap = [{"action": "Tap", "of": "This"}]
    selector = "{1}, {T}: Add one mana of any color"
    gates = [
        {
            "kind": "Mana",
            "cost": {"parts": tap},
            "produces": {"colors": ["Colorless"], "amount": 1},
        },
        {
            "kind": "Mana",
            "cost": {"mana": "{1}", "parts": tap},
            "produces": {
                "colors": ["White", "Blue", "Black", "Red", "Green"],
                "amount": 1,
            },
        },
    ]
    yavimaya = [{"kind": "Static", "changes_land_types": True}]
    cards = Cards(
        {
            "Gates": {"faces": [{"name": "Gates", "abilities": gates}]},
            "Yavimaya": {"faces": [{"name": "Yavimaya", "abilities": yavimaya}]},
        },
        {"Gates": f"{{T}}: Add {{C}}.\n{selector}."},
    )
    spell: Json = {"action": "Cast", "player": 0, "card": "Spell", "costs": 0}
    actions: list[Json] = [spell, {"action": "Resolve"}]
    made = {"source": "Gates", "color": "Green", "amount": 1, "restricted": False}
    trace: list[Json] = [{}, {"taps": ["Gates"], "mana": [made]}]
    assert forge.taps(spell, actions, trace, 0, cards, {"Gates"}) == [
        {"card": "Gates", "color": "G", "restricted": False}
    ]
    # With the price recorded, the priced ability is replayed.
    priced: list[Json] = [
        {},
        {
            "taps": ["Gates"],
            "tap_payments": [{"tap": 0, "spent": [0, 0, 0, 0, 1, 0]}],
            "mana": [{**made, "tap": 0}],
        },
    ]
    assert forge.taps(spell, actions, priced, 0, cards, {"Gates"}) == [
        {
            "card": "Gates",
            "ability": selector,
            "colors": "G",
            "spent": [0, 0, 0, 0, 1, 0],
        }
    ]


def test_a_four_seat_commander_game_seats_every_player_with_their_commander() -> None:
    scenario = commander_pod()
    assert scenario["players"] == 4
    state = lines(scenario["state"])
    assert [state[f"p{seat}life"] for seat in range(4)] == ["40"] * 4
    # A commander that starts in the command zone, and one that starts on the battlefield,
    # are flagged for GameState; the library holds neither.
    assert state["p1command"] == "Runeclaw Bear|IsCommander"
    assert "p0command" not in state
    assert state["p0battlefield"] == "Grizzly Bears|NoETBTrigs|IsCommander"
    assert state["p3library"] == "Island;Island"


def test_commander_tax_and_commander_damage_are_set_up_outside_game_state() -> None:
    scenario = commander_pod()
    # Seat 1 has cast its commander twice, and seat 2 has taken 20 damage from seat 0's.
    assert scenario["commander"] == {"casts": [0, 2, 0, 0], "damage": [[2, 0, 20]]}


def test_a_two_player_game_has_no_commander_setup() -> None:
    assert "commander" not in exported()["Jace, Vryn's Prodigy"]
    assert exported()["Jace, Vryn's Prodigy"]["players"] == 2


def test_each_attacker_names_its_target_in_a_multiplayer_game() -> None:
    attackers = [
        s
        for s in steps(commander_pod())
        if s.get("kind") in ("Attacker", "AttackTarget")
    ]
    assert [s["kind"] for s in attackers] == ["Attacker", "AttackTarget"]
    assert attackers[1]["pick"] == {"pick": "Player", "player": 2}


def test_a_defending_player_pick_is_kept_with_more_than_one_opponent() -> None:
    entry = json.loads(COMMANDER_FIXTURE.read_text())[0]
    entry["trace"][0]["forced"][1]["pick"] = {"pick": "DefendingPlayer"}
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    assert [s["kind"] for s in steps(scenarios[0]) if s["op"] == "answer"] == [
        "Attacker",
        "AttackTarget",
    ]


def test_the_final_state_vellum_reached_is_passed_to_the_harness() -> None:
    final = cast(Json, commander_pod()["final"])
    seats = cast(list[Json], final["players"])
    assert [s["left"] for s in seats] == [False, False, True, False]
    assert seats[2]["commander_damage"] == [{"commander": 0, "damage": 22}]


def test_a_spell_resolving_into_the_command_zone_question_is_resolved_first() -> None:
    """Vellum goes from a cast straight to the question whether to move a commander to the
    command zone (CR 903.9b) when no player could do anything but pass, so Forge, still holding
    the spell, resolves it first. Another question after a cast, such as the order of the cast
    triggers, resolves nothing."""
    before: Json = {"turn": 1, "step": "PrecombatMain", "kind": "Priority", "stack": []}
    spell = {"name": "Unsubstantiate", "spell": True, "controller": 1}
    asked: Json = {
        **before,
        "kind": "YesNo",
        "purpose": "command-zone",
        "stack": [spell],
        "taps": ["Island", "Island"],
    }
    assert resolve_after_cast(before, asked) == {"op": "resolve", "stack": 1}
    assert resolve_after_cast(before, {**asked, "purpose": "trigger-order"}) is None
    assert resolve_after_cast(before, {**asked, "taps": []}) is None


def test_mana_floating_from_an_earlier_payment_is_forges_to_spend() -> None:
    """Lion's Eye Diamond's three green mana floats while Purphoros's `{2}{R}` is paid with
    lands: Forge's AI may spend the green instead, so the pool it leaves is not Vellum's.
    """

    def position(step: str, mana: list[dict[str, object]]) -> dict[str, object]:
        return {
            "turn": 3,
            "step": step,
            "taps": ["Plateau"] if mana else [],
            "mana": mana,
        }

    def made(color: str, amount: int) -> dict[str, object]:
        return {"source": "x", "color": color, "amount": amount, "restricted": False}

    actions: list[dict[str, object]] = [
        {"action": "Activate"},
        {"action": "Activate"},
        {"action": "Resolve"},
    ]
    paid = [made("Red", 1), made("Colorless", 1)]
    same_step = [
        position("PrecombatMain", []),
        position("PrecombatMain", [made("Green", 3)]),
        position("PrecombatMain", paid),
        position("PrecombatMain", []),
    ]
    earlier_step = (
        same_step[:1] + [position("Upkeep", [made("Green", 3)])] + same_step[2:]
    )
    assert floating_mana(actions, same_step, 1) is True
    assert floating_mana(actions, earlier_step, 1) is False


def test_mana_left_over_from_two_colors_is_forges_to_choose() -> None:
    """Under Mana Flare, a Swamp and Cavern of Souls make {B}{B}{R}{R} for a {2}{B} creature.
    The taps choose Vellum's payment plan, but Forge may leave {B} where Vellum left {R}, so
    only an assertion of an empty pool is compared.
    """

    def made(source: str, color: str, restricted: bool) -> Json:
        return {"source": source, "color": color, "restricted": restricted}

    def pool(player: int, red: int) -> Json:
        amounts = [0, 0, 0, red, 0, 0]
        assertion = {"assert": "ManaPool", "player": player, "amounts": amounts}
        return {"action": "Assert", "assertion": assertion}

    entry = next(e for e in dumped() if e["card"] == "Jace, Vryn's Prodigy")
    mana = [
        made("Swamp", "Black", False) | {"amount": 2},
        made("Cavern of Souls", "Red", True),
        made("Cavern of Souls", "Red", False),
    ]
    entry = entry | {
        "actions": [
            {
                "action": "Cast",
                "player": 0,
                "card": "Hired Blade",
                "face": 0,
                "costs": 0,
            },
            {
                "action": "Answer",
                "player": 0,
                "kind": "PaymentPlan",
                "pick": {"pick": "Plan", "i": 1},
            },
            {
                "action": "Cast",
                "player": 1,
                "card": "Counterspell",
                "face": 0,
                "costs": 0,
            },
            pool(0, 1),
            pool(1, 0),
        ],
        "trace": [
            {"taps": [], "flips": []},
            {"taps": [], "flips": []},
            {"taps": ["Swamp", "Cavern of Souls"], "mana": mana, "flips": []},
            {"taps": ["Island"], "mana": [made("Island", "Blue", False)], "flips": []},
            {"taps": [], "flips": []},
            {"taps": [], "flips": []},
        ],
        "cards": {
            "Cavern of Souls": {
                "faces": [
                    {
                        "name": "Cavern of Souls",
                        "abilities": [
                            {
                                "kind": "Mana",
                                "cost": TAP_COST,
                                "restricted": True,
                                "produces": {"colors": ["Red"], "amount": 1},
                            }
                        ],
                    }
                ]
            }
        },
    }
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    checked = [
        cast(Json, s["assertion"])["player"]
        for s in steps(scenarios[0])
        if s["op"] == "assert"
    ]
    assert checked == [1]


TAP_COST = {"parts": [{"action": "Tap", "of": "This"}]}
TAP_LAND: Json = {
    "Made-Up Land": {
        "faces": [
            {
                "name": "Made-Up Land",
                "abilities": [
                    {
                        "index": "Own 0",
                        "kind": "Mana",
                        "cost": TAP_COST,
                        "produces": {"colors": ["White"], "amount": 1},
                    },
                    {
                        "index": "Own 1",
                        "kind": "Activated",
                        "cost": TAP_COST,
                    },
                ],
            }
        ]
    }
}
TAP_LAND_ORACLE = {
    "Made-Up Land": "{T}: Add {W}.\n{T}: Return target legendary creature to its "
    "owner's hand."
}


def test_a_tap_ability_is_not_confused_with_the_same_cost_mana_ability() -> None:
    # Both paragraphs start "{T}:", but only the second is the nonmana ability.
    cards = Cards(TAP_LAND, TAP_LAND_ORACLE)
    assert (
        forge.ability_selector(cards, "Made-Up Land", "Own", 1)
        == "Return target legendary"
    )
    assert forge.ability_selector(cards, "Made-Up Land", "Own", 0) == "{T}: Add {W}"


def test_a_three_color_lands_tap_names_the_color_vellum_made() -> None:
    # Left to the harness, Mystic Monastery makes the first color the cost could use, and
    # Forge's AI then taps a further source for Pit Fight and leaves mana floating.
    monastery = "Mystic Monastery"
    cards = Cards(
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
    action: Json = {"action": "Cast", "player": 0, "card": "Pit Fight"}
    trace: list[Json] = [
        {},
        {
            "taps": [monastery],
            "mana": [
                {"source": monastery, "color": "Red", "amount": 1, "restricted": False}
            ],
        },
    ]

    assert taps(action, [action], trace, 0, cards, {monastery}) == [
        {"card": monastery, "color": "R", "restricted": False}
    ]


def test_a_painlands_tap_names_the_color_vellum_made() -> None:
    # The damage sentence follows the colors, and without the color Forge taps Brushland
    # for {C}, which deals no damage.
    brushland = "Brushland"
    tap_cost = {"parts": [{"action": "Tap", "of": "This"}]}
    cards = Cards(
        {
            brushland: {
                "faces": [
                    {
                        "name": brushland,
                        "abilities": [
                            {
                                "kind": "Mana",
                                "cost": tap_cost,
                                "produces": {"colors": colors, "amount": 1},
                            }
                            for colors in (["Colorless"], ["White", "Green"])
                        ],
                    }
                ]
            }
        },
        {
            brushland: "{T}: Add {C}.\n{T}: Add {G} or {W}. This land deals 1 damage "
            "to you."
        },
    )
    action: Json = {"action": "Cast", "player": 0, "card": "Wetland Sambar"}
    trace: list[Json] = [
        {},
        {
            "taps": [brushland],
            "mana": [
                {
                    "source": brushland,
                    "color": "White",
                    "amount": 1,
                    "restricted": False,
                }
            ],
        },
    ]

    assert taps(action, [action], trace, 0, cards, {brushland}) == [
        {"card": brushland, "color": "W", "restricted": False}
    ]


def test_an_attach_ability_usable_at_any_time_is_not_taken_for_equip() -> None:
    # Cranial Plating's "{B}{B}: Attach" has no timing limit, so it isn't equip
    # (CR 702.6a), and Forge's description of its "Equip {1}" says "Attach" too.
    attach: Json = {
        "kind": "Activated",
        "instructions": [{"kind": "Attach", "objects": "This"}],
    }
    plating = "Cranial Plating"
    cards = Cards(
        {
            plating: {
                "faces": [
                    {
                        "name": plating,
                        "abilities": [
                            attach
                            | {
                                "index": "Own 0",
                                "cost": {"mana": "{B}{B}"},
                                "any_time": True,
                            },
                            attach | {"index": "Own 1", "cost": {"mana": "{1}"}},
                        ],
                    }
                ]
            }
        },
        {
            plating: "{B}{B}: Attach this Equipment to target creature you control."
            "\nEquip {1}"
        },
    )

    selectors = [
        activate_step(
            cards,
            {
                "action": "Activate",
                "player": 0,
                "card": plating,
                "ability": {"Own": index},
            },
        )["ability"]
        for index in (0, 1)
    ]

    assert selectors == ["{B}{B}:", "Equip"]


def test_a_crewing_creature_is_not_also_tapped_for_mana() -> None:
    # The trace's taps list the creature that crewed, and Dawnhart Rejuvenator has a mana
    # ability, so the harness would tap it for mana and have nothing left to crew with.
    pick = {"pick": "Card", "card": "Dawnhart Rejuvenator"}
    paying: Json = {"op": "activate", "player": 0, "taps": ["Dawnhart Rejuvenator"]}
    answer: Json = {"action": "Answer", "player": 0, "pick": pick}
    assert record_payment_pick(paying, answer, "crew")
    assert paying["crew"] == [pick]
    assert paying["taps"] == []


def test_a_waterbend_cost_left_to_mana_is_paid_after_the_answer() -> None:
    actions: list[Json] = [
        {"action": "Activate"},
        {"action": "Answer", "kind": "ManaPayment", "pick": {"pick": "Done"}},
        {"action": "Resolve"},
    ]
    assert payment_position(actions, [{}, {}, {"taps": ["Great Furnace"]}], 0) == 2


def test_forge_taps_every_source_of_a_waterbend_payment() -> None:
    # Vellum is asked for one permanent at a time, and each answer's position has only the
    # taps made since the one before. Left without the lands, Forge's AI paid with one that
    # a later spell needed.
    geyser = "Geyser Leaper"
    pick = {"pick": "Card", "card": geyser}
    actions: list[Json] = [
        {"action": "Activate", "player": 0, "card": geyser},
        {"action": "Answer", "kind": "ManaPayment", "pick": pick},
        {"action": "Answer", "kind": "ManaPayment", "pick": {"pick": "Done"}},
        {"action": "Resolve"},
    ]
    red: Json = {"source": "Great Furnace", "color": "Red", "tap": 0}
    trace: list[Json] = [
        {"taps": []},
        {"taps": [], "purpose": "waterbend"},
        {"taps": [geyser], "purpose": "waterbend"},
        {"taps": ["Great Furnace"], "mana": [red], "purpose": "priority"},
    ]
    paying = paying_position(actions, trace, 0)
    assert paying is not None
    assert paying[1]["taps"] == ["Great Furnace"]
    assert paying[1]["mana"] == [red]


def test_forge_taps_a_land_whose_mana_is_only_its_chosen_type() -> None:
    passage: Json = {"faces": [{"name": "Passage", "abilities": []}]}
    cards = Cards({"Passage": passage}, {"Passage": "This land is the chosen type."})
    spell: Json = {"action": "Cast", "player": 0, "card": "Elk", "costs": 0}
    green: Json = {"source": "Passage", "color": "Green", "amount": 1}
    green["restricted"] = False
    trace: list[Json] = [{"taps": []}, {"taps": ["Passage"], "mana": [green]}]
    assert taps(
        spell, [spell, {"action": "Resolve"}], trace, 0, cards, {"Passage"}
    ) == [{"card": "Passage", "color": "G", "restricted": False}]


def test_forge_replays_a_sacrifice_that_made_mana_of_any_color() -> None:
    # A land like Archaeological Dig has {T}: Add {C} and {T}, Sacrifice: any color, so
    # white mana from it says it was sacrificed.
    tap: Json = {"action": "Tap", "of": "This"}
    sacrifice: Json = {"action": "Sacrifice", "of": "This"}
    colors = ["White", "Blue", "Black", "Red", "Green"]
    dig: Json = {
        "faces": [
            {
                "name": "Dig",
                "abilities": [
                    {
                        "kind": "Mana",
                        "cost": {"parts": [tap]},
                        "produces": {"colors": ["Colorless"], "amount": 1},
                    },
                    {
                        "kind": "Mana",
                        "cost": {"parts": [tap, sacrifice]},
                        "produces": {"colors": colors, "amount": 1},
                    },
                ],
            }
        ]
    }
    action: Json = {"action": "Cast", "player": 0, "card": "Elk", "costs": 0}
    white: Json = {"source": "Dig", "color": "White", "amount": 1, "restricted": False}
    trace: list[Json] = [{"taps": []}, {"taps": ["Dig"], "mana": [white]}]
    assert taps(
        action, [action, {"action": "Resolve"}], trace, 0, Cards({"Dig": dig}), set()
    ) == [
        {
            "card": "Dig",
            "color": "W",
            "restricted": False,
            "amount": 1,
            "sacrifice": True,
        }
    ]


def chosen(action: str, zone: str) -> Json:
    return {"action": action, "of": "Chosen", "zone": zone, "count": 1}


def chosen_cost_cards(*abilities: tuple[Json, str]) -> Cards:
    """A made-up card with one activated ability for each cost part and Oracle paragraph."""
    described: dict[str, object] = {
        "Made-Up Altar": {
            "faces": [
                {
                    "name": "Made-Up Altar",
                    "abilities": [
                        {
                            "index": f"Own {i}",
                            "kind": "Activated",
                            "cost": {"parts": [part]},
                        }
                        for i, (part, _) in enumerate(abilities)
                    ],
                }
            ]
        }
    }
    return Cards(described, {"Made-Up Altar": "\n".join(p for _, p in abilities)})


@pytest.mark.parametrize(
    ("part", "paragraph", "selected"),
    [
        (
            chosen("Sacrifice", "Battlefield"),
            "Sacrifice a creature: Draw a card.",
            "Draw a card",
        ),
        (
            chosen("Discard", "Hand"),
            "Discard a card: Draw a card.",
            "Draw a card",
        ),
        (
            chosen("Exile", "Graveyard"),
            "Exile a card from your graveyard: You gain 1 life.",
            "You gain 1",
        ),
    ],
)
def test_a_cost_of_a_chosen_object_selects_its_ability(
    part: Json, paragraph: str, selected: str
) -> None:
    cards = chosen_cost_cards((part, paragraph))
    assert forge.ability_selector(cards, "Made-Up Altar", "Own", 0) == selected


def test_abilities_with_the_same_opening_cost_words_are_told_apart() -> None:
    sacrifice = chosen("Sacrifice", "Battlefield")
    cards = chosen_cost_cards(
        (sacrifice, "Sacrifice a creature: Draw a card."),
        (sacrifice, "Sacrifice a land: Draw a card."),
    )
    assert [
        forge.ability_selector(cards, "Made-Up Altar", "Own", i) for i in (0, 1)
    ] == ["Sacrifice a creature:", "Sacrifice a land:"]


def test_landcycling_is_selected_by_its_keyword() -> None:
    cycling: Json = {
        "index": "Own 0",
        "kind": "Activated",
        "cost": {"mana": "{1}", "parts": [{"action": "Discard", "of": "This"}]},
        "instructions": [{"kind": "Search"}],
    }
    described: dict[str, object] = {
        "Made-Up Elk": {"faces": [{"name": "Made-Up Elk", "abilities": [cycling]}]}
    }
    oracle = {"Made-Up Elk": "Basic landcycling {1} ({1}, Discard this card: Search.)"}
    cards = Cards(described, oracle)
    selector = forge.ability_selector(cards, "Made-Up Elk", "Own", 0)
    assert selector == "Basic landcycling"


@pytest.mark.parametrize(
    ("purpose", "key"),
    [
        ("sacrifice", "sacrifice-cost"),
        ("discard", "discard-cost"),
        ("exile-cost", "exile-cost"),
    ],
)
def test_the_object_vellum_paid_is_put_on_the_activation(
    purpose: str, key: str
) -> None:
    pick: Json = {"pick": "Card", "card": "Island"}
    answer: Json = {"action": "Answer", "player": 0, "pick": pick}
    paying: Json = {"op": "activate", "player": 0, "ability": "Draw", "discards": 1}
    assert record_payment_pick(paying, answer, purpose)
    assert paying[key] == [pick]
    # A later discard is the resolving ability's, not the cost's.
    if purpose == "discard":
        assert not record_payment_pick(paying, answer, purpose)


@pytest.mark.parametrize(
    ("purpose", "resolves"),
    [
        ("modes", True),
        ("learn", False),
        ("anchor", False),
        ("form", False),
        ("may-pay-either", False),
        ("exiled-piles", False),
        ("create-token-kind", False),
        ("card-to-copy", False),
        ("door", False),
        ("one-of", False),
        ("vote", False),
        ("pay-any-life", False),
        ("read-ahead", False),
        ("add-counter-kind", False),
        ("name-position", False),
        ("choose-keyword", False),
    ],
)
def test_a_choice_asked_inside_a_resolution_adds_no_resolve(
    purpose: str, resolves: bool
) -> None:
    # A Siege asks its anchor word while the Resolve before the answer resolves it.
    here: Json = {"turn": 1, "step": "PrecombatMain"}
    spell: Json = {"name": "Hollowmurk Siege", "spell": True}
    before = here | {"kind": "Mode", "purpose": purpose, "stack": [spell]}
    after = here | {"kind": "Priority", "stack": []}
    assert (resolve_after_choice(before, after) is not None) == resolves


def test_a_beheld_card_is_left_to_forge() -> None:
    paying: Json = {"op": "cast", "player": 0}
    answer: Json = {
        "action": "Answer",
        "player": 0,
        "kind": "ChooseObject",
        "pick": {"pick": "Card", "card": "Dragon Hatchling"},
    }
    assert record_payment_pick(paying, answer, "behold")
    assert paying == {"op": "cast", "player": 0}


def test_the_card_a_cost_beholds_and_exiles_is_scripted() -> None:
    paying: Json = {"op": "cast", "player": 0, "behold": []}
    pick: Json = {"pick": "Card", "card": "Llanowar Elves"}
    answer: Json = {
        "action": "Answer",
        "player": 0,
        "kind": "ChooseObject",
        "pick": pick,
    }
    assert record_payment_pick(paying, answer, "behold")
    assert paying == {"op": "cast", "player": 0, "behold": [pick]}


def test_a_land_that_gains_types_is_not_sacrificed_for_their_mana() -> None:
    # Yavimaya makes Archaeological Dig a Forest, so its {G} needs no sacrifice.
    tap: Json = {"action": "Tap", "of": "This"}
    sacrifice: Json = {"action": "Sacrifice", "of": "This"}
    colors = ["White", "Blue", "Black", "Red", "Green"]
    cards = Cards(
        {
            "Dig": {
                "faces": [
                    {
                        "name": "Dig",
                        "abilities": [
                            {
                                "kind": "Mana",
                                "cost": {"parts": parts},
                                "produces": {"colors": made, "amount": 1},
                            }
                            for parts, made in (
                                ([tap], ["Colorless"]),
                                ([tap, sacrifice], colors),
                            )
                        ],
                    }
                ]
            },
            "Yavimaya": {
                "faces": [
                    {
                        "name": "Yavimaya",
                        "abilities": [{"kind": "Static", "changes_land_types": True}],
                    }
                ]
            },
        }
    )
    cast_spell: Json = {"action": "Cast", "player": 0, "card": "Bear"}
    actions: list[Json] = [cast_spell, {"action": "Resolve"}]
    trace: list[Json] = [
        {},
        {
            "taps": ["Dig"],
            "mana": [
                {"source": "Dig", "color": "Green", "amount": 1, "restricted": False}
            ],
        },
    ]
    assert forge.taps(cast_spell, actions, trace, 0, cards, {"Dig"}) == [
        {"card": "Dig", "color": "G", "restricted": False}
    ]


def test_forge_replays_a_sacrifice_that_made_two_colors_at_once() -> None:
    ditch: Json = {
        "faces": [{"name": "Ditch", "abilities": [{"kind": "Mana"}, {"kind": "Mana"}]}]
    }
    oracle = "{T}: Add {W}.\n{T}, Sacrifice this land: Add {G}{U}."
    cards = Cards({"Ditch": ditch}, {"Ditch": oracle})
    spell: Json = {"action": "Cast", "player": 0, "card": "Elk", "costs": 0}
    blue: Json = {"source": "Ditch", "color": "Blue", "amount": 1, "restricted": False}
    made: list[Json] = [blue, {**blue, "color": "Green"}]
    trace: list[Json] = [{"taps": []}, {"taps": ["Ditch"], "mana": made}]
    assert forge.taps(
        spell, [spell, {"action": "Resolve"}], trace, 0, cards, set()
    ) == [{"card": "Ditch", "ability": ": Add {G}{U}", "colors": "U G"}]


@pytest.mark.parametrize(
    "card",
    [
        # Miracle is no optional cost of the spell Forge offers.
        "Sister Repentia",
        # Forge's script puts the counters without asking the "you may".
        "Mighty Emergence",
        # A death trigger takes its target on the way to an advance to the next turn.
        "Goblin Assault Team",
        # Forge says "this artifact" where the Oracle text says the card's name.
        "Omni-Cheese Pizza",
        # The scenario ends with the spell's target still to be chosen.
        "Spectacle Mage",
        # Unkicked, yet Forge wants a target for what only a kicked Probe does.
        "Probe",
        # Vellum's "done" with nothing to tap, where Forge asks no convoke question.
        "Siege Wurm",
    ],
)
def test_forge_replays_what_vellum_played(
    card: str, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    replays = json.loads(
        (Path(__file__).parent / "fixtures" / "forge-replays.json").read_text()
    )
    [scenario] = [s for s in replays if s["card"] == card]
    result = played_in_forge(scenario, tmp_path, monkeypatch)
    assert result["status"] == "pass", result


def test_a_madness_answer_after_a_pass_adds_no_resolve() -> None:
    # The pass already resolves the madness trigger, and Forge asks as it resolves.
    entry = dumped()[0]
    passed = {"pick": "Pass"}
    yes = {"pick": "Yes"}
    entry["actions"] = [
        {"action": "Answer", "kind": "Priority", "player": 0, "pick": passed},
        {"action": "Answer", "kind": "YesNo", "player": 0, "pick": yes},
    ]
    entry["trace"] = [
        {"kind": "Priority", "purpose": "priority", "flips": []},
        {"kind": "YesNo", "purpose": "madness", "flips": []},
    ]

    scenarios, skipped = forge.export([entry], card_store.STORE)

    assert skipped == []
    assert [s["op"] for s in steps(scenarios[0])] == ["answer", "answer"]


@pytest.mark.parametrize(
    ("card", "lands", "taps"),
    [
        # With no creatures, Gaea's Cradle's own ability adds nothing, but Yavimaya makes it
        # a Forest.
        (
            "Manalith",
            "Yavimaya, Cradle of Growth;Deserted Temple;Gaea's Cradle",
            [
                {"card": name, "color": "G", "restricted": False}
                for name in (
                    "Yavimaya, Cradle of Growth",
                    "Deserted Temple",
                    "Gaea's Cradle",
                )
            ],
        ),
        # The Forest's tap names no color, so it takes what the recorded taps leave.
        (
            "Jungle Creeper",
            "Snow-Covered Forest;Yavimaya, Cradle of Growth;Urborg, Tomb of Yawgmoth",
            [
                "Snow-Covered Forest",
                *(
                    {"card": name, "color": "B", "restricted": False}
                    for name in (
                        "Yavimaya, Cradle of Growth",
                        "Urborg, Tomb of Yawgmoth",
                    )
                ),
            ],
        ),
    ],
)
def test_forge_taps_for_the_mana_the_game_recorded(
    card: str,
    lands: str,
    taps: list[object],
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    scenario: Json = {
        "card": card,
        "name": "recorded taps",
        "seed": 0,
        "state": "turn=3\nactiveplayer=p0\nactivephase=MAIN1\np0life=20\np1life=20\n"
        f"p0hand={card}\np0battlefield={lands}\np0library=Island\np1library=Island",
        "steps": [
            {
                "op": "cast",
                "player": 0,
                "card": card,
                "taps": taps,
                "turn": 3,
                "phase": "MAIN1",
                "empty_stack": True,
            },
            {"op": "resolve"},
            {
                "op": "assert",
                "assertion": {
                    "assert": "Controls",
                    "player": 0,
                    "card": card,
                    "count": 1,
                },
            },
        ],
    }
    result = played_in_forge(scenario, tmp_path, monkeypatch)
    assert result["status"] == "pass", result


def test_forge_prefers_free_forest_tap_over_pay_life(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    scenario: Json = {
        "card": "Nettletooth Djinn",
        "name": "free forest tap over pay life",
        "seed": 0,
        "state": "turn=3\nactiveplayer=p0\nactivephase=MAIN1\np0life=20\np1life=20\n"
        "p0hand=Nettletooth Djinn\n"
        "p0battlefield=Yavimaya, Cradle of Growth;Nurturing Peatland;Forest;Forest\n"
        "p0library=Island\np1library=Island",
        "steps": [
            {
                "op": "cast",
                "player": 0,
                "card": "Nettletooth Djinn",
                "taps": [
                    {"card": "Nurturing Peatland", "color": "G", "restricted": False},
                    {
                        "card": "Yavimaya, Cradle of Growth",
                        "color": "G",
                        "restricted": False,
                    },
                    {"card": "Forest", "color": "G", "restricted": False},
                    {"card": "Forest", "color": "G", "restricted": False},
                ],
                "turn": 3,
                "phase": "MAIN1",
                "empty_stack": True,
            },
            {"op": "resolve"},
            {
                "op": "assert",
                "assertion": {"assert": "Life", "player": 0, "life": 20},
            },
        ],
    }
    result = played_in_forge(scenario, tmp_path, monkeypatch)
    assert result["status"] == "pass", result


def test_forge_plays_land_from_library_past_graveyard_copy(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    scenario: Json = {
        "card": "Glarb, Calamity's Augur",
        "name": "play land from library with copy in graveyard",
        "seed": 0,
        "state": "turn=3\nactiveplayer=p0\nactivephase=MAIN1\np0life=20\np1life=20\n"
        "p0battlefield=Glarb, Calamity's Augur\n"
        "p0graveyard=Island\n"
        "p0library=Island;Island\np1library=Island",
        "steps": [
            {
                "op": "play_land",
                "player": 0,
                "card": "Island",
                "turn": 3,
                "phase": "MAIN1",
                "empty_stack": True,
            },
            {
                "op": "assert",
                "assertion": {
                    "assert": "Controls",
                    "player": 0,
                    "card": "Island",
                    "count": 1,
                },
            },
        ],
    }
    result = played_in_forge(scenario, tmp_path, monkeypatch)
    assert result["status"] == "pass", result


def test_a_printed_loyalty_of_x_is_none_to_place() -> None:
    """Exporting a set with Nissa, Steward of Elements failed on her printed "X"."""
    name = "Nissa, Steward of Elements"
    assert forge.card_faces(card_store.STORE, [name])[name].loyalty is None


@pytest.mark.parametrize("first", ["Lightning Bolt", "Shock"])
def test_forge_stacks_the_copies_of_two_spells_in_the_order_chosen(
    first: str, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """The scenario asserts the player's life after each copy resolves, and the two copies deal
    different damage, so Forge passes only with the copies in the order Vellum's player chose.
    """
    entries = json.loads(
        (Path(__file__).parent / "fixtures" / "copy-orders.json").read_text()
    )
    [entry] = [e for e in entries if f"copies {first} before" in e["name"]]
    scenarios, skipped = forge.export([entry], card_store.STORE)
    assert skipped == []
    [scenario] = scenarios
    chosen = [s["pick"] for s in steps(scenario) if s.get("purpose") == "copy-order"]
    assert chosen == [{"pick": "Card", "card": first}]
    result = played_in_forge(scenario, tmp_path, monkeypatch)
    assert result["status"] == "pass", result


def test_forge_cannot_tell_which_of_two_like_spells_is_copied_first() -> None:
    entries = json.loads(
        (Path(__file__).parent / "fixtures" / "copy-orders.json").read_text()
    )
    renamed = json.loads(json.dumps(entries[0]).replace("Shock", "Lightning Bolt"))
    scenarios, skipped = forge.export([renamed], card_store.STORE)
    assert scenarios == []
    assert "share a name" in str(skipped)


def test_resolve_cast_before_assert_resolves_silent_cast() -> None:
    from vellum_tools import forge_positions

    steps: list[dict[str, object]] = []
    actions: list[dict[str, object]] = [
        {"action": "Cast"},
        {"action": "Assert"},
    ]
    trace: list[dict[str, object]] = [
        {"kind": "Priority", "stack": [{"name": "Nim Abomination"}]},
        {"kind": "Priority", "stack": [{"name": "Nim Abomination"}]},
    ]
    forge_positions.resolve_cast_before(steps, {"op": "assert"}, actions, trace, 1)
    assert steps == [{"op": "resolve", "stack": 2}]
    # If casting already queued the resolution, the assertion must leave the
    # spell underneath it on the stack.
    forge_positions.resolve_cast_before(steps, {"op": "assert"}, actions, trace, 1)
    assert steps == [{"op": "resolve", "stack": 2}]
    advanced: list[dict[str, object]] = [{"op": "advance", "stack": 0}]
    forge_positions.resolve_cast_before(advanced, {"op": "assert"}, actions, trace, 1)
    assert advanced == [{"op": "advance", "stack": 0}]

    later_phase: list[dict[str, object]] = []
    later_trace: list[dict[str, object]] = [
        {"kind": "Priority", "turn": 2, "step": "Upkeep", "stack": []},
        {"kind": "Priority", "turn": 2, "step": "PrecombatMain", "stack": []},
    ]
    forge_positions.resolve_cast_before(
        later_phase, {"op": "assert"}, actions, later_trace, 1
    )
    assert later_phase == [
        {"op": "resolve", "stack": 1},
        {"op": "advance", "turn": 2, "phase": "MAIN1"},
    ]


@pytest.mark.parametrize(
    ("choice", "purpose", "expected"),
    [
        ("Target", "target", [{"op": "resolve", "stack": 1, "remaining_stack": 0}]),
        ("ChooseUpTo", "look", []),
        ("Mode", "choose-keyword", []),
        ("Attacker", "attack", []),
        ("Blocker", "block", []),
    ],
)
def test_assertion_after_a_spell_resolves_silently(
    choice: str, purpose: str, expected: list[dict[str, object]]
) -> None:
    replay: list[dict[str, object]] = []
    actions: list[dict[str, object]] = [
        {"action": "Cast"},
        {"action": "Answer", "kind": choice},
        {"action": "Assert"},
    ]
    trace: list[dict[str, object]] = [
        {"kind": "Priority", "stack": []},
        {"kind": choice, "purpose": purpose, "stack": [{"name": "Spell"}]},
        {
            "kind": "Priority",
            "stack": [],
            "forced": [{"kind": "TriggerOrder"}] if choice == "Target" else [],
        },
    ]
    forge_positions.resolve_cast_before(replay, {"op": "assert"}, actions, trace, 2)
    assert replay == expected


def test_refuse_sacrifice_x_cast_rejects_mana_value_x_sacrifice() -> None:
    from vellum_tools import card_facts, forge_casting

    cards = card_facts.Cards(
        {},
        {
            "Nahiri's Sacrifice": (
                "As an additional cost to cast this spell, sacrifice an artifact "
                "or creature with mana value X."
            )
        },
    )
    with pytest.raises(card_facts.Unsupported, match="sacrifice cost sets X"):
        forge_casting.refuse_sacrifice_x_cast(
            {"op": "cast", "card": "Nahiri's Sacrifice"}, cards
        )


def test_life_paid_for_mana_is_an_effects_mana_ability() -> None:
    paid = forge.step(
        {"action": "PayLifeForMana", "player": 1, "life": 1, "color": "Colorless"},
        Cards(SAMPLE, ORACLE),
    )
    assert paid == {
        "op": "activate",
        "player": 1,
        "ability": "Pay 1 life: Add {C}",
        "mana": True,
        "from_effect": True,
    }


def test_a_given_equip_ability_is_told_apart_from_the_others() -> None:
    # Gemcutter Buccaneer gives each Treasure two equip abilities (CR 702.6c).
    equip: Json = {
        "kind": "Activated",
        "instructions": [{"kind": "Attach", "objects": "This"}],
    }
    pirate, scimitar = "Gemcutter Buccaneer", "Leonin Scimitar"
    grants: list[Json] = [
        {"kind": "Static"},
        equip | {"cost": {"mana": "{1}"}},
        equip | {"cost": {"mana": "{3}"}},
    ]
    own: list[Json] = [equip | {"index": "Own 1", "cost": {"mana": "{1}"}}]
    cards: Cards = Cards(
        {
            pirate: {"faces": [{"name": pirate, "grants": grants}]},
            scimitar: {"faces": [{"name": scimitar, "abilities": own}]},
        },
        {
            pirate: "Treasures you control are Equipment in addition to their other types "
            'and have "Equipped creature gets +2/+0," equip Pirate {1}, and equip {3}.',
            scimitar: "Equipped creature gets +1/+1.\nEquip {1}",
        },
    )

    def selector(card: str, ability: Json) -> object:
        step: Json = {"action": "Activate", "player": 0, "card": card}
        return activate_step(cards, step | {"ability": ability})["ability"]

    assert selector("Treasure Token", {"Granted": 1}) == "Equip Pirate {1}"
    assert selector("Treasure Token", {"Granted": 2}) == "Equip {3}"
    assert selector(scimitar, {"Own": 1}) == "Equip {1}"


def test_new_targets_chosen_in_a_resolve_need_no_other_resolve() -> None:
    cast: dict[str, object] = {"op": "cast"}
    answer: dict[str, object] = {"op": "answer", "purpose": "retarget"}
    resolving: list[dict[str, object]] = [cast, {"op": "resolve"}, answer]
    assert retargets_as_it_resolves(resolving, "retarget")
    # A spell that resolved as it was cast still has to resolve in Forge.
    assert not retargets_as_it_resolves([cast, answer], "retarget")
    assert not retargets_as_it_resolves(resolving, "target")


def test_a_shared_confluence_draw_is_refused_for_forge() -> None:
    def cast_with(targets: list[int]) -> list[Json]:
        actions: list[Json] = [
            {"action": "Cast", "player": 0, "card": "Wretched Confluence"}
        ]
        for _ in targets:
            actions.append({"action": "Answer", "kind": "Mode", "pick": {"n": 0}})
        for p in targets:
            actions.append(
                {"action": "Answer", "kind": "Target", "pick": {"player": p}}
            )
        return actions

    setup: Json = {"players": [{}]}
    forge_card_bugs.refuse_card_bugs(setup, cast_with([1, 1, 1]), set())
    with pytest.raises(Unsupported, match="Wretched Confluence"):
        forge_card_bugs.refuse_card_bugs(setup, cast_with([0, 1, 1]), set())


def test_a_script_that_ends_mid_payment_is_refused() -> None:
    forge_card_bugs.refuse_unpaid_end([{"kind": "Priority"}])
    with pytest.raises(Unsupported, match="before the mana is paid"):
        forge_card_bugs.refuse_unpaid_end([{"kind": "PaymentPlan"}])


def test_discovering_only_lands_is_refused_for_forge() -> None:
    actions: list[Json] = [
        {"action": "Cast", "player": 0, "card": "Hit the Mother Lode"}
    ]
    setup: Json = {"players": [{"library": ["Island", "Grizzly Bears"]}]}
    forge_card_bugs.refuse_card_bugs(setup, actions, {"Island"})
    setup = {"players": [{"library": ["Island", "Island"]}]}
    with pytest.raises(Unsupported, match="discovers no land"):
        forge_card_bugs.refuse_card_bugs(setup, actions, {"Island"})


def test_a_priced_tap_that_also_pays_life_is_named() -> None:
    stones: Json = {
        "kind": "Mana",
        "cost": {
            "mana": "{1}",
            "parts": [
                {"action": "Tap", "of": "This"},
                {"action": "Life", "amount": 1},
            ],
        },
        "produces": {
            "colors": ["White", "Blue", "Black", "Red", "Green"],
            "amount": 1,
        },
    }
    text = "{1}, {T}, Pay 1 life: Add one mana of any color."
    made: list[Json] = [{"color": "Green", "amount": 1, "restricted": False}]
    assert mana_symbols.priced_made_text([stones], [text], made) == text.removesuffix(
        "."
    )

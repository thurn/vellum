"""Checks for XMage replay prompts at forced choices and step boundaries."""

import pytest

from vellum_tools import xmage_classes
from vellum_tools.card_facts import Cards
from vellum_tools.xmage import Exporter
from vellum_tools.xmage_java import ORDER, Export, Faces, battlefield_card
from vellum_tools.xmage_optional import optional_graveyard_exile
from vellum_tools.xmage_start import entry_choices
from vellum_tools.xmage_take import look_take
from vellum_tools.xmage_trace import Position

Json = dict[str, object]


def replay_writer(name: str, abilities: list[Json]) -> Exporter:
    cards = Cards(
        {name: {"faces": [{"name": name, "abilities": abilities}]}}, {name: ""}
    )
    entry: Json = {
        "setup": {
            "turn": 3,
            "active": 0,
            "step": "PrecombatMain",
            "players": [{"battlefield": [{"card": name}]}, {"battlefield": []}],
        },
        "actions": [],
        "cards": {},
    }
    writer = Exporter(
        entry, Faces({}, {}, {}, {}, cards.oracle), Export(name, "replay", "replay")
    )
    writer.cards = cards
    return writer


@pytest.mark.parametrize(
    ("source", "purpose", "card", "call"),
    [
        (
            "Cavalier of Thorns",
            "arrange",
            "Island",
            "RevealLibraryPickControllerEffect",
        ),
        (
            "Scarscale Ritual",
            "blight",
            "North Pole Patrol",
            ".chooseTarget(Outcome.UnboostCreature,",
        ),
        (
            "Yarok's Fenlurker",
            "choose",
            "Island",
            "opponent.chooseTarget(Outcome.Exile, target,",
        ),
    ],
)
def test_a_forced_pick_xmage_requests_as_a_target_uses_the_target_queue(
    monkeypatch: pytest.MonkeyPatch, source: str, purpose: str, card: str, call: str
) -> None:
    monkeypatch.setattr(
        xmage_classes, "uses", lambda name, code: name == source and code == call
    )
    monkeypatch.setattr(xmage_classes, "reveal_pick_optional", lambda _: False)
    monkeypatch.setattr(xmage_classes, "look_pick_optional", lambda _: False)
    writer = replay_writer(source, [])
    position = Position(
        3,
        "PrecombatMain",
        0,
        "Priority",
        "priority",
        [{"name": source}],
        [],
        [],
        [],
        [],
        [],
        [1, 1],
    )
    writer.trace = [position]
    writer.forced(
        {
            "turn": 3,
            "step": "PrecombatMain",
            "player": 0,
            "kind": "ChooseObject",
            "purpose": purpose,
            "pick": {"pick": "Card", "card": card},
        },
        position,
    )
    assert writer.lines == [f'addTarget(playerA, "{card}");']


def test_a_replay_stops_before_combat_when_the_next_step_copies_a_creature() -> None:
    writer = replay_writer(
        "Helm of the Host",
        [
            {
                "kind": "Triggered",
                "trigger": "Step",
                "trigger_step": "BeginningOfCombat",
                "instructions": [{"kind": "CreateCopies", "objects": "AttachedTo"}],
            }
        ],
    )
    writer.last = (1, ORDER.index("PrecombatMain"))
    writer.stop()
    assert writer.lines == ["setStopAt(1, PhaseStep.PRECOMBAT_MAIN);", "execute();"]


def test_an_unanswered_cleanup_discard_does_not_extend_a_combat_replay() -> None:
    writer = replay_writer("Wear // Tear", [])
    seat: Json = {
        "life": 20,
        "hand": [],
        "battlefield": [],
        "graveyard": [],
        "exile": [],
        "library": [],
    }
    writer.setup.update(seed=0, players=[seat, dict(seat, hand=["Forest"] * 8)])
    writer.actions = [
        {"action": "AdvanceTo", "turn": 3, "step": "BeginningOfCombat"},
        {"action": "Answer", "player": 0, "kind": "Priority", "pick": {"pick": "Pass"}},
        {"action": "Assert", "assertion": {"assert": "Life", "player": 1, "life": 20}},
    ]
    combat: Json = {
        "turn": 3,
        "step": "BeginningOfCombat",
        "decider": 0,
        "kind": "Priority",
        "purpose": "priority",
        "stack": [],
        "flips": [],
        "taps": [],
        "forced": [],
    }
    cleanup = dict(
        combat,
        turn=4,
        step="Cleanup",
        decider=1,
        kind="ChooseObject",
        purpose="cleanup",
    )
    writer.entry["trace"] = [combat, combat, cleanup]

    writer.run()

    assert writer.export.skipped == ["Life: in the middle of a ChooseObject decision"]
    assert writer.lines[-2:] == ["setStopAt(1, PhaseStep.END_COMBAT);", "execute();"]


def test_a_declined_graveyard_exile_is_optional_when_xmage_may_skip_the_prompt(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    source = "Tymaret Calls the Dead"
    calls = {
        "player.chooseUse(Outcome.Exile,",
        "player.choose(outcome, player.getGraveyard(),",
    }
    monkeypatch.setattr(
        xmage_classes, "uses", lambda name, code: name == source and code in calls
    )
    writer = replay_writer(source, [])
    position = Position(
        3,
        "PrecombatMain",
        0,
        "YesNo",
        "choose",
        [{"name": source}],
        [],
        [],
        [],
        [],
        [],
        [0, 0],
    )
    assert optional_graveyard_exile(writer, "playerA", position, source, "No")
    assert writer.lines == [
        'setOptionalChoice(playerA, 1, PhaseStep.PRECOMBAT_MAIN, "No");'
    ]


def test_a_forced_pick_from_a_target_players_library_uses_the_target_queue() -> None:
    source = "Extract"
    writer = replay_writer(source, [])
    writer.cards.oracle[source] = (
        "Search target player's library for a card and exile it. "
        "Then that player shuffles."
    )
    position = Position(
        3,
        "PrecombatMain",
        0,
        "Priority",
        "priority",
        [{"name": source}],
        [],
        [],
        [],
        [],
        [],
        [1, 1],
    )
    writer.trace = [position]
    writer.forced(
        {
            "turn": 3,
            "step": "PrecombatMain",
            "player": 0,
            "kind": "ChooseObject",
            "purpose": "search",
            "pick": {"pick": "Card", "card": "Island"},
        },
        position,
    )
    assert writer.lines == ['addTarget(playerA, "Island");']


@pytest.mark.parametrize("picks", [["Island", "Swamp"], []])
def test_an_opponent_separates_revealed_piles_from_the_choice_queue(
    monkeypatch: pytest.MonkeyPatch, picks: list[str]
) -> None:
    monkeypatch.setattr(xmage_classes, "uses", lambda name, code: False)
    monkeypatch.setattr(xmage_classes, "reveal_pick_optional", lambda _: False)
    monkeypatch.setattr(xmage_classes, "look_pick_optional", lambda _: False)
    source = "Fact or Fiction"
    dig: Json = {"kind": "Dig", "count": 5, "take": "OpponentSeparatesPiles"}
    writer = replay_writer(source, [{"kind": "Spell", "instructions": [dig]}])
    position = Position(
        3,
        "PrecombatMain",
        1,
        "ChooseUpTo",
        "separate-revealed",
        [{"name": source}],
        [],
        [],
        [],
        [],
        [],
        [0, 0],
    )
    for card in [*picks, None]:
        look_take(writer, "playerB", position, card, source)
    assert writer.lines[-1] == "setChoice(playerB, TestPlayer.CHOICE_SKIP);"
    assert all(line.startswith("setChoice(playerB, ") for line in writer.lines)
    assert all(any(card in line for line in writer.lines) for card in picks)


@pytest.mark.parametrize(
    ("name", "text", "commands"),
    [
        (
            "Council of the Absolute",
            "As this creature enters, choose a noncreature, nonland card name.",
            ['setChoice(playerA, "Black Lotus");'],
        ),
        (
            "Lavabrink Venturer",
            "As this creature enters, choose odd or even.",
            [
                'setChoice(playerA, "odd");',
                'clearModeAtStart(playerA, "Lavabrink Venturer");',
            ],
        ),
    ],
)
def test_setup_answers_the_permanents_entry_choices(
    name: str, text: str, commands: list[str]
) -> None:
    assert entry_choices(Cards({}, {name: text}), name, "playerA") == commands


def test_setup_answers_no_choice_that_an_enters_trigger_makes() -> None:
    text = "Flying\nWhen Pol Jamaar enters, choose a creature type. Draw a card."
    assert entry_choices(Cards({}, {"Pol": text}), "Pol", "playerA") == []


def test_scry_answers_before_a_spell_can_offer_a_card_from_hand() -> None:
    source = "Joint Exploration"
    writer = replay_writer(
        source,
        [
            {
                "kind": "Spell",
                "instructions": [
                    {"kind": "Scry", "count": 2},
                    {"kind": "Choose", "hidden": True, "optional": True},
                    {"kind": "PutOntoBattlefield", "objects": "Those"},
                ],
            }
        ],
    )
    position = Position(
        3,
        "PrecombatMain",
        0,
        "ChooseUpTo",
        "scry",
        [{"name": source}],
        [],
        [],
        [],
        [],
        [],
        [0, 0],
    )
    pick: Json = {
        "action": "Answer",
        "player": 0,
        "kind": "ChooseUpTo",
        "pick": {"pick": "Card", "card": "Island"},
    }
    writer.answer(pick, position)
    writer.answer(pick, position)
    writer.answer({**pick, "pick": {"pick": "Done"}}, position)
    assert writer.lines == [
        'addTarget(playerA, "Island^Island");',
        'setChoice(playerA, "Island");',
    ]


def test_declining_devour_when_a_spell_returns_its_target() -> None:
    source = "Grim Return"
    entering = "Famished Worldsire"
    writer = replay_writer(
        source,
        [
            {
                "kind": "Spell",
                "instructions": [{"kind": "PutOntoBattlefield", "objects": "Target 0"}],
            }
        ],
    )
    writer.faces.oracle[entering] = "Devour land 3"
    writer.targeted[source] = {"pick": "Card", "card": entering}
    position = Position(
        3,
        "PrecombatMain",
        0,
        "ChooseUpTo",
        "sacrifice",
        [{"name": source}],
        [],
        [],
        [],
        [],
        [],
        [0, 0],
    )
    writer.answer(
        {
            "action": "Answer",
            "player": 0,
            "kind": "ChooseUpTo",
            "pick": {"pick": "Done"},
        },
        position,
    )
    assert writer.lines == ["setChoice(playerA, false);"]


def test_setup_removes_counters_a_land_would_get_as_it_enters() -> None:
    name = "Vivid Crag"
    oracle = {name: "This land enters tapped with two charge counters on it."}
    lines = battlefield_card(
        Faces({}, {}, {}, {}, oracle),
        Cards({}, oracle),
        "playerA",
        {"card": name, "tapped": False, "face": 0, "counters": None},
        "PrecombatMain",
        0,
    )
    assert (
        'setCountersAtStart(playerA, "vellum_counters_playerA_0", CounterType.CHARGE, 0);'
        in lines
    )

"""One test for each way the XMage exporter's script left XMage playing another game than
Vellum's."""

from dataclasses import replace
from pathlib import Path
from types import SimpleNamespace
from typing import cast

import pytest

from vellum_tools import (
    oracle_exports,
    oracles,
    paths,
    xmage_classes,
    xmage_exile,
    xmage_recorded_mana,
    xmage_take,
)
from vellum_tools.card_facts import Cards, Unsupported
from vellum_tools.mana_symbols import (
    cost_text,
    equip_line,
    split_color_tap,
    sacrifice_tap_text,
)
from vellum_tools.xmage import Exporter
from vellum_tools.xmage_assert import leave_stack_unscripted
from vellum_tools.xmage_automatic import AutomaticTake
from vellum_tools.xmage_optional import optional_pick, pays_without_asking
from vellum_tools import xmage_classes
from vellum_tools.xmage_card_bugs import refuse_card_bugs
from vellum_tools.xmage_guards import refuse_copied_changeling
from vellum_tools.xmage_take import (
    automatic_take,
    exiles_one_looked_at,
    queue_discard,
    take_leading_permanent,
)
from vellum_tools.xmage_choice_kinds import returns_as_target
from vellum_tools.payment_trace import payment_position
from vellum_tools.xmage_costs import unasked_x, without_cost_taps
from vellum_tools.xmage_java import (
    ORDER,
    Export,
    Faces,
    battlefield_card,
    entering_counters,
)
from vellum_tools.xmage_rule_text import attach_text, rule_text
from vellum_tools.xmage_payment import Payments
from vellum_tools.xmage_trace import ObjectPayment, Position, resolved_above
from vellum_tools.xmage_trample import trample_amount

Json = dict[str, object]
MACHINE_CACHE: Path = paths.cache_root()

TAP: Json = {"action": "Tap", "of": "This"}
ATTACH: Json = {"kind": "Attach", "objects": "This"}


def facts(name: str, oracle: str, abilities: list[Json]) -> Cards:
    face: Json = {"name": name, "abilities": abilities}
    return Cards({name: {"faces": [face]}}, {name: oracle})


def test_a_counter_kind_that_starts_with_a_vowel_takes_an() -> None:
    part: Json = {"action": "RemoveCounter", "of": "This", "counter": "Oil"}
    cost: Json = {"parts": [TAP, part]}
    written = cost_text({}, cost, [TAP, part])
    assert written == "{T}, Remove an oil counter"


def test_an_attach_ability_that_is_not_equip_is_named_by_its_cost() -> None:
    ability: Json = {"instructions": [ATTACH]}
    lines = [
        "{B}{B}: Attach this Equipment to target creature you control.",
        "Equip {1}",
    ]
    assert attach_text(ability, {"mana": "{B}{B}"}, lines) == "{B}{B}: Attach"
    assert attach_text(ability, {"mana": "{1}"}, lines) is None


def test_equip_with_a_cost_that_is_no_mana_is_written_with_a_dash() -> None:
    ability: Json = {"instructions": [ATTACH]}
    cost: Json = {"parts": [{"action": "Sacrifice", "of": "Chosen"}]}
    lines = ["Equip\u2014Sacrifice a creature."]
    assert attach_text(ability, cost, lines) == "Equip&mdash;Sacrifice"
    life: Json = {"parts": [{"action": "LifeFor"}]}
    lines = ["Equip\u2014Pay 1 life for each card in your hand.", "Equip {2}"]
    assert attach_text(ability, life, lines) == "Equip&mdash;Pay"
    assert equip_line(lines, "Equip {2}") == "Equip {2}"


def test_an_ability_word_names_only_the_ability_it_is_printed_before() -> None:
    cost: Json = {"parts": [TAP]}
    abilities: list[Json] = []
    for i in range(2):
        abilities.append({"index": f"Own {i}", "kind": "Activated", "cost": cost})
    cards = facts(
        "Healer",
        "{T}: Prevent the next 2 damage.\n"
        "Threshold \u2014 {T}: Prevent the next 4 damage.",
        abilities,
    )
    assert rule_text(cards, "Healer", "Own", 0) == "{T}: Prevent the next"
    assert rule_text(cards, "Healer", "Own", 1) == (
        "<i>Threshold</i> &mdash; {T}: Prevent the next"
    )


def test_abilities_sharing_their_first_words_are_named_until_they_differ() -> None:
    cost: Json = {"mana": "{U}"}
    abilities: list[Json] = []
    for i in range(2):
        abilities.append({"index": f"Own {i}", "kind": "Activated", "cost": cost})
    oracle = (
        "{U}: Enchanted creature gains flying until end of turn.\n"
        "{U}: Enchanted creature gains shroud until end of turn."
    )
    cards = facts("Aura", oracle, abilities)
    assert rule_text(cards, "Aura", "Own", 0) == (
        "{U}: Enchanted creature gains flying"
    )
    assert rule_text(cards, "Aura", "Own", 1) == (
        "{U}: Enchanted creature gains shroud"
    )


def test_an_until_end_of_turn_effect_is_named_by_its_cost() -> None:
    cost: Json = {"mana": "{1}"}
    ability: Json = {"index": "Own 0", "kind": "Activated", "cost": cost}
    cards = facts("Land", "{1}: Until end of turn, this land is a creature.", [ability])
    assert rule_text(cards, "Land", "Own", 0) == "{1}:"


@pytest.mark.parametrize(
    ("effect", "named"),
    [
        ("Choose one \u2014", "Choose one"),
        ("Proliferate twice.", "Proliferate"),
        ("You get {E}, then you may pay one or more {E}.", "You get {E}"),
    ],
)
def test_an_effect_is_named_up_to_the_words_xmage_writes_otherwise(
    effect: str, named: str
) -> None:
    cost: Json = {"mana": "{4}", "parts": [TAP]}
    ability: Json = {"index": "Own 0", "kind": "Activated", "cost": cost}
    cards = facts("Engine", f"{{4}}, {{T}}: {effect}", [ability])
    assert rule_text(cards, "Engine", "Own", 0) == f"{{4}}, {{T}}: {named}"


def test_a_spell_xmage_needs_a_target_for_is_refused_without_one() -> None:
    def answer(pick: Json) -> Json:
        return {"action": "Answer", "kind": "Target", "pick": pick}

    cast_it: Json = {"action": "Cast", "card": "Channeled Force"}
    resolve: Json = {"action": "Resolve"}
    at_player = [cast_it, answer({"pick": "Player", "player": 1})]
    setup: Json = {"players": [{}, {}]}
    refuse_card_bugs(setup, [*at_player, answer({"pick": "Card", "card": "Bear"})])
    with pytest.raises(Unsupported, match="requires its"):
        refuse_card_bugs(setup, [*at_player, resolve])


def test_graveyard_life_loss_diverges_if_a_player_leaves_cards() -> None:
    setup: Json = {"players": [{}, {}]}
    position: Json = {"purpose": "choose", "stack": [{"name": "Grave Consequences"}]}
    pick: Json = {
        "action": "Answer",
        "kind": "ChooseUpTo",
        "pick": {"pick": "Card", "card": "Forest"},
    }
    refuse_card_bugs(setup, [pick], [position])
    with pytest.raises(Unsupported, match="takes all life"):
        refuse_card_bugs(setup, [pick | {"pick": {"pick": "Done"}}], [position])


def test_a_painland_taps_one_color_though_a_sentence_follows() -> None:
    paragraph = "{T}: Add {R} or {W}. This land deals 1 damage to you."
    assert split_color_tap([paragraph], ["Red", "White"])


def test_a_multiplied_sacrifice_is_still_named_by_its_printed_mana() -> None:
    cost: Json = {"parts": [TAP, {"action": "Sacrifice", "of": "This"}]}
    ability: Json = {
        "kind": "Mana",
        "cost": cost,
        "produces": {"colors": ["Red"], "amount": 2},
    }
    made: Json = {"color": "Red", "amount": 4}
    assert sacrifice_tap_text([ability], made) == "{T}, Sacrifice {this}: Add {R}{R}"


def test_a_tap_that_made_no_mana_paid_the_cost() -> None:
    paid = Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "active": 0,
            "decider": 0,
            "kind": "Priority",
            "stack": [],
            "flips": [],
            "forced": [],
            "taps": ["Desert", "Plains"],
            "mana": [{"source": "Plains", "color": "White", "amount": 1}],
        }
    )
    assert without_cost_taps(paid).taps == ["Plains"]


def test_mana_is_paid_after_a_discard_chosen_once_the_source_tapped() -> None:
    actions: list[Json] = [
        {"action": "Activate", "card": "Gym"},
        {"action": "Answer", "kind": "ChooseObject"},
        {"action": "Resolve"},
    ]
    trace: list[Json] = [{}, {"taps": ["Gym"]}, {"taps": ["Mountain"]}]
    assert payment_position(actions, trace, 0) == 2


def test_payment_replays_mana_after_target_and_activation_tap() -> None:
    actions: list[Json] = [
        {"action": "Activate", "card": "Grixis Battlemage"},
        {"action": "Answer", "kind": "Target"},
        {"action": "Answer", "kind": "PaymentPlan"},
        {"action": "Resolve"},
    ]
    paid: Json = {"taps": ["Skybridge Towers", "Rugged Prairie"]}
    trace: list[Json] = [{}, {}, {"taps": ["Grixis Battlemage"]}, paid]
    assert payment_position(actions, trace, 0) == 3


@pytest.mark.parametrize(("announcing", "payment_at"), [(True, 4), (False, 3)])
def test_payment_crosses_division_only_during_announcement(
    announcing: bool, payment_at: int
) -> None:
    target: Json = {"action": "Answer", "kind": "Target"}
    actions: list[Json] = [
        {"action": "Activate", "card": "Iron Fist, Hero for Hire"},
        target,
        target,
        {
            "action": "Answer",
            "kind": "ChooseObject",
            "pick": {"pick": "Number", "n": 1},
        },
        {"action": "Resolve"},
    ]
    division: Json = {"purpose": "divide-damage"}
    if announcing:
        division["dividing_before_payment"] = True
    paid: Json = {"taps": ["City of Traitors"] * 3}
    assert payment_position(actions, [{}, {}, {}, division, paid], 0) == payment_at


def test_kicked_counters_are_not_ones_xmage_adds_in_setup() -> None:
    text = "If this creature was kicked, it enters with two +1/+1 counters on it."
    assert entering_counters(text, "PlusOne") == 0


def test_a_creature_that_lost_trample_divides_no_damage() -> None:
    described = cast(Faces, SimpleNamespace(oracle={"Dragon": "Flying, trample"}))
    lost: list[Json] = [{"card": "Dragon", "trample": False, "power": 4}]
    assert trample_amount(described, "Dragon", "Spirit", lost) is None


def test_cards_one_player_discards_are_one_command() -> None:
    lines: list[str] = []
    fake = SimpleNamespace(lines=lines, emit=lines.append, discard_queued=None)
    exporter = cast(Exporter, fake)
    queue_discard(exporter, "playerA", "Plains")
    queue_discard(exporter, "playerA", "Oust")
    queue_discard(exporter, "playerB", "Island")
    assert exporter.lines == [
        'addTarget(playerA, "Plains^Oust");',
        'addTarget(playerB, "Island");',
    ]


def test_a_stack_left_at_the_end_is_xmages_to_resolve() -> None:
    last = SimpleNamespace(stack=[{}], decider=0, kind="Priority")
    lines: list[str] = []
    fake = SimpleNamespace(
        trace=[last],
        ending=[],
        retargeted=None,
        emit=lines.append,
        player=lambda seat: "playerA",
        at=lambda p: "1, PhaseStep.X",
    )
    leave_stack_unscripted(cast(Exporter, fake))
    assert lines == ["leaveStackUnscripted(1, PhaseStep.X, playerA);"]


def test_a_question_left_open_at_the_end_is_xmages_to_answer() -> None:
    # The scenario ends as the opponent chooses what an ability makes them sacrifice.
    casting = SimpleNamespace(stack=[], decider=0, kind="Priority")
    asking = SimpleNamespace(stack=[{}], decider=1, kind="ChooseObject")
    cast_line = "castSpell(1, PhaseStep.X, playerA, x);"
    resolve = "resolveTop(1, PhaseStep.X, playerA);"
    for lines, place in (([cast_line], 1), ([cast_line, resolve], 1)):
        fake = SimpleNamespace(
            trace=[casting, asking],
            ending=[],
            retargeted=None,
            lines=lines,
            emit=lines.append,
            player=lambda seat: f"player{'AB'[seat]}",
            at=lambda p: "1, PhaseStep.X",
        )
        leave_stack_unscripted(cast(Exporter, fake))
        assert "setStrictChooseMode(false)" in lines[place]


def test_xmage_setup_and_game_end_preserve_scripted_actions(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("VELLUM_CACHE", str(MACHINE_CACHE))
    if not oracles.built(oracles.XMAGE):
        pytest.skip("XMage is not built")
    try:
        oracles.java_home()
    except oracles.StepFailed as error:
        pytest.skip(str(error))

    opening_untap = Export(
        "Godless Shrine",
        "the setup untap leaves the life payment answer queued",
        "s01_opening_untap",
        [
            "skipStepTriggersBefore(PhaseStep.PRECOMBAT_MAIN);",
            'addCard(Zone.BATTLEFIELD, playerA, "Icatian Store", 1, false);',
            'untapAtStart(playerA, playerA, PhaseStep.PRECOMBAT_MAIN, "Icatian Store");',
            'addCard(Zone.HAND, playerA, "Godless Shrine");',
            # Its "reveal or enter tapped" question in setup takes no scripted answer.
            'addCard(Zone.BATTLEFIELD, playerA, "Fortified Village", 1, false);',
            'untapAtStart(playerA, playerA, PhaseStep.PRECOMBAT_MAIN, "Fortified Village");',
            "setStrictChooseMode(true);",
            'playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Godless Shrine\\tHAND");',
            "setChoice(playerA, true);",
            "setStopAt(1, PhaseStep.BEGIN_COMBAT);",
            "execute();",
            "assertLife(playerA, 18);",
        ],
    )
    last_life = Export(
        "Marrow Bats",
        "paying the last life ends the game before the stack can resolve",
        "s01_last_life",
        [
            'addCard(Zone.BATTLEFIELD, playerA, "Marrow Bats", 1, false);',
            'runCode("start at eight life", 1, PhaseStep.PRECOMBAT_MAIN, playerA, '
            "(info, player, game) -> player.setLife(8, game, null));",
            "setStrictChooseMode(true);",
            'activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Marrow Bats\\tPay 4 life: Regenerate");',
            'activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Marrow Bats\\tPay 4 life: Regenerate");',
            "leaveStackUnscripted(1, PhaseStep.PRECOMBAT_MAIN, playerA);",
            "setStopAt(1, PhaseStep.BEGIN_COMBAT);",
            "execute();",
            "assertWonTheGame(playerB);",
        ],
    )
    printed_tap = Export(
        "Sulfurous Springs",
        "the printed black mana ability deals damage even with Urborg in play",
        "s01_printed_tap",
        [
            'addCard(Zone.BATTLEFIELD, playerA, "Sulfurous Springs");',
            'addCard(Zone.BATTLEFIELD, playerB, "Urborg, Tomb of Yawgmoth");',
            "setStrictChooseMode(true);",
            'tapSource(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Sulfurous Springs", "{T}: Add {B}");',
            "setStopAt(1, PhaseStep.PRECOMBAT_MAIN);",
            "execute();",
            "assertLife(playerA, 19);",
        ],
    )
    with oracles.locked():
        result = oracles.check_xmage(
            oracle_exports.Exports([opening_untap, last_life, printed_tap], [], []),
            tmp_path / "xmage.log",
        )
    assert result["pass"] == 3, result["scenarios"]


def test_a_bounce_lands_return_comes_from_the_target_queue(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    def uses(card: str, name: str) -> bool:
        return name == "ReturnToHandChosenControlledPermanentEffect"

    monkeypatch.setattr(xmage_classes, "uses", uses)
    assert returns_as_target("Orzhov Basilica")


def test_any_number_of_returned_cards_come_from_the_target_queue(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    source: Path = tmp_path / "Card.java"
    monkeypatch.setattr(xmage_classes, "card_source", lambda _card, _root: source)

    def returns(count: str) -> bool:
        source.write_text(
            f"TargetCard aura = new TargetCard(0, {count}, Zone.GRAVEYARD, filter);\n"
            "controller.chooseTarget(Outcome.Benefit, auras, aura, source, game);"
        )
        return xmage_classes.returns_several_as_targets("Cass, Hand of Vengeance")

    assert returns("auras.size()")
    assert not returns("Integer.MAX_VALUE")


def test_a_reveal_that_xmage_takes_by_itself_queues_no_pick(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    def uses(card: str, name: str) -> bool:
        return name == "RevealLibraryPutIntoHandEffect"

    monkeypatch.setattr(xmage_classes, "uses", uses)
    # Nothing is read or emitted: this exporter has neither card facts nor `emit`.
    take = AutomaticTake("Merfolk Wayfinder", 0, ["Island", "Island", "Island"], 0)
    automatic_take(cast(Exporter, SimpleNamespace(index=0)), take)


def test_the_one_pick_of_a_look_xmage_asks_for_comes_from_the_target_queue(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    dig: Json = {"kind": "Dig", "take": {"first": {"to": "Exile"}, "then": 1}}
    cards = facts("Ashiok", "", [{"instructions": [dig]}])
    exporter = cast(Exporter, SimpleNamespace(cards=cards))

    def uses(card: str, name: str) -> bool:
        return name == "LookLibraryAndPickControllerEffect"

    monkeypatch.setattr(xmage_classes, "uses", uses)
    assert exiles_one_looked_at(cards, "Ashiok")
    # The second pick has one card left, which Vellum takes silently and XMage doesn't ask for,
    # so nothing is emitted: this exporter has no `emit`.
    exporter.index = 1
    exporter.trace = [cast(Position, SimpleNamespace(purpose="arrange"))]
    automatic_take(exporter, AutomaticTake("Ashiok", 0, ["Plains"], 0))
    monkeypatch.setattr(xmage_classes, "uses", lambda _card, _name: False)
    assert not exiles_one_looked_at(cards, "Ashiok")


def test_a_hand_pick_after_targeting_an_opponent_can_use_the_choice_queue(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    choose: Json = {"kind": "Choose", "objects": "InZoneOf Hand"}
    exile: Json = {"kind": "ExileLinked"}
    cards = facts("Mesmeric Fiend", "", [{"instructions": [choose, exile]}])
    exporter = cast(Exporter, SimpleNamespace(cards=cards))
    monkeypatch.setattr(
        xmage_classes,
        "uses",
        lambda _card, name: name == "controller.choose(Outcome.Exile,",
    )
    assert (
        xmage_take.choice_command(exporter, "Mesmeric Fiend", "ChooseObject", "choose")
        == "setChoice"
    )


def test_a_cost_xmage_pays_unasked_takes_an_optional_yes(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    def uses(card: str, name: str) -> bool:
        return name == "cost.pay("

    monkeypatch.setattr(xmage_classes, "uses", uses)
    assert pays_without_asking("Lifesmith")


def test_a_permanent_targeted_before_a_player_goes_in_the_cast() -> None:
    def target(pick: Json) -> Json:
        return {"action": "Answer", "kind": "Target", "player": 0, "pick": pick}

    actions = [
        {"action": "Cast"},
        target({"pick": "Card", "card": "Ancients"}),
        target({"pick": "Player", "player": 0}),
    ]
    position = SimpleNamespace(purpose="target", target_ref=None, forced=[])
    taken: set[int] = set()
    fake = SimpleNamespace(actions=actions, trace=[position] * 3, index=0, taken=taken)
    assert take_leading_permanent(cast(Exporter, fake), 0) == "Ancients"
    assert taken == {id(actions[1])}


def test_a_disguise_cost_that_only_no_x_can_pay_answers_zero() -> None:
    turn_up: Json = {"action": "TurnFaceUp"}
    check: Json = {"action": "Assert"}
    resolve: Json = {"action": "Resolve"}
    target: Json = {"action": "Answer", "kind": "Target"}
    announce: Json = {"action": "Answer", "kind": "X"}

    def written(*later: Json) -> list[str]:
        lines: list[str] = []
        exporter = SimpleNamespace(
            actions=[turn_up, *later], index=0, emit=lines.append, announced_x=None
        )
        unasked_x(cast(Exporter, exporter), "playerA")
        assert vars(exporter)["announced_x"] == (0 if lines else None)
        return lines

    zero = ['setChoice(playerA, "X=0");']
    assert written() == zero
    assert written(check, resolve) == zero
    assert written(target) == zero
    assert written(check, announce) == []


@pytest.mark.parametrize(
    ("text", "before", "together"),
    [
        ("Each player draws a card, then discards a card.", "Resolve", True),
        ("Each player discards a card.", "Resolve", True),
        # Earsplitting Rats's discard paid to activate its other ability is a choice.
        ("Each player discards a card.", "Activate", False),
    ],
)
def test_a_discard_of_each_player_comes_from_the_target_queue(
    monkeypatch: pytest.MonkeyPatch, text: str, before: str, together: bool
) -> None:
    monkeypatch.setattr(xmage_take, "discards_as_targets", lambda card: True)
    fake = SimpleNamespace(
        faces=SimpleNamespace(oracle={"Card": text}),
        actions=[{"action": before}, {"action": "Answer"}],
        index=1,
        cards=SimpleNamespace(card_of=lambda name: name),
    )
    assert xmage_take.discards_together(cast(Exporter, fake), "Card") is together


@pytest.mark.parametrize(
    ("asserted", "refused"),
    [
        ({"assert": "Count", "zone": "Graveyard", "count": 1}, "sacrifices nothing"),
        ({"assert": "Count", "zone": "Graveyard", "count": 0}, None),
        ({"assert": "PermanentState", "player": 1}, "another player's Mountains"),
        ({"assert": "PermanentState", "player": 0}, None),
    ],
)
def test_a_card_xmage_gets_wrong_is_refused_where_that_shows(
    asserted: Json, refused: str | None
) -> None:
    molten = "Molten Man, Inferno Incarnate"

    def state(name: str, player: object, subtypes: list[str]) -> Json:
        of: Json = {"name": name, "player": player}
        assertion: Json = {"assert": "PermanentState", "object": of}
        assertion["state"] = {"subtypes": subtypes}
        return {"action": "Assert", "assertion": assertion}

    actions = [state(molten, 0, [])]
    if asserted["assert"] == "Count":
        actions.append({"action": "Assert", "assertion": asserted | {"card": molten}})
    else:
        actions.append(state("Mountain", asserted["player"], ["Mountain"]))
    setup: Json = {"players": [{}, {}]}
    if refused is None:
        refuse_card_bugs(setup, actions)
    else:
        with pytest.raises(Unsupported, match=refused):
            refuse_card_bugs(setup, actions)


def test_delve_replays_the_chosen_graveyard_cards_and_recorded_mana() -> None:
    swamp = facts(
        "Swamp",
        "",
        [
            {
                "kind": "Mana",
                "cost": {"parts": [TAP]},
                "produces": {"colors": ["Black"], "amount": 1},
            }
        ],
    )
    before = Position.of(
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
    )
    pick: Json = {
        "action": "Answer",
        "kind": "ChooseUpTo",
        "pick": {"pick": "Card", "card": "Memnite"},
    }
    forced = {
        **pick,
        "pick": {"pick": "Card", "card": "Ornithopter"},
        "purpose": "delve",
    }
    after = replace(
        before,
        taps=["Swamp"],
        forced=[forced],
        mana=[{"source": "Swamp", "color": "Black", "amount": 1, "restricted": False}],
    )
    script = ObjectPayment.after_cast(
        [{"action": "Cast"}, pick, {"action": "Resolve"}],
        [before, replace(before, purpose="delve"), after],
        0,
    )
    assert script is not None
    assert script.answers == [pick, forced]
    assert Payments(swamp).for_cast("playerA", script) == (
        'setCastPayment(playerA, "Delve", new ManaTap[] '
        '{new ManaTap("Swamp", "{T}: Add {B}", "Black", 1, false)}, new ObjectTap[] '
        '{new ObjectTap("Memnite", null), new ObjectTap("Ornithopter", null)});'
    )


def test_land_play_selects_exile_even_with_a_copy_in_hand() -> None:
    ability: Json = {
        "kind": "Triggered",
        "instructions": [{"kind": "Exile"}, {"kind": "PermitCast"}],
    }
    cards = facts(
        "Gwen Stacy",
        "Exile the top card of your library. You may play that card.",
        [ability],
    )
    position = Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "active": 0,
            "decider": 0,
            "kind": "Priority",
            "stack": [{"name": "Gwen Stacy", "spell": False, "controller": 0}],
            "flips": [],
            "forced": [],
            "taps": [],
        }
    )
    fake = cast(
        Exporter,
        SimpleNamespace(
            index=1,
            trace=[position],
            actions=[{"action": "Resolve"}],
            cards=cards,
        ),
    )
    land: Json = {"action": "PlayLand", "card": "Island", "player": 0}
    assert (
        xmage_exile.land_selector(
            fake, land, replace(position, cast_from="Exile"), "Island"
        )
        == "Island\tEXILED"
    )
    assert (
        xmage_exile.land_selector(
            fake, land, replace(position, cast_from="Hand"), "Island"
        )
        == "Island\tHAND"
    )
    with pytest.raises(Unsupported, match="without a recorded land zone"):
        xmage_exile.land_selector(fake, land, position, "Island")


def test_a_cast_changeling_that_becomes_a_copy_hits_xmages_type_bug() -> None:
    ability: Json = {"kind": "Activated", "instructions": [{"kind": "BecomeCopy"}]}
    cards = facts("Shapesharer", "Changeling", [ability])
    copied: Json = {"assert": "PermanentState", "state": {"all_creature_types": False}}
    fake = cast(
        Exporter,
        SimpleNamespace(
            index=2,
            export=SimpleNamespace(card="Generated"),
            cards=cards,
            setup={"players": [{"battlefield": []}]},
            actions=[
                {"action": "Cast", "card": "Shapesharer"},
                {"action": "Activate", "card": "Shapesharer"},
            ],
        ),
    )
    with pytest.raises(Unsupported, match="XMage leaves with every creature type"):
        refuse_copied_changeling(fake, copied)


@pytest.mark.parametrize(
    ("cause", "recorded", "tapped"),
    [
        (
            "floating",
            ["Arcane Sanctum", "Foul Orchard"],
            'new ManaTap("Foul Orchard", "{T}: Add {G}", "Green", 1, false)',
        ),
        (
            "amplified",
            ["Arcane Sanctum", "Foul Orchard"],
            'new ManaTap("Foul Orchard", "{T}: Add {G}", "Green", 2, false)',
        ),
        (
            "borrowed",
            ["Necrotic Ooze", "Foul Orchard"],
            'new ManaTap("Necrotic Ooze", "{T}: Add one mana of any color", "White", 1, true)',
        ),
    ],
)
def test_cast_uses_the_traces_sources_when_auto_payment_would_differ(
    cause: str, recorded: list[str], tapped: str
) -> None:
    def mana(*colors: str) -> Json:
        return {
            "kind": "Mana",
            "cost": {"parts": [TAP]},
            "produces": {"colors": list(colors), "amount": 1},
        }

    cards = Cards(
        {
            name: {"faces": [{"name": name, "abilities": abilities}]}
            for name, abilities in (
                ("Arcane Sanctum", [mana("White", "Blue", "Black")]),
                ("Foul Orchard", [mana("Black", "Green")]),
                ("Lotus Guardian", [mana("White", "Blue", "Black", "Red", "Green")]),
                ("Necrotic Ooze", []),
                (
                    "Mana Flare",
                    [{"kind": "ManaChange"}] if cause == "amplified" else [],
                ),
            )
        },
        {
            "Arcane Sanctum": "{T}: Add {W}, {U}, or {B}.",
            "Foul Orchard": "{T}: Add {B} or {G}.",
            "Lotus Guardian": "{T}: Add one mana of any color.",
            "Necrotic Ooze": "It has all activated abilities of all creature cards in all graveyards.",
            "Mana Flare": "That player adds one mana of any type that land produced.",
        },
    )
    costs = {"floating": "{B}{G}", "amplified": "{2}{G}", "borrowed": "{1}{W}"}
    exporter = cast(
        Exporter,
        SimpleNamespace(
            cards=cards,
            faces=SimpleNamespace(mana_cost={"Spell": costs[cause]}),
            setup={"players": [{"graveyard": ["Lotus Guardian"]}]},
            payments=Payments(cards),
        ),
    )
    before = Position.of(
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
    )

    def made(name: str, color: str, amount: int = 1) -> Json:
        return {"source": name, "color": color, "amount": amount, "restricted": False}

    if cause == "floating":
        before.mana = [made("Crumbling Vestige", "Blue")]
    units = 2 if cause == "amplified" else 1
    color = "White" if cause == "borrowed" else "Black"
    paid = replace(
        before,
        taps=recorded,
        mana=[made(recorded[0], color, units), made(recorded[1], "Green", units)],
    )
    result = xmage_recorded_mana.for_cast(exporter, "playerA", before, paid, "Spell")
    assert result is not None
    assert 'setCastPayment(playerA, "Mana"' in result
    assert tapped in result
    assert "Crumbling Vestige" not in result


def test_a_response_after_a_cast_trigger_waits_for_it_to_resolve() -> None:
    spell: Json = {"name": "Nicol Bolas, Planeswalker", "spell": True}
    trigger: Json = {"name": "Dark Intimations", "spell": False}
    before = Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "active": 0,
            "decider": 0,
            "kind": "Priority",
            "stack": [spell, trigger],
            "flips": [],
            "forced": [],
            "taps": [],
        }
    )
    after = replace(before, stack=[spell], decider=1)
    trace = [before, after]
    assert resolved_above(trace, 0, "at", "playerB", lambda _: False) == []
    assert resolved_above(trace, 1, "at", "playerB", lambda _: False) == [
        "waitStack(at, playerB, 1, 0);"
    ]


@pytest.mark.parametrize("tap_triggers", [False, True])
def test_may_pay_replays_mana_tapped_after_the_payment_plan(tap_triggers: bool) -> None:
    abilities: list[Json] = [
        {
            "kind": "Mana",
            "cost": {"parts": [TAP]},
            "produces": {"colors": ["Black"], "amount": 1},
        }
    ]
    oracle = {
        "Swamp": "{T}: Add {B}.",
        "Crypt Ghast": "Whenever you tap a Swamp for mana, add an additional {B}.",
    }
    card_data: Json = {
        "Swamp": {"faces": [{"name": "Swamp", "abilities": abilities}]},
        "Crypt Ghast": {
            "faces": [{"name": "Crypt Ghast", "abilities": [{"kind": "ManaChange"}]}]
        },
    }
    if tap_triggers:
        card_data["Manabarbs"] = {
            "faces": [{"name": "Manabarbs", "abilities": [{"kind": "Triggered"}]}]
        }
        oracle["Manabarbs"] = (
            "Whenever a player taps a land for mana, "
            "Manabarbs deals 1 damage to that player."
        )
    asked = Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "decider": 0,
            "kind": "YesNo",
            "purpose": "may-pay",
            "stack": [],
            "flips": [],
            "forced": [],
            "taps": [],
        }
    )
    plan = replace(asked, kind="PaymentPlan", purpose="mana")
    paid = replace(
        asked,
        kind="Priority",
        taps=["Swamp"],
        mana=[{"source": "Swamp", "color": "Black", "amount": 2, "restricted": False}],
        pools={0: [0, 0, 1, 0, 0, 0]},
    )
    at = "1, PhaseStep.PRECOMBAT_MAIN"
    setup = f"setStopAt({at});"
    resolve = f"resolveTop({at}, playerA);"
    exporter = cast(
        Exporter,
        SimpleNamespace(
            actions=[
                {
                    "action": "Answer",
                    "player": 0,
                    "kind": "YesNo",
                    "pick": {"pick": "Yes"},
                },
                {
                    "action": "Answer",
                    "player": 0,
                    "kind": "PaymentPlan",
                    "pick": {"pick": "Plan"},
                },
            ],
            trace=[asked, plan, paid],
            index=0,
            at=lambda p: at,
            lines=[setup, resolve],
        ),
    )
    payments = Payments(Cards(card_data, oracle))
    payments.resolve_at = (asked.turn, asked.step, 1)
    payments.float_for_unless(exporter, "playerA", asked)

    tap = f'tapSource({at}, playerA, "Swamp", "{{T}}: Add {{B}}");'
    assert exporter.lines == (
        [setup, resolve] if tap_triggers else [setup, tap, resolve]
    )


def test_payment_replays_a_tap_for_multiple_mana_of_one_color() -> None:
    source = "Lotus Field"
    text = "{T}: Add three mana of any one color"
    cards = facts(
        source,
        text + ".",
        [
            {
                "kind": "Mana",
                "cost": {"parts": [TAP]},
                "produces": {
                    "colors": ["White", "Blue", "Black", "Red", "Green"],
                    "amount": 3,
                },
            }
        ],
    )
    at = "1, PhaseStep.PRECOMBAT_MAIN"
    lines = Payments(cards).pay(
        "playerA",
        at,
        False,
        [source],
        [{"source": source, "color": "White", "amount": 3, "restricted": False}],
        None,
    )
    assert lines == [
        f'tapSource({at}, playerA, "{source}", "{text}");',
        'setChoice(playerA, "White");',
    ]


def test_payment_replays_a_fixed_combination_instead_of_a_granted_tap() -> None:
    source = "Jungle Basin"
    cards = facts(
        source,
        "{T}: Add {C}{G}.",
        [
            {
                "kind": "Mana",
                "cost": {"parts": [TAP]},
                "produces": {"colors": [], "amount": 0},
            }
        ],
    )
    cards.grants.append(
        (
            "Forgotten Monument",
            [
                {
                    "kind": "Mana",
                    "cost": {"parts": [TAP, {"action": "Life", "amount": 1}]},
                    "produces": {
                        "colors": ["White", "Blue", "Black", "Red", "Green"],
                        "amount": 1,
                    },
                }
            ],
        )
    )
    at = "1, PhaseStep.PRECOMBAT_MAIN"
    mana = [
        dict[str, object](source=source, color=color, restricted=False)
        for color in ("Green", "Colorless")
    ]
    assert Payments(cards).pay("playerA", at, False, [source], mana, None) == [
        f'tapSource({at}, playerA, "{source}", "{{T}}: Add {{C}}{{G}}");'
    ]


@pytest.mark.parametrize("with_another_choice", [False, True])
def test_payment_replays_the_recorded_color_of_a_life_cost_tap(
    with_another_choice: bool,
) -> None:
    source = "Fiery Islet"
    abilities: dict[str, list[Json]] = {
        source: [
            {
                "kind": "Mana",
                "cost": {"parts": [TAP, {"action": "Life", "amount": 1}]},
                "produces": {"colors": ["Blue", "Red"], "amount": 1},
            },
        ]
    }
    oracle = {source: "{T}, Pay 1 life: Add {U} or {R}."}
    taps = [source]
    mana: list[Json] = [
        {"source": source, "color": "Red", "amount": 1, "restricted": False}
    ]
    at = "1, PhaseStep.PRECOMBAT_MAIN"
    expected = [
        f'tapSource({at}, playerA, "{source}", "{{T}}, Pay 1 life: Add {{R}}");'
    ]
    if with_another_choice:
        land = "Archway Commons"
        abilities[land] = [
            {
                "kind": "Mana",
                "cost": {"parts": [TAP]},
                "produces": {
                    "colors": ["White", "Blue", "Black", "Red", "Green"],
                    "amount": 1,
                },
            }
        ]
        oracle[land] = "{T}: Add one mana of any color."
        taps.append(land)
        mana.append(
            {"source": land, "color": "White", "amount": 1, "restricted": False}
        )
        expected.extend(
            [
                f'tapSource({at}, playerA, "{land}", "{{T}}: Add one mana of any color");',
                'setChoice(playerA, "White");',
            ]
        )
    cards = Cards(
        {
            name: {"faces": [{"name": name, "abilities": options}]}
            for name, options in abilities.items()
        },
        oracle,
    )
    assert Payments(cards).pay("playerA", at, False, taps, mana, None) == expected


def test_payment_uses_the_recorded_color_of_a_dual_land() -> None:
    cards = Cards(
        {
            "Serpent's Pass": {
                "faces": [
                    {
                        "name": "Serpent's Pass",
                        "abilities": [
                            {
                                "kind": "Mana",
                                "cost": {"parts": [TAP]},
                                "produces": {"colors": ["Blue", "Black"], "amount": 1},
                            },
                        ],
                    }
                ]
            },
            "Rakdos Carnarium": {
                "faces": [
                    {
                        "name": "Rakdos Carnarium",
                        "abilities": [
                            {
                                "kind": "Mana",
                                "cost": {"parts": [TAP]},
                                "produces": {"colors": ["Black"], "amount": 1},
                            },
                        ],
                    }
                ]
            },
        },
        {"Serpent's Pass": "{T}: Add {U} or {B}."},
    )

    def produced(source: str, color: str) -> Json:
        return {"source": source, "color": color, "amount": 1, "restricted": False}

    mana = [
        produced("Serpent's Pass", "Blue"),
        produced("Rakdos Carnarium", "Black"),
        produced("Rakdos Carnarium", "Red"),
    ]
    at = "1, PhaseStep.PRECOMBAT_MAIN"
    lines = Payments(cards).pay(
        "playerA",
        at,
        False,
        ["Serpent's Pass", "Rakdos Carnarium"],
        mana,
        None,
    )
    assert lines[0] == cards.tap_source(at, "playerA", "Serpent's Pass", "{T}: Add {U}")


def test_setup_hand_look_queues_one_opponent_and_one_type() -> None:
    name = "Arachne, Psionic Weaver"
    cards = facts(
        name,
        "As Arachne enters, look at an opponent's hand, then choose a card type "
        "other than creature.",
        [],
    )
    faces = Faces({}, {}, {}, {}, cards.oracle)
    permanent: Json = {"card": name, "tapped": False, "face": 0, "counters": None}
    lines = battlefield_card(faces, cards, "playerB", permanent, "PrecombatMain", 0)
    assert [line for line in lines if line.startswith("setChoice")] == [
        'setChoice(playerB, "PlayerA");',
        'setChoice(playerB, "Land");',
    ]


def test_a_setup_battle_never_chooses_what_its_back_face_copies() -> None:
    name = "Invasion of Amonkhet"
    back = "Lazotep Convert"
    cards = Cards(
        {
            name: {
                "shape": "Transform",
                "faces": [
                    {"name": name},
                    {"name": back, "abilities": [{"enters_as_copy": True}]},
                ],
            }
        },
        {},
    )
    faces = Faces({name: back}, {}, {}, {}, {})
    permanent: Json = {"card": name, "tapped": False, "face": 0, "counters": None}
    assert not any(
        line.startswith("setChoice")
        for line in battlefield_card(
            faces, cards, "playerB", permanent, "PrecombatMain", 0
        )
    )


@pytest.mark.parametrize(
    ("name", "oracle", "expected"),
    [
        (
            "Molten Sentry",
            "As this creature enters, flip a coin. If the coin comes up heads, this creature "
            "enters as a 5/2 creature with haste. If the coin comes up tails, this creature "
            "enters as a 2/5 creature with defender.",
            ['addCard(Zone.GRAVEYARD, playerB, "Molten Sentry");'],
        ),
        (
            "Cloud Key",
            "As this artifact enters, choose artifact, creature, enchantment, instant, or sorcery.",
            [
                'addCard(Zone.BATTLEFIELD, playerB, "Cloud Key", 1, false);',
                'setChoice(playerB, "[choice_skip]");',
            ],
        ),
    ],
)
def test_setup_skips_entry_effects(name: str, oracle: str, expected: list[str]) -> None:
    cards = facts(name, oracle, [])
    faces = Faces({}, {}, {}, {}, cards.oracle)
    permanent: Json = {"card": name, "tapped": False, "face": 0, "counters": None}
    assert (
        battlefield_card(faces, cards, "playerB", permanent, "PrecombatMain", 0)
        == expected
    )


def test_a_replay_ending_in_combat_stops_before_survival_triggers() -> None:
    entry: Json = {
        "setup": {
            "turn": 3,
            "active": 0,
            "step": "PrecombatMain",
            "players": [{"battlefield": []}, {"battlefield": []}],
        },
        "actions": [],
        "cards": {},
    }
    export = Export(card="Defiant Survivor", scenario="stop", method="stop")
    writer = Exporter(entry, Faces({}, {}, {}, {}, {}), export)
    writer.last = (1, ORDER.index("EndOfCombat"))
    writer.stop()
    assert writer.lines == ["setStopAt(1, PhaseStep.END_COMBAT);", "execute();"]


@pytest.mark.parametrize(
    ("instructions", "implementation", "name"),
    [
        (
            [{"kind": "Dig", "take": {"count": 1, "up_to": True}}],
            {"new TargetCardInLibrary(0, 1,", "player.choose(outcome, cards, target,"},
            "Nahiri's Warcrafting",
        ),
        (
            [
                {"kind": "Choose", "optional": True, "objects": "Other"},
                {"kind": "ReturnToHand", "objects": "Those"},
            ],
            {"player.choose(outcome, target,"},
            "Ambrosia Whiteheart",
        ),
    ],
)
def test_optional_card_picks_use_one_choice_without_a_boolean(
    monkeypatch: pytest.MonkeyPatch,
    instructions: list[Json],
    implementation: set[str],
    name: str,
) -> None:
    monkeypatch.setattr(
        xmage_classes,
        "uses",
        lambda card, call: card == name and call in implementation,
    )
    cards = facts(name, "", [{"instructions": instructions}])
    writer = cast(Exporter, SimpleNamespace(cards=cards))
    assert optional_pick(writer, name) == (False, "setChoice")


def test_a_random_scenario_that_casts_a_card_xmage_gets_wrong_is_refused() -> None:
    setup: Json = {"players": [{}, {}]}
    cast_it: Json = {"action": "Cast", "card": "Wild Shape"}
    refuse_card_bugs(setup, [cast_it])
    with pytest.raises(Unsupported, match="makes every creature a Human"):
        refuse_card_bugs(setup, [cast_it], [{}])


def test_a_random_scenario_that_starts_with_a_phasing_permanent_is_refused(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(
        xmage_classes, "uses", lambda card, name: card == "Teferi's Isle"
    )
    setup: Json = {"players": [{"battlefield": [{"card": "Teferi's Isle"}]}, {}]}
    refuse_card_bugs(setup, [])
    with pytest.raises(Unsupported, match="phases Teferi's Isle out"):
        refuse_card_bugs(setup, [], [{}])

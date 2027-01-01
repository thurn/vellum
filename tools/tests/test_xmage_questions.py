"""What the XMage exporter queues where XMage asks otherwise than Vellum: how a combination of
mana is divided, which queue a discard comes from, and a scenario that ends before a target is
chosen."""

from pathlib import Path
from types import SimpleNamespace
from typing import cast

import pytest

from vellum_tools import (
    xmage_choices,
    xmage_classes,
    xmage_commander,
    xmage_devour,
    xmage_forced,
    xmage_gift,
)
from vellum_tools.card_facts import Cards, Unsupported
from vellum_tools.mana_symbols import typecycling_line
from vellum_tools.xmage import Exporter
from vellum_tools.xmage_assert import leave_pending_target
from vellum_tools.xmage_guards import refuse_payment_taken_unasked
from vellum_tools.xmage_java import Export, Faces, Json
from vellum_tools.xmage_mana_choice import combination_amounts
from vellum_tools.xmage_optional import decline_offered_cast
from vellum_tools.xmage_cast_choices import cast_choices
from vellum_tools.xmage_trace import Position


def test_a_payment_says_how_a_combination_of_mana_is_divided() -> None:
    text = "{T}: Add two mana in any combination of {U}, {B}, and/or {R}"
    mana: list[Json] = [
        {"source": "Relic of Sauron", "color": "Black", "amount": 1},
        {"source": "Relic of Sauron", "color": "Red", "amount": 1},
    ]
    assert combination_amounts("playerA", "Relic of Sauron", text, mana) == [
        "setChoiceAmount(playerA, 0, 1, 1);"
    ]
    assert combination_amounts("playerA", "Island", "{T}: Add {U}", mana) == []


def test_declining_kicker_queues_a_required_or_optional_answer() -> None:
    def decline(card: str, parts: list[Json]) -> list[str]:
        option: Json = {
            "bit": 0,
            "keyword": "Kicker",
            "alternative": False,
            "cost": {"parts": parts},
        }
        cards = Cards({card: {"faces": [{"name": card, "casting": [option]}]}})
        return cast_choices(cards, "playerA", card, 0, 0, at="1", asks_replicate=False)

    assert decline("Jace, Mirror Mage", []) == ['setChoice(playerA, "No");']
    # XMage skips the question when there is no creature to sacrifice.
    assert decline("Vicious Offering", [{"action": "Sacrifice"}]) == [
        'setOptionalChoice(playerA, 1, "No");'
    ]


@pytest.mark.parametrize(
    ("costs", "queued"),
    [
        (1, 'setChoice(playerA, "Yes");'),
        # XMage skips the question when there is no creature to blight.
        (0, 'setOptionalChoice(playerA, 1, "No");'),
    ],
)
def test_an_optional_blight_is_asked_only_when_it_can_be_paid(
    costs: int, queued: str
) -> None:
    card = "Pyrrhic Strike"
    option: Json = {
        "bit": 0,
        "keyword": "Additional",
        "alternative": False,
        "cost": {"parts": [{"action": "PutCounters", "counter": "MinusOne"}]},
    }
    cards = Cards({card: {"faces": [{"name": card, "casting": [option]}]}})
    lines = cast_choices(cards, "playerA", card, costs, 0, at="1", asks_replicate=False)
    assert lines == [queued]


def test_a_dragon_card_to_reveal_is_a_pick_with_no_yes_or_no(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    option: Json = {"bit": 0, "keyword": "Additional", "alternative": False}
    cards: Cards = Cards(
        {"Silence": {"faces": [{"name": "Silence", "casting": [option]}]}}
    )

    def queued(costs: int) -> list[str]:
        return cast_choices(
            cards, "playerA", "Silence", costs, 0, at="1", asks_replicate=False
        )

    assert queued(1) == ['setChoice(playerA, "Yes");']
    monkeypatch.setattr(xmage_classes, "uses", lambda *_: True)
    # The card's name, which the pick itself queues, is the whole answer.
    assert queued(1) == []
    assert queued(0) == ["setOptionalChoice(playerA, 1, TestPlayer.CHOICE_SKIP);"]


def test_a_scenario_that_ends_choosing_a_target_leaves_it_to_xmage() -> None:
    lines = ['castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Oust");']
    fake = SimpleNamespace(
        trace=[SimpleNamespace(kind="Priority"), SimpleNamespace(kind="Target")],
        actions=[{"action": "Cast"}, {"action": "Assert"}],
        lines=lines,
    )
    leave_pending_target(cast(Exporter, fake))
    assert "setStrictChooseMode(false)" in lines[0]
    assert lines[1].startswith("castSpell(")


def test_a_target_the_scenario_chooses_stays_scripted() -> None:
    lines = ['castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Oust");']
    fake = SimpleNamespace(
        trace=[SimpleNamespace(kind="Priority"), SimpleNamespace(kind="Target")],
        actions=[{"action": "Cast"}, {"action": "Answer"}],
        lines=lines,
    )
    leave_pending_target(cast(Exporter, fake))
    assert len(lines) == 1


def test_typecycling_is_named_by_the_land_type_its_search_names() -> None:
    """Sanctum Plowbeast's definition lists islandcycling first, its Oracle text last."""
    parts: list[Json] = [{"action": "Discard", "of": "This"}]
    cost: Json = {"mana": "{2}", "parts": parts}
    island: Json = {
        "cost": cost,
        "instructions": [{"kind": "Search", "of": {"Subtype": "Island"}}],
    }
    plains: Json = {
        "cost": cost,
        "instructions": [{"kind": "Search", "of": {"Subtype": "Plains"}}],
    }
    paragraphs = ["Plainscycling {2}, islandcycling {2}"]
    name = typecycling_line(island, cost, parts, paragraphs, [island, plains])
    assert name == "Islandcycling {2}"


@pytest.mark.parametrize(
    ("source", "refused"),
    [
        ("cost.pay(source, game, source, player, false)", True),
        ("player.chooseUse(o, m, s, g) && cost.pay(s, g)", False),
        ("new CounterUnlessPaysEffect(new GenericManaCost(1))", False),
    ],
)
def test_a_tax_xmage_collects_without_asking_is_refused(
    monkeypatch: pytest.MonkeyPatch, source: str, refused: bool
) -> None:
    """XMage's class for Spell Syphon pays for the player, who can't decline."""
    monkeypatch.setattr(xmage_classes, "uses", lambda card, name: name in source)
    text = "Counter target spell unless its controller pays {1}."
    if not refused:
        refuse_payment_taken_unasked("Spell Syphon", text)
        return
    with pytest.raises(Unsupported):
        refuse_payment_taken_unasked("Spell Syphon", text)


DESPOILER = "Ulamog's Despoiler"


def queued_for_processing(
    answers: list[Json], forced: list[Json] | None = None
) -> list[str]:
    """What XMage is told of `answers`, Vellum's yes or no and picks as the permanent enters, and
    of the picks `forced` that followed without a question."""
    position = SimpleNamespace(
        purpose=None,
        stack=[{"name": DESPOILER}],
        object_name=lambda card: card,
        forced=[],
    )
    after = SimpleNamespace(**{**vars(position), "forced": forced or []})
    text = (
        "As this creature enters, you may put two cards your opponents own from exile into "
        "their owners' graveyards."
    )
    lines: list[str] = []
    taken: set[int] = set()
    actions: list[Json] = [
        {"action": "Answer", "player": 0, **answer} for answer in answers
    ]
    exporter = SimpleNamespace(
        actions=actions,
        trace=[*(position for _ in answers), after],
        index=0,
        taken=taken,
        faces=SimpleNamespace(oracle={DESPOILER: text}),
        emit=lines.append,
    )
    asked = [(action, position) for action in actions]
    for action, at in [*asked, *((answer, after) for answer in forced or [])]:
        if id(action) not in taken:
            assert xmage_devour.answered(
                cast(Exporter, exporter), "playerA", action, cast(Position, at)
            )
    return lines


def test_exiled_cards_put_into_graveyards_are_one_target_and_no_yes_or_no() -> None:
    yes: Json = {"purpose": "may", "pick": {"pick": "Yes"}}
    bears: Json = {
        "purpose": "process",
        "pick": {"pick": "Card", "card": "Grizzly Bears"},
    }
    mountain: Json = {
        "purpose": "process",
        "pick": {"pick": "Card", "card": "Mountain"},
    }
    picks = [bears, mountain]
    assert queued_for_processing([yes, *picks]) == [
        'addTarget(playerA, "Grizzly Bears^Mountain");'
    ]
    # Where no choice was left, Vellum's last picks were made without a question.
    together = ['addTarget(playerA, "Grizzly Bears^Mountain");']
    assert queued_for_processing([yes, picks[0]], picks[1:]) == together
    assert queued_for_processing([yes], picks) == together
    with pytest.raises(Unsupported):
        queued_for_processing([{"purpose": "may", "pick": {"pick": "No"}}])


@pytest.mark.parametrize(
    ("text", "asked"),
    [
        (
            "As Mimeoplasm enters, exile up to X creature cards from your graveyard.",
            True,
        ),
        (
            "As this creature enters, exile an instant or sorcery card from your graveyard.",
            True,
        ),
        (
            "As this creature enters, exile any number of creature cards from your graveyard.",
            True,
        ),
        ("When this creature enters, draw a card.", False),
    ],
)
def test_a_card_exiled_as_a_permanent_enters_is_a_target(
    text: str, asked: bool
) -> None:
    lines: list[str] = []
    pick: Json = {
        "action": "Answer",
        "player": 0,
        "purpose": "exile-cost",
        "pick": {"pick": "Card", "card": "Divination"},
    }
    position = SimpleNamespace(
        purpose="exile-cost",
        stack=[{"name": "Entering"}],
        object_name=lambda card: card,
        forced=[],
    )
    exporter = SimpleNamespace(
        actions=[pick],
        trace=[position],
        index=0,
        taken=set(),
        faces=SimpleNamespace(oracle={"Entering": text}),
        emit=lines.append,
    )
    answered = xmage_devour.answered(
        cast(Exporter, exporter), "playerA", pick, cast(Position, position)
    )
    assert answered is asked
    assert lines == (['addTarget(playerA, "Divination");'] if asked else [])


@pytest.mark.parametrize(("color", "yes"), [(3, "true"), (4, "false")])
def test_a_mana_color_that_xmage_asks_as_yes_or_no(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, color: int, yes: str
) -> None:
    # Domri, Anarch of Bolas's "Add {R} or {G}" is one question whose yes is red.
    source = tmp_path / "Domri.java"
    source.write_text(
        'if (player.chooseUse(outcome, "Choose a color", null, "Red", "Green", source, game)) {'
    )
    monkeypatch.setattr(xmage_classes, "card_source", lambda *_: source)
    lines: list[str] = []
    exporter = SimpleNamespace(
        emit=lines.append,
        mana_distribution=[],
        cards=SimpleNamespace(combination_colors=lambda _: [3, 4]),
    )
    p = SimpleNamespace(purpose="mana-color", mana_choices_remaining=1)
    xmage_choices.color_choice(
        cast(Exporter, exporter), "playerA", cast(Position, p), "Domri", color
    )
    assert lines == [f"setChoice(playerA, {yes});"]


def test_a_lone_army_is_not_queued_as_a_choice(monkeypatch: pytest.MonkeyPatch) -> None:
    # XMage doesn't ask which Army to amass onto when there is one. A queued answer would be
    # taken by the next question, the creature Village Rites sacrifices.
    monkeypatch.setattr(xmage_classes, "uses", lambda _, name: name == "AmassEffect")
    lines: list[str] = []
    exporter = SimpleNamespace(
        emit=lines.append,
        taken=set(),
        cost_choices=set(),
        scry=None,
        may_choose=None,
        conspire_taps_pending=0,
        last_answer=(None, ""),
        lines=lines,
        cards=SimpleNamespace(hidden_pick=lambda _: False),
    )
    answer: Json = {
        "player": 0,
        "kind": "ChooseObject",
        "purpose": "choose",
        "pick": {"pick": "Card", "card": "Orc Army Token"},
    }
    p = SimpleNamespace(
        purpose="priority", stack=[{"name": "Orcish Bowmasters"}], forced=[answer]
    )
    xmage_forced.forced(cast(Exporter, exporter), answer, cast(Position, p))
    assert lines == []


def test_a_player_chosen_with_choose_target_is_scripted_as_a_target(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    source = ""
    monkeypatch.setattr(xmage_classes, "uses", lambda _card, text: text in source)
    for target in (
        "TargetOpponent target = new TargetOpponent(true);",
        "TargetPlayer target = new TargetPlayer(1, 1, true, filter);",
    ):
        source = f"{target} controller.chooseTarget(outcome, target, source, game);"
        assert xmage_classes.targets_chosen_player("Gadget")
        source = f"{target} controller.choose(outcome, target, source, game);"
        assert not xmage_classes.targets_chosen_player("Gadget")


def choice_exporter(
    card: str,
    abilities: list[Json],
    actions: list[Json],
    casting: list[Json] | None = None,
) -> Exporter:
    face: Json = {"name": card, "abilities": abilities, "casting": casting or []}
    entry: Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": actions,
        "cards": {card: {"shape": "Single", "faces": [face]}},
    }
    return Exporter(entry, Faces({}, {}, {}, {}, {}), Export(card, "choice", "choice"))


def choice_position(card: str, kind: str, purpose: str, **details: object) -> Position:
    return Position.of(
        {
            "turn": 1,
            "step": "PrecombatMain",
            "decider": 0,
            "kind": kind,
            "purpose": purpose,
            "stack": [{"name": card, "controller": 0}],
            "flips": [],
            "taps": [],
            "forced": [],
            **details,
        }
    )


@pytest.mark.parametrize(
    ("pick", "queued"),
    [
        (
            {"pick": "Card", "card": "Island"},
            ["setChoice(playerA, true);", 'setChoice(playerA, "Island");'],
        ),
        ({"pick": "Done"}, ["setChoice(playerA, false);"]),
    ],
    ids=["accept", "decline"],
)
def test_an_optional_graveyard_to_library_pick_answers_whether_and_which(
    monkeypatch: pytest.MonkeyPatch, pick: Json, queued: list[str]
) -> None:
    calls = {
        "new TargetCardInYourGraveyard(0, 1,",
        "player.chooseUse(",
        "player.choose(outcome, target,",
    }
    monkeypatch.setattr(xmage_classes, "uses", lambda _, call: call in calls)
    source = "Glowspore Shaman"
    instructions: list[Json] = [
        {"kind": "Mill", "count": 3},
        {"kind": "ChooseCards", "objects": "InZoneOf Graveyard", "count": 1},
        {"kind": "PutIntoLibrary", "objects": "Those"},
    ]
    exporter = choice_exporter(
        source, [{"kind": "Triggered", "instructions": instructions}], []
    )
    exporter.answer(
        {"player": 0, "kind": "ChooseUpTo", "pick": pick},
        choice_position(source, "ChooseUpTo", "choose"),
    )
    assert exporter.lines == queued


def test_a_blight_offer_can_go_unasked_without_a_creature(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    source = tmp_path / "BoggartMischief.java"
    source.write_text("new DoIfCostPaid(new CreateTokenEffect(), new BlightCost(1))")
    monkeypatch.setattr(xmage_classes, "card_source", lambda *_: source)
    card = "Boggart Mischief"
    exporter = choice_exporter(card, [], [])
    exporter.answer(
        {"player": 0, "kind": "YesNo", "pick": {"pick": "No"}},
        choice_position(
            card,
            "YesNo",
            "may",
            stack=[{"name": card, "spell": False, "controller": 0}],
        ),
    )
    assert exporter.lines == [
        'setOptionalChoice(playerA, 1, PhaseStep.PRECOMBAT_MAIN, "No");'
    ]


@pytest.mark.parametrize(("name", "answer"), [("Food", "true"), ("Treasure", "false")])
def test_token_types_can_be_the_two_answers_to_one_question(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, name: str, answer: str
) -> None:
    source = tmp_path / "TokenMaker.java"
    source.write_text(
        'chooseUse(outcome, "Create a Food token or a Treasure token?", '
        'null, "Food", "Treasure", source, game)'
    )
    monkeypatch.setattr(xmage_classes, "card_source", lambda *_: source)
    card = "Ant-Man's Army"
    exporter = choice_exporter(card, [], [])
    exporter.answer(
        {
            "player": 0,
            "kind": "Mode",
            "pick": {"pick": "Named", "name": f"{name} Token"},
        },
        choice_position(card, "Mode", "create-token-kind"),
    )
    assert exporter.lines == [f"setChoice(playerA, {answer});"]


def test_xmage_can_make_the_second_mana_color_from_the_remainder(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    source = tmp_path / "XenagosTheReveler.java"
    source.write_text(
        'player.getAmount(0, x, "How much <b>RED</b> mana add to pool? (available: " + x '
        '+ ", another mana goes to <b>GREEN</b>)?", source, game)'
    )
    monkeypatch.setattr(xmage_classes, "card_source", lambda *_: source)
    card = "Xenagos, the Reveler"
    exporter = choice_exporter(
        card,
        [{"instructions": [{"kind": "AddManaInAnyCombination", "colors": [3, 4]}]}],
        [],
    )
    for color, remaining in [(3, 2), (4, 1)]:
        exporter.answer(
            {
                "player": 0,
                "kind": "ChooseObject",
                "pick": {"pick": "Number", "n": color},
            },
            choice_position(
                card, "ChooseObject", "mana-color", mana_choices_remaining=remaining
            ),
        )
    assert exporter.lines == ["setChoiceAmount(playerA, 1);"]


def test_resolution_checks_for_a_payment_after_an_earlier_pick() -> None:
    card = "Jacob Hauken, Inspector"
    instructions = [
        {"kind": "Choose"},
        {"kind": "MayPay", "player": "You", "cost": {"mana": "{4}{U}{U}"}},
    ]
    stack = [{"name": card, "spell": False, "controller": 0}]
    before = choice_position(card, "Priority", "priority", stack=stack)
    pick = choice_position(card, "ChooseObject", "choose", stack=stack)
    pay = choice_position(card, "YesNo", "may-pay", stack=stack)
    later = choice_position(card, "Priority", "priority", stack=[])
    for positions, expected in [
        ([before, pick, pay, later], []),
        (
            [before, pick, later, pay],
            ['setOptionalChoice(playerA, 1, PhaseStep.PRECOMBAT_MAIN, "No");'],
        ),
    ]:
        exporter = choice_exporter(
            card,
            [{"kind": "Activated", "instructions": instructions}],
            [{"action": "Resolve"}],
        )
        exporter.entry["trace"] = [vars(position) for position in positions]
        exporter.trace = positions
        exporter.act(exporter.actions[0], before)
        assert [
            line for line in exporter.lines if "setOptionalChoice" in line
        ] == expected


def test_resolution_skips_optional_may_pay_when_another_trigger_asks_a_choice() -> None:
    card = "Ashling, Rekindled"
    stack = [{"name": card, "spell": False, "controller": 0}]
    before = choice_position(card, "Priority", "priority", stack=stack)
    mana_color = choice_position(card, "ChooseObject", "mana-color", stack=stack)
    later = choice_position(card, "Priority", "priority", stack=[])
    abilities: list[dict[str, object]] = [
        {"kind": "Triggered", "instructions": [{"kind": "Mana"}]},
        {
            "kind": "Triggered",
            "instructions": [
                {"kind": "MayPay", "player": "You", "cost": {"mana": "{U}"}}
            ],
        },
    ]
    for positions, expected in [
        ([before, mana_color, later], []),
        (
            [before, later],
            ['setOptionalChoice(playerA, 1, PhaseStep.PRECOMBAT_MAIN, "No");'],
        ),
    ]:
        exporter = choice_exporter(card, abilities, [{"action": "Resolve"}])
        exporter.entry["trace"] = [vars(position) for position in positions]
        exporter.trace = positions
        exporter.act(exporter.actions[0], before)
        assert [
            line for line in exporter.lines if "setOptionalChoice" in line
        ] == expected


def test_resolution_skips_unasked_may_pay_from_another_step_trigger() -> None:
    card = "Grub, Notorious Auntie"
    stack = [{"name": card, "spell": False, "controller": 0}]
    attack_step = choice_position(
        card, "Priority", "priority", stack=stack, step="DeclareAttackers"
    )
    may_pay_step = choice_position(
        card, "Priority", "priority", stack=stack, step="PrecombatMain"
    )
    later = choice_position(card, "Priority", "priority", stack=[])
    abilities: list[dict[str, object]] = [
        {
            "kind": "Triggered",
            "trigger": "Attacks",
            "instructions": [{"kind": "Blight"}],
        },
        {
            "kind": "Triggered",
            "trigger": "Step",
            "trigger_step": "PrecombatMain",
            "instructions": [
                {"kind": "MayPay", "player": "You", "cost": {"mana": "{B}"}}
            ],
        },
    ]
    for before, expected in [
        (attack_step, []),
        (
            may_pay_step,
            ['setOptionalChoice(playerA, 1, PhaseStep.PRECOMBAT_MAIN, "No");'],
        ),
    ]:
        exporter = choice_exporter(card, abilities, [{"action": "Resolve"}])
        exporter.entry["trace"] = [vars(before), vars(later)]
        exporter.trace = [before, later]
        exporter.act(exporter.actions[0], before)
        assert [
            line for line in exporter.lines if "setOptionalChoice" in line
        ] == expected


@pytest.mark.parametrize(
    ("pick", "command"),
    [
        ({"pick": "Card", "card": "Forest"}, 'setChoice(playerA, "Forest");'),
        (
            {"pick": "Done"},
            "setOptionalChoice(playerA, 1, PhaseStep.PRECOMBAT_MAIN, TestPlayer.CHOICE_SKIP);",
        ),
    ],
    ids=["play-land", "decline"],
)
def test_optional_land_from_hand_uses_one_choice(
    monkeypatch: pytest.MonkeyPatch,
    pick: Json,
    command: str,
) -> None:
    source = "Spelunking"
    monkeypatch.setattr(
        xmage_classes,
        "uses",
        lambda card, code: card == source and "choose(Outcome.PutLandInPlay" in code,
    )
    instructions: list[Json] = [
        {"kind": "Draw", "count": 1},
        {
            "kind": "Choose",
            "hidden": True,
            "optional": True,
            "objects": "InZoneOf Hand",
        },
        {"kind": "PutOntoBattlefield", "objects": "Those"},
    ]
    exporter = choice_exporter(
        source, [{"kind": "Triggered", "instructions": instructions}], []
    )
    position = choice_position(source, "ChooseUpTo", "look")
    exporter.answer({"player": 0, "kind": "ChooseUpTo", "pick": pick}, position)
    assert exporter.lines == [command]


@pytest.mark.parametrize(("form", "choice"), [(0, "true"), (1, "false")])
def test_transformation_form_answers_the_boolean_prompt(
    monkeypatch: pytest.MonkeyPatch,
    form: int,
    choice: str,
) -> None:
    source = "Mercurial Transformation"
    monkeypatch.setattr(
        xmage_classes,
        "uses",
        lambda card, code: card == source and '"Frog", "Octopus"' in code,
    )
    exporter = choice_exporter(source, [], [])
    position = choice_position(source, "Mode", "one-of", offer={"count": 2})
    exporter.answer(
        {"player": 0, "kind": "Mode", "pick": {"pick": "Number", "n": form}}, position
    )
    assert exporter.lines == [f"setChoice(playerA, {choice});"]


@pytest.mark.parametrize("kicked", [False, True])
def test_cast_queues_damage_share_only_for_the_kicked_target(
    monkeypatch: pytest.MonkeyPatch,
    kicked: bool,
) -> None:
    source = "Fight with Fire"
    monkeypatch.setattr(
        xmage_classes,
        "uses",
        lambda card, code: card == source
        and code
        in {
            "ConditionalTargetAdjuster(KickedCondition.ONCE,",
            "new TargetCreaturePermanent(), new TargetAnyTargetAmount(",
        },
    )
    cast_spell: Json = {
        "action": "Cast",
        "player": 0,
        "card": source,
        "face": 0,
        "costs": int(kicked),
    }
    target: Json = {
        "action": "Answer",
        "player": 0,
        "kind": "Target",
        "pick": {"pick": "Card", "card": "Serra Angel"},
    }
    casting: list[Json] = [
        {
            "bit": 0,
            "keyword": "Kicker",
            "alternative": False,
            "cost": {"mana": "{5}{R}"},
        }
    ]
    abilities: list[Json] = [
        {"kind": "Spell", "instructions": [{"kind": "DealDamage", "divided": 10}]}
    ]
    exporter = choice_exporter(source, abilities, [cast_spell, target], casting)
    start = choice_position(source, "Priority", "priority", stack=[])
    aiming = choice_position(source, "Target", "target")
    exporter.trace = [start, aiming]
    exporter.cast(cast_spell, start)
    exporter.answer(target, aiming)
    targets = [line for line in exporter.lines if line.startswith("addTarget")]
    assert targets == (
        ['addTargetAmount(playerA, "Serra Angel", 10);']
        if kicked
        else ['addTarget(playerA, "Serra Angel");']
    )


def test_a_divided_counter_trigger_queues_a_creature_target_with_its_amount(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    source = "Wurmskin Forger"
    monkeypatch.setattr(
        xmage_classes,
        "uses",
        lambda card, code: card == source
        and code == "new TargetCreaturePermanentAmount(",
    )
    ability: Json = {
        "kind": "Triggered",
        "targets": [{"kind": "Creature", "count": 3}],
        "instructions": [{"kind": "AddCounters", "objects": "Target 0", "divided": 3}],
    }
    count: Json = {
        "action": "Answer",
        "player": 0,
        "kind": "TargetCount",
        "pick": {"pick": "Number", "n": 1},
    }
    target: Json = {
        "action": "Answer",
        "player": 0,
        "kind": "Target",
        "pick": {"pick": "Card", "card": source},
    }
    stack = [{"name": source, "spell": False}]
    exporter = choice_exporter(source, [ability], [count, target])
    exporter.trace = [
        choice_position(source, "TargetCount", "target", stack=stack),
        choice_position(source, "Target", "target", stack=stack),
    ]

    exporter.answer(count, exporter.trace[0])
    assert exporter.lines == ['addTargetAmount(playerA, "Wurmskin Forger", 3);']


@pytest.mark.parametrize(
    ("count", "expected"),
    [
        (0, ["addTarget(playerA, TestPlayer.TARGET_SKIP);"]),
        (
            2,
            [
                'addTargetAmount(playerA, "Grizzly Bears", 2);',
                'addTargetAmount(playerA, "Dryad Arbor", 1);',
            ],
        ),
    ],
)
def test_trigger_queues_creature_shares_before_the_destruction_target(
    monkeypatch: pytest.MonkeyPatch, count: int, expected: list[str]
) -> None:
    source = "Rhino, Terrible Trampler"
    monkeypatch.setattr(
        xmage_classes,
        "uses",
        lambda card, code: card == source
        and code in {"new TargetCreaturePermanentAmount(", "new SecondTargetPointer()"},
    )
    ability: Json = {
        "kind": "Triggered",
        "instructions": [
            {"kind": "Destroy", "objects": "Target 0"},
            {"kind": "AddCounters", "objects": "Target 1", "divided": 3},
        ],
    }

    def answer(kind: str, pick: Json) -> Json:
        return {"action": "Answer", "player": 0, "kind": kind, "pick": pick}

    destroy = answer("Target", {"pick": "Card", "card": "Dryad Arbor"})
    choose_count = answer("TargetCount", {"pick": "Number", "n": count})
    cast_spell: Json = {
        "action": "Cast",
        "player": 0,
        "card": source,
        "face": 0,
        "costs": 0,
    }
    stack = [{"name": source, "spell": False}]
    actions: list[Json] = [cast_spell, {"action": "Resolve"}, destroy, choose_count]
    trace = [
        choice_position(source, "Priority", "priority", stack=[]),
        choice_position(source, "Priority", "priority", stack=[{"name": source}]),
        choice_position(source, "Target", "target", stack=stack),
        choice_position(source, "TargetCount", "target", stack=stack),
    ]
    if count:
        actions.extend(
            [
                answer("Target", {"pick": "Card", "card": "Grizzly Bears"}),
                answer("ChooseObject", {"pick": "Number", "n": 2}),
            ]
        )
        trace.extend(
            [
                choice_position(source, "Target", "target", stack=stack),
                choice_position(
                    source,
                    "ChooseObject",
                    "distribute-counters",
                    stack=stack,
                    forced=[answer("Target", {"pick": "Card", "card": "Dryad Arbor"})],
                ),
            ]
        )
    exporter = choice_exporter(source, [ability], actions)
    exporter.trace = trace
    exporter.cast(cast_spell, trace[0])
    for index, (action, position) in enumerate(zip(actions, trace)):
        if action["action"] != "Answer":
            continue
        exporter.index = index
        for forced in position.forced:
            exporter.forced(forced, position)
        exporter.answer(action, position)
    targets = [line for line in exporter.lines if line.startswith("addTarget")]
    assert targets == [*expected, 'addTarget(playerA, "Dryad Arbor");']


def test_the_controller_names_the_opponent_who_chooses_a_type() -> None:
    lines: list[str] = []
    text = "As this creature enters, an opponent chooses a creature type."
    cards = SimpleNamespace(oracle={"Callous Oppressor": text})
    exporter = cast(Exporter, SimpleNamespace(cards=cards, emit=lines.append))

    xmage_commander.queue_opponent_who_chooses(exporter, "playerB", "Callous Oppressor")

    assert lines == ["addTarget(playerA, playerB);"]


def unless_discard(answer: str) -> list[str]:
    source = "Painful Quandary"
    instructions: list[Json] = [
        {"kind": "Unless", "cost": {"parts": [{"action": "Discard"}]}},
        {"kind": "LoseLife"},
    ]
    exporter = choice_exporter(
        source, [{"kind": "Triggered", "instructions": instructions}], []
    )
    position = choice_position(source, "YesNo", "discard")
    exporter.answer({"player": 0, "kind": "YesNo", "pick": {"pick": answer}}, position)
    return exporter.lines


def test_a_discard_that_prevents_life_loss_follows_the_class_prompt(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    source = "player.chooseUse("
    monkeypatch.setattr(xmage_classes, "uses", lambda _, code: code in source)
    assert unless_discard("No") == ["setChoice(playerA, false);"]
    assert unless_discard("Yes") == ["setChoice(playerA, true);"]
    # Professor Onyx's class asks for up to one card instead.
    source = "player.choose(Outcome.Discard, target, source, game)"
    assert unless_discard("No") == ["setChoice(playerA, TestPlayer.CHOICE_SKIP);"]


@pytest.mark.parametrize(("answer", "command"), [("No", "false"), ("Yes", "true")])
def test_an_exile_from_a_revealed_hand_is_a_yes_or_no_first(
    monkeypatch: pytest.MonkeyPatch, answer: str, command: str
) -> None:
    """Specter's Shriek asks "Exile a card from PlayerB's hand?" before which card."""
    code = "controller.chooseUse(...) new TargetCard(0, 1, Zone.HAND, filter)"
    monkeypatch.setattr(xmage_classes, "uses", lambda _, text: text in code)
    source = "Specter's Shriek"
    instructions: list[Json] = [
        {"kind": "Choose", "optional": True, "objects": "InZoneOf Hand"},
        {"kind": "Exile", "objects": "Those"},
    ]
    exporter = choice_exporter(
        source, [{"kind": "Spell", "instructions": instructions}], []
    )
    exporter.answer(
        {"player": 0, "kind": "YesNo", "pick": {"pick": answer}},
        choice_position(source, "YesNo", "choose"),
    )
    assert exporter.lines == [f"setChoice(playerA, {command});"]
    assert exporter.may_choose == ("setChoice" if answer == "Yes" else None)


@pytest.mark.parametrize("asks", [False, True])
def test_a_creature_put_from_hand_is_one_choice_unless_the_class_asks(
    monkeypatch: pytest.MonkeyPatch, asks: bool
) -> None:
    """Howlpack Piper's class chooses up to one card with no yes or no."""
    code = (
        "new TargetCardInHand(0, 1, filter) "
        "player.choose(outcome, player.getHand(), target, source, game)"
    ) + (" player.chooseUse(" if asks else "")
    monkeypatch.setattr(xmage_classes, "uses", lambda _, text: text in code)
    source = "Howlpack Piper"
    instructions: list[Json] = [
        {
            "kind": "Choose",
            "hidden": True,
            "optional": True,
            "objects": "InZoneOf Hand",
        },
        {"kind": "PutOntoBattlefield", "objects": "Those"},
    ]
    exporter = choice_exporter(
        source, [{"kind": "Activated", "instructions": instructions}], []
    )
    pick: Json = {"pick": "Card", "card": "Requiem Angel"}
    exporter.answer(
        {"player": 0, "kind": "ChooseUpTo", "pick": pick},
        choice_position(source, "ChooseUpTo", "look"),
    )
    named = 'setChoice(playerA, "Requiem Angel");'
    assert (exporter.lines == [named]) is not asks


@pytest.mark.parametrize("forced", [False, True], ids=["picked", "last card"])
def test_a_promised_gift_names_the_opponent_after_the_other_costs(
    monkeypatch: pytest.MonkeyPatch, forced: bool
) -> None:
    """Sazacap's Brew discards a card as a cost, which XMage pays before the gift's."""
    monkeypatch.setattr(xmage_classes, "uses", lambda *_: False)
    source = "Sazacap's Brew"
    pick: Json = {
        "player": 0,
        "kind": "ChooseObject",
        "purpose": "discard",
        "pick": {"pick": "Card", "card": "Dismal Backwater"},
    }
    cast_it: Json = {"action": "Cast", "player": 0, "card": source, "face": 0}
    resolve: Json = {"action": "Resolve"}
    actions = [cast_it, resolve] if forced else [cast_it, pick, resolve]
    gift: Json = {"bit": 0, "keyword": "Gift", "alternative": False}
    exporter = choice_exporter(source, [], actions, [gift])
    exporter.actions = actions
    cost = choice_position(source, "ChooseObject", "discard")
    done = choice_position(
        source, "Priority", "priority", forced=[pick] if forced else []
    )
    exporter.trace = [cost, done] if forced else [cost, cost, done]
    exporter.index = 0
    xmage_gift.promise(exporter, "playerA", source, 1, 0)
    assert len(exporter.lines) == 2
    assert '"Dismal Backwater"' in exporter.lines[0]
    assert exporter.lines[1] == 'setChoice(playerA, "PlayerB");'
    # The pick is not queued again when the exporter reaches it.
    exporter.answer(pick, done)
    assert len(exporter.lines) == 2


def test_a_gift_vellum_asks_the_recipient_of_is_left_to_its_answer() -> None:
    source = "Maw"
    gift: Json = {"bit": 0, "keyword": "Gift", "alternative": False}
    exporter = choice_exporter(source, [], [], [gift])
    exporter.index = 0
    exporter.trace = [choice_position(source, "Priority", "priority")] * 2
    xmage_gift.promise(exporter, "playerA", source, 0, 0)
    assert exporter.lines == []
    xmage_gift.promise(exporter, "playerA", source, 1, 0)
    assert exporter.lines == ['setChoice(playerA, "PlayerB");']
    # With several opponents Vellum asks which, and its answer queues the name.
    asks = choice_position(source, "ChooseObject", "choose-player")
    exporter.trace = [exporter.trace[0], asks]
    xmage_gift.promise(exporter, "playerA", source, 1, 0)
    assert len(exporter.lines) == 1


@pytest.mark.parametrize(
    ("from_cards_util", "queued"),
    [
        # XMage asks which card to cast with two or more, and whether to with one.
        (
            True,
            [
                "setOptionalChoice(playerA, 1, TestPlayer.CHOICE_SKIP);",
                'setOptionalChoice(playerA, 1, "No");',
            ],
        ),
        (False, ["setChoice(playerA, false);"]),
    ],
)
def test_declining_an_offered_cast_answers_what_xmage_asks(
    monkeypatch: pytest.MonkeyPatch, from_cards_util: bool, queued: list[str]
) -> None:
    monkeypatch.setattr(xmage_classes, "uses", lambda *_: from_cards_util)
    lines: list[str] = []
    exporter = SimpleNamespace(emit=lines.append, at=lambda _: "1")
    decline_offered_cast(
        cast(Exporter, exporter),
        "playerA",
        cast(Position, None),
        "Silent-Blade Oni",
    )
    assert lines == queued


def test_a_creature_given_exploit_asks_whether_to_use_it_first() -> None:
    lines: list[str] = []
    wu = "Henry Wu, InGen Geneticist"
    text = "Henry Wu and other Human creatures you control have exploit."
    exporter = SimpleNamespace(
        faces=SimpleNamespace(oracle={wu: text}),
        cards=SimpleNamespace(instruction=lambda _name, _kind: None, grants=[(wu, [])]),
        emit=lines.append,
    )
    position = SimpleNamespace(purpose="sacrifice", object_name=lambda card: card)

    assert xmage_devour.queue_entry_sacrifice(
        cast(Exporter, exporter),
        cast(Position, position),
        {},
        "Elite Vanguard",
        "ChooseUpTo",
        "Grizzly Bears",
        "playerA",
    )
    assert lines == [
        "setChoice(playerA, true);",
        'setChoice(playerA, "Grizzly Bears");',
    ]

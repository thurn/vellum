"""XMage's commands for a cost whose X counts or adds up the chosen objects."""

from types import SimpleNamespace
from typing import cast

import pytest

from vellum_tools import xmage_classes
from vellum_tools.card_facts import Cards, Json
from vellum_tools.xmage import Exporter
from vellum_tools.xmage_chosen_x import answered, exile
from vellum_tools.xmage_cast_choices import cast_answers
from vellum_tools.xmage_trace import Position

END = "setOptionalChoice(playerA, 1, PhaseStep.PRECOMBAT_MAIN, TestPlayer.CHOICE_SKIP);"


def test_an_optional_sacrifice_of_many_has_no_separate_yes_or_no() -> None:
    card = "Plumb the Forbidden"
    option = {
        "bit": 0,
        "keyword": "OptionalSacrificeMany",
        "alternative": False,
        "cost": {},
    }
    face = {"name": card, "casting": [option]}
    assert cast_answers(Cards({card: {"faces": [face]}}, {}), card) == [("", None)]


def test_artifacts_of_a_total_mana_value_end_once_after_the_last() -> None:
    lines: list[str] = []
    exporter = cast(
        Exporter,
        SimpleNamespace(
            lines=lines, emit=lines.append, at=lambda _: "1, PhaseStep.PRECOMBAT_MAIN"
        ),
    )
    position = cast(Position, SimpleNamespace(object_name=lambda card: card))
    for card in ("Leonin Scimitar", "Portable Hole", None):
        exile(exporter, "playerA", position, card)
    assert lines == [
        'setChoice(playerA, "Leonin Scimitar");',
        'setChoice(playerA, "Portable Hole");',
        END,
    ]


def test_one_or_more_cards_of_a_graveyard_are_named_and_then_ended() -> None:
    lines: list[str] = []
    part: Json = {"action": "Exile", "of": "Chosen", "zone": "Graveyard", "at_least": 1}
    exporter = cast(
        Exporter,
        SimpleNamespace(
            lines=lines,
            emit=lines.append,
            at=lambda _: "1, PhaseStep.PRECOMBAT_MAIN",
            cards=SimpleNamespace(
                abilities=lambda _: [{"cost": {"parts": [part]}}], faces={}
            ),
        ),
    )
    position = cast(Position, SimpleNamespace(object_name=lambda card: card))
    for pick in ({"card": "Runeclaw Bear"}, {"card": "Hill Giant"}, {}):
        action: Json = {"kind": "ChooseObject", "pick": pick}
        assert answered(exporter, "playerA", action, position, "Weft", "exile-cost")
    assert lines == [
        'setChoice(playerA, "Runeclaw Bear");',
        'setChoice(playerA, "Hill Giant");',
        END,
    ]
    # Craft's materials have commands of their own.
    part["of"] = "Materials"
    craft: Json = {"kind": "ChooseObject", "pick": {"card": "Runeclaw Bear"}}
    assert not answered(exporter, "playerA", craft, position, "Weft", "exile-cost")


def test_a_spell_that_sacrifices_any_number_says_how_many_before_naming_them(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(xmage_classes, "uses", lambda _card, _name: False)
    cost: Json = {"action": "Sacrifice", "of": "Chosen", "at_least": 0}
    # "You may sacrifice any number of creatures. This spell costs {2} less for each."
    reducing: Json = {"casting": [{"keyword": "ReducingSacrifice"}]}
    required: Json = {"additional_cost": [cost]}
    for face, cards, x in (
        (required, ["Runeclaw Bear", "Hill Giant"], 2),
        (required, [], 0),
        (reducing, ["Runeclaw Bear", "Hill Giant"], 2),
        (reducing, [], 0),
    ):
        lines: list[str] = []
        answers: list[Json] = []
        for card in cards:
            pick: Json = {
                "action": "Answer",
                "kind": "ChooseObject",
                "pick": {"card": card},
            }
            answers.append(pick)
        done: Json = {"action": "Answer", "kind": "ChooseObject", "pick": {}}
        answers.append(done)
        exporter = cast(
            Exporter,
            SimpleNamespace(
                lines=lines,
                emit=lines.append,
                at=lambda _: "1, PhaseStep.PRECOMBAT_MAIN",
                index=0,
                actions=answers,
                trace=[SimpleNamespace(purpose="sacrifice") for _ in answers],
                cards=SimpleNamespace(
                    abilities=lambda _: [],
                    faces={"Betrayal": [face]},
                ),
            ),
        )
        position = cast(Position, SimpleNamespace(object_name=lambda card: card))
        for index, action in enumerate(answers):
            exporter.index = index
            ended = answered(
                exporter, "playerA", action, position, "Betrayal", "sacrifice"
            )
            # The pick itself is named by the exporter's ordinary answer.
            assert ended == (index == len(cards))
        assert lines == [
            f'setOptionalChoice(playerA, 1, PhaseStep.PRECOMBAT_MAIN, "X={x}");'
        ]


def test_a_sacrifice_that_xmage_takes_without_an_x_is_ended_after_the_picks(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    # `SacrificeTargetCost(new TargetSacrifice(0, Integer.MAX_VALUE, filter))`.
    monkeypatch.setattr(
        xmage_classes,
        "uses",
        lambda _card, name: name.startswith("new TargetSacrifice"),
    )
    face: Json = {"additional_cost": [{"action": "Sacrifice", "at_least": 0}]}
    for cards in (["Runeclaw Bear", "Hill Giant"], []):
        lines: list[str] = []
        actions: list[Json] = []
        picks: list[Json] = [{"card": card} for card in cards]
        picks.append({})
        for pick in picks:
            actions.append({"action": "Answer", "kind": "ChooseUpTo", "pick": pick})
        exporter = SimpleNamespace(
            lines=lines,
            emit=lines.append,
            at=lambda _: "1, PhaseStep.PRECOMBAT_MAIN",
            index=0,
            actions=actions,
            trace=[SimpleNamespace(purpose="sacrifice") for _ in actions],
            cards=SimpleNamespace(
                abilities=lambda _: list[Json](), faces={"Greed": [face]}
            ),
        )
        position = cast(Position, SimpleNamespace(object_name=lambda card: card))
        for index, action in enumerate(actions):
            vars(exporter)["index"] = index
            ended = answered(
                cast(Exporter, exporter),
                "playerA",
                action,
                position,
                "Greed",
                "sacrifice",
            )
            # The exporter's ordinary answer names each permanent.
            assert ended == (index == len(cards))
        assert lines == [END]


def test_any_number_of_graveyard_cards_for_a_lower_cost_are_counted_first() -> None:
    def commands(*cards: str | None) -> list[str]:
        lines: list[str] = []
        faces: list[Json] = [{"casting": [{"keyword": "ReducingExileFromGraveyard"}]}]
        actions: list[Json] = []
        for card in cards:
            pick: Json = {"card": card}
            actions.append({"action": "Answer", "kind": "ChooseUpTo", "pick": pick})
        exporter = SimpleNamespace(
            lines=lines,
            emit=lines.append,
            index=0,
            actions=actions,
            trace=[SimpleNamespace(purpose="exile-cost") for _ in actions],
            cards=SimpleNamespace(
                abilities=lambda _: list[Json](), faces={"Gorex": faces}
            ),
        )
        position = cast(Position, SimpleNamespace(object_name=lambda card: card))
        for index, action in enumerate(actions):
            vars(exporter)["index"] = index
            assert answered(
                cast(Exporter, exporter),
                "playerA",
                action,
                position,
                "Gorex",
                "exile-cost",
            )
        return lines

    assert commands("Runeclaw Bear", "Hill Giant", None) == [
        'setChoice(playerA, "X=2");',
        'setChoice(playerA, "Runeclaw Bear");',
        'setChoice(playerA, "Hill Giant");',
    ]
    assert commands(None) == ['setChoice(playerA, "X=0");']

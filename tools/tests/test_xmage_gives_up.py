"""XMage's questions for a pick of a permanent to sacrifice or a card to discard."""

from types import SimpleNamespace
from typing import Any, cast

from vellum_tools.xmage_gives_up import queue_gives_up
from vellum_tools.xmage_stack import ward_triggers


def queued(
    effect: str,
    card: str | None,
    permanents: list[str],
    cards: list[str],
    left: int,
    order: tuple[str, str] = ("Sacrifice", "Discard"),
) -> list[str]:
    """What the exporter writes for the pick of `card`, or of nothing, by player B."""
    lines: list[str] = []
    either = {"action": "OneOf", "one_of": [{"parts": [{"action": a}]} for a in order]}
    exporter = SimpleNamespace(
        emit=lines.append,
        cards=SimpleNamespace(
            instructions=lambda _: [{"kind": effect, "cost": {"parts": [either]}}]
        ),
    )
    position = SimpleNamespace(
        purpose="sacrifice-or-discard",
        gives_up={"permanents": permanents, "cards": cards, "left": left},
        object_name=lambda name: name,
    )
    assert queue_gives_up(
        cast(Any, exporter), cast(Any, position), {}, "Test Card", card, "playerB"
    )
    return [line.removeprefix("setChoice(playerB, ")[:-2] for line in lines]


def test_an_unless_cost_is_paid_then_named_by_kind_and_object() -> None:
    both = (["Grizzly Bears"], ["Forest"])
    assert queued("Unless", "Forest", *both, 1) == ["true", "false", '"Forest"']
    assert queued("Unless", "Grizzly Bears", *both, 1) == [
        "true",
        "true",
        '"Grizzly Bears"',
    ]
    # With only one way to pay, XMage does not ask which.
    assert queued("Unless", "Forest", [], ["Forest"], 1) == ["true", '"Forest"']
    assert queued("Unless", None, *both, 1) == ["false"]


def test_a_card_that_offers_the_discard_first_is_answered_in_that_order() -> None:
    both = (["Island"], ["Forest"])
    order = ("Discard", "Sacrifice")
    assert queued("EachMayPay", "Forest", *both, 1, order) == [
        "true",
        "true",
        '"Forest"',
    ]
    assert queued("EachMayPay", "Island", *both, 1, order) == [
        "true",
        "false",
        '"Island"',
    ]


def test_a_repeated_choice_is_refused_once_for_each_time_left() -> None:
    each = "LoseLifeUnlessEach"
    assert queued(each, None, ["Grizzly Bears"], ["Forest"], 2) == ["false"] * 4
    assert queued(each, None, [], ["Forest"], 2) == ["false"] * 2
    assert queued(each, "Grizzly Bears", ["Grizzly Bears"], ["Forest"], 2) == [
        "true",
        '"Grizzly Bears"',
    ]
    # XMage discards the only card of a hand without asking which.
    assert queued(each, "Forest", ["Grizzly Bears"], ["Forest"], 2) == ["false", "true"]
    assert queued(each, "Forest", [], ["Forest", "Island"], 1) == ["true", '"Forest"']


def test_only_a_trigger_over_an_opponents_spell_is_a_ward_trigger() -> None:
    cards: Any = SimpleNamespace(has_ward=lambda name: name == "Warded")
    trigger: dict[str, object] = {"name": "Warded", "spell": False, "controller": 0}
    bolt: dict[str, object] = {"name": "Lightning Bolt", "spell": True, "controller": 1}

    def on(*stack: dict[str, object]) -> list[dict[str, object]]:
        return ward_triggers(cards, cast(Any, SimpleNamespace(stack=list(stack))))

    assert on(trigger) == []
    assert on(bolt, trigger) == [trigger]

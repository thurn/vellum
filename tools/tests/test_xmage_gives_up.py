"""XMage's questions for a pick of a permanent to sacrifice or a card to discard."""

from types import SimpleNamespace
from typing import Any, cast

import pytest

from vellum_tools import xmage_classes
from vellum_tools.xmage_gives_up import queue_exiles_own, queue_gives_up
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


def exiled(
    card: str, permanents: list[str], hand: list[str], yard: list[str], zone: str = ""
) -> list[str]:
    """What the exporter writes for player A's pick of `card` among their own objects, the one in
    `zone` where several zones hold one of that name."""
    lines: list[str] = []
    zones = {"permanents": permanents, "cards": hand, "graveyard": yard}
    held = next(name for name, cards in zones.items() if card in cards)
    position = SimpleNamespace(
        gives_up={**zones, "left": 1, "picked_from": {card: zone or held}},
        object_name=lambda name: name,
    )
    exporter = SimpleNamespace(emit=lines.append)
    pick: dict[str, object] = {"pick": "Card", "card": card}
    assert queue_exiles_own(
        cast(Any, exporter), cast(Any, position), "choose", pick, "playerA"
    )
    return [line.removeprefix("setChoice(playerA, ")[:-2] for line in lines]


def test_an_exile_of_ones_own_names_the_zone_and_then_the_object() -> None:
    zones = (["Hill Giant"], ["Forest"], ["Shock"])
    assert exiled("Hill Giant", *zones) == ["true", '"Hill Giant"']
    assert exiled("Forest", *zones) == ["false", "true", '"Forest"']
    assert exiled("Shock", *zones) == ["false", "false", '"Shock"']
    # XMage asks of a zone only while the player has something in another.
    assert exiled("Hill Giant", ["Hill Giant"], [], []) == ['"Hill Giant"']
    assert exiled("Forest", [], ["Forest"], []) == ['"Forest"']
    assert exiled("Shock", ["Hill Giant"], [], ["Shock"]) == ["false", '"Shock"']
    # Two objects of one name are told apart by the zone Vellum took the first of them from.
    swamps = (["Swamp"], ["Swamp"], ["Swamp"])
    assert exiled("Swamp", *swamps, "graveyard") == ["false", "false", '"Swamp"']
    assert exiled("Swamp", *swamps, "cards") == ["false", "true", '"Swamp"']


def test_another_choice_is_left_to_the_other_answers() -> None:
    exporter, position = SimpleNamespace(), SimpleNamespace(gives_up=None)
    pick: dict[str, object] = {"pick": "Card", "card": "Forest"}
    assert not queue_exiles_own(
        cast(Any, exporter), cast(Any, position), "choose", pick, "playerA"
    )


def test_up_to_one_of_each_is_answered_by_a_skip_and_a_name(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Polygraph Orb's class asks for a card to discard, then for a creature, with no yes or
    no before either."""
    source = "new TargetDiscard(0, 1, filter) new TargetSacrifice(0, 1, filter)"
    monkeypatch.setattr(xmage_classes, "uses", lambda _, text: text in source)
    skip = "TestPlayer.CHOICE_SKIP"
    both = (["Grizzly Bears"], ["Forest"])
    assert queued("Unless", "Forest", *both, 1) == ['"Forest"']
    assert queued("Unless", "Grizzly Bears", *both, 1) == [skip, '"Grizzly Bears"']
    assert queued("Unless", None, *both, 1) == [skip, skip]
    # XMage asks nothing of a player with no card or no creature.
    assert queued("Unless", "Grizzly Bears", ["Grizzly Bears"], [], 1) == [
        '"Grizzly Bears"'
    ]
    assert queued("Unless", None, [], ["Forest"], 1) == [skip]

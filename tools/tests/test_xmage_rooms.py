"""What the oracle exporters queue for a door to lock or unlock, and for a "[this] or [that]"."""

from types import SimpleNamespace
from typing import Any, cast

import pytest

from vellum_tools import card_facts, forge, xmage_rooms

ROOM = "Grand Entryway // Elegant Rotunda"


def queued(purpose: str, pick: card_facts.Json, offer: card_facts.Json) -> list[str]:
    """The lines the XMage exporter queues for `pick` where Vellum made `offer`."""
    lines: list[str] = []
    faces = [{"name": "Grand Entryway"}, {"name": "Elegant Rotunda"}]
    exporter: Any = SimpleNamespace(
        cards=SimpleNamespace(faces={ROOM: faces}), emit=lines.append
    )
    position: Any = SimpleNamespace(offer=offer)
    assert xmage_rooms.answered(exporter, "playerA", pick, position, purpose)
    return lines


@pytest.mark.parametrize(
    ("door", "lock", "change"),
    [
        ("Grand Entryway", False, '"unlock", "left"'),
        ("Elegant Rotunda", True, '"lock", "right"'),
    ],
)
def test_a_door_is_queued_with_its_change_and_side(
    door: str, lock: bool, change: str
) -> None:
    offer: card_facts.Json = {
        "count": 1,
        "doors": [{"card": ROOM, "door": door, "lock": lock}],
    }
    pick: card_facts.Json = {"pick": "Door", "card": ROOM, "door": door}
    assert queued("door", pick, offer) == [
        f'setDoorChoice(playerA, {change}, "{ROOM}");'
    ]


def test_the_branch_of_a_choice_between_two_effects_is_queued() -> None:
    pick: card_facts.Json = {"pick": "Number", "n": 1}
    assert queued("one-of", pick, {"count": 2}) == ["setBranchChoice(playerA, 1);"]


def test_a_direction_is_chosen_by_its_name(monkeypatch: pytest.MonkeyPatch) -> None:
    marker = "PlayerCanOnlyAttackInDirectionRestrictionEffect.choiceEffect("
    monkeypatch.setattr(
        xmage_rooms.xmage_classes, "uses", lambda _card, name: name == marker
    )
    position: Any = SimpleNamespace(offer={"count": 2})
    lines: list[str] = []
    exporter: Any = SimpleNamespace(emit=lines.append)
    for place in (0, 1):
        pick: card_facts.Json = {"pick": "Number", "n": place}
        assert xmage_rooms.answered(
            exporter, "playerA", pick, position, "one-of", "Teyo"
        )
    assert lines == ['setChoice(playerA, "left");', 'setChoice(playerA, "right");']


def test_an_optional_branch_answers_whether_to_act_first() -> None:
    offer: card_facts.Json = {"count": 2, "optional": True}
    assert queued("one-of", {"pick": "Number", "n": 1}, offer) == [
        "setChoice(playerA, true);",
        "setBranchChoice(playerA, 1);",
    ]
    assert queued("one-of", {"pick": "Done"}, offer) == ["setChoice(playerA, false);"]


def test_a_number_chosen_in_secret_is_queued_as_the_number(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(
        xmage_rooms.xmage_classes,
        "uses",
        lambda _card, text: text == xmage_rooms.SECRET_NUMBER,
    )
    position: Any = SimpleNamespace(offer={"count": 3})
    lines: list[str] = []
    exporter: Any = SimpleNamespace(emit=lines.append)
    pick: card_facts.Json = {"pick": "Number", "n": 3}
    assert xmage_rooms.answered(
        exporter, "playerB", pick, position, "one-of", "Expert-Level Safe"
    )
    assert lines == ['setChoice(playerB, "X=3");']


def test_a_chosen_die_result_is_yes_for_the_first_die_xmage_kept(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(
        xmage_rooms.xmage_classes,
        "uses",
        lambda _card, text: text == xmage_rooms.ONE_OF_TWO_RESULTS,
    )
    for rolls, chosen, said in (
        ([2, 9], 2, "true"),
        ([2, 9], 9, "false"),
        ([1, 2, 9], 2, "true"),
    ):
        position: Any = SimpleNamespace(offer={"count": 2}, rolls=[])
        # An assertion came between the roll and the answer.
        rolled = SimpleNamespace(rolls=[{"result": result} for result in rolls])
        lines: list[str] = []
        exporter: Any = SimpleNamespace(
            emit=lines.append, trace=[rolled, position, position], index=1
        )
        pick: card_facts.Json = {"pick": "Number", "n": chosen}
        assert xmage_rooms.answered(
            exporter, "playerA", pick, position, "one-of", "Reckless Endeavor"
        )
        assert lines == [f"setChoice(playerA, {said});"]


@pytest.mark.parametrize(
    ("source", "marker", "optional"),
    [
        ("Damocles Base", "FaceVillainousChoice", False),
        ("Arashin Sovereign", "otherwise on bottom)?", True),
        ("Faces of the Past", "Otherwise, untaps all tapped", False),
        ("Prisoner's Dilemma", '"Silence", "Snitch", source, game', False),
        ("Zndrsplt's Judgment", "ChooseFriendsAndFoes", False),
    ],
)
def test_the_options_of_a_binary_choice_use_yes_and_no(
    monkeypatch: pytest.MonkeyPatch, source: str, marker: str, optional: bool
) -> None:
    monkeypatch.setattr(
        xmage_rooms.xmage_classes,
        "uses",
        lambda _card, name: name == marker,
    )
    position: Any = SimpleNamespace(offer={"count": 2, "optional": optional})
    lines: list[str] = []
    exporter: Any = SimpleNamespace(emit=lines.append)
    for place in (0, 1):
        pick: card_facts.Json = {"pick": "Number", "n": place}
        assert xmage_rooms.answered(
            exporter, "playerB", pick, position, "one-of", source
        )
    confirms = ["setChoice(playerB, true);"] if optional else []
    assert lines == [
        *confirms,
        "setChoice(playerB, true);",
        *confirms,
        "setChoice(playerB, false);",
    ]


def test_what_a_villainous_option_acts_on_is_queued_as_a_target(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(xmage_rooms.xmage_classes, "uses", lambda _card, _name: True)
    position: Any = SimpleNamespace(offer=None, object_name=lambda card: card)
    lines: list[str] = []
    exporter: Any = SimpleNamespace(
        emit=lines.append, player=lambda seat: f"player{'ABC'[seat]}"
    )
    card: card_facts.Json = {"pick": "Card", "card": "Hill Giant"}
    player: card_facts.Json = {"pick": "Player", "player": 2}
    for purpose, pick in (("choose", card), ("choose-player", player)):
        assert xmage_rooms.answered(
            exporter, "playerA", pick, position, purpose, "The Master"
        )
    assert lines == [
        'addTarget(playerA, "Hill Giant");',
        "addTarget(playerA, playerC);",
    ]


def test_an_additional_vote_for_a_player_or_creature_is_first_accepted_or_declined(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(
        xmage_rooms.xmage_classes,
        "uses",
        lambda _card, name: name == "extends VoteHandler<",
    )
    lines: list[str] = []
    exporter: Any = SimpleNamespace(
        emit=lines.append, player=lambda seat: f"player{'ABC'[seat]}"
    )
    first: Any = SimpleNamespace(offer=None, kind="ChooseObject")
    more: Any = SimpleNamespace(offer=None, kind="ChooseUpTo")
    card: card_facts.Json = {"pick": "Card", "card": "Hill Giant"}
    player: card_facts.Json = {"pick": "Player", "player": 1}
    done: card_facts.Json = {"pick": "Done"}
    source = "Trap the Trespassers"
    said = {
        # The name of the creature is left to the caller.
        "choose": ["setChoice(playerA, true);"],
        "choose-player": [
            "setChoice(playerA, true);",
            'setChoice(playerA, "PlayerB");',
        ],
    }
    for purpose, pick in (("choose", card), ("choose-player", player)):
        assert not xmage_rooms.answered(
            exporter, "playerA", pick, first, purpose, source
        )
        assert lines == []
        handled = xmage_rooms.answered(exporter, "playerA", pick, more, purpose, source)
        assert handled == (purpose == "choose-player")
        assert lines == said[purpose]
        lines.clear()
        assert xmage_rooms.answered(exporter, "playerA", done, more, purpose, source)
        assert lines == ["setChoice(playerA, false);"]
        lines.clear()


def test_a_choice_among_three_effects_is_not_exported() -> None:
    with pytest.raises(card_facts.Unsupported):
        queued("one-of", {"pick": "Number", "n": 0}, {"count": 3})


def test_a_vote_between_two_words_is_a_yes_or_no() -> None:
    for place, said in ((0, "true"), (1, "false")):
        pick: card_facts.Json = {"pick": "Number", "n": place}
        assert queued("vote", pick, {"count": 2}) == [f"setChoice(playerA, {said});"]
    with pytest.raises(card_facts.Unsupported):
        queued("vote", {"pick": "Number", "n": 0}, {"count": 3})


def test_an_additional_vote_is_first_accepted_or_declined() -> None:
    offer: dict[str, object] = {"count": 2, "optional": True}
    assert queued("vote", {"pick": "Number", "n": 1}, offer) == [
        "setChoice(playerA, true);",
        "setChoice(playerA, false);",
    ]
    assert queued("vote", {"pick": "Done"}, offer) == ["setChoice(playerA, false);"]


def test_forge_is_given_the_door_and_the_branch_as_vellum_picked_them() -> None:
    for purpose, pick in (
        ("door", {"pick": "Door", "card": ROOM, "door": "Elegant Rotunda"}),
        ("one-of", {"pick": "Number", "n": 0}),
        ("vote", {"pick": "Number", "n": 1}),
    ):
        action: card_facts.Json = {
            "action": "Answer",
            "player": 0,
            "kind": "Mode",
            "pick": pick,
        }
        step = forge.step(action, cast(card_facts.Cards, None), purpose)
        assert step == {
            "op": "answer",
            "player": 0,
            "kind": "Mode",
            "purpose": purpose,
            "pick": pick,
        }


def test_a_choice_between_two_land_types_is_answered_by_name() -> None:
    lines: list[str] = []
    oracle = "{T}: Target land becomes a Plains or an Island until end of turn."
    exporter: Any = SimpleNamespace(
        cards=SimpleNamespace(oracle={"Tundra Kavu": oracle}), emit=lines.append
    )
    position: Any = SimpleNamespace(offer={"count": 2})
    pick: card_facts.Json = {"pick": "Number", "n": 1}
    assert xmage_rooms.answered(
        exporter, "playerA", pick, position, "one-of", "Tundra Kavu"
    )
    assert lines == ['setChoice(playerA, "Island");']

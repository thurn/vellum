"""An oracle plays a pile chosen at random only where the choice changes nothing, and refuses
random discards whose follow-up checks which cards were discarded."""

from __future__ import annotations

from typing import cast

import pytest

from vellum_tools.card_facts import Cards, Json, Unsupported
from vellum_tools.random_choices import (
    refuse_battlefield_throw,
    refuse_random_choices,
    refuse_random_discard_plays,
    refuse_random_keywords,
    refuse_random_piles,
)

WHIMS = "Whims of the Fates"


class Whims:
    """The facts of one card, which separates permanents into piles chosen at random."""

    def instruction(self, name: str, kind: str) -> Json | None:
        if (name, kind) != (WHIMS, "SeparatePermanentsRandom"):
            return None
        return {"kind": kind}


class FakeCards:
    """Minimal card facts stub for `refuse_random_choices` tests."""

    def __init__(
        self, instructions: dict[str, set[str]], oracle: dict[str, str]
    ) -> None:
        self._instructions = instructions
        self.oracle = oracle

    def instruction(self, name: str, kind: str) -> Json | None:
        if kind in self._instructions.get(name, set()):
            return {"kind": kind}
        return None


def test_a_throw_is_refused_from_the_first_question() -> None:
    cards = cast(Cards, FakeCards({"Chaos Orb": {"Throw"}}, {}))
    for purpose in ("choose-player", "throw"):
        position: Json = {"purpose": purpose, "stack": [{"name": "Chaos Orb"}]}
        with pytest.raises(Unsupported, match="physical battlefield throw"):
            refuse_battlefield_throw(cards, [position])
    refuse_battlefield_throw(cards, [{"purpose": "priority", "stack": []}])


def separated(battlefield: list[str], picks: list[str | None]) -> Json:
    """A scenario whose one player picks `picks` for their piles, None for each Done."""
    position: Json = {
        "purpose": "separate-revealed",
        "decider": 0,
        "stack": [{"name": WHIMS}],
    }
    actions = [
        {
            "action": "Answer",
            "pick": {"pick": "Done"} if card is None else {"card": card},
        }
        for card in picks
    ]
    return {
        "setup": {"players": [{"battlefield": battlefield}]},
        "actions": actions,
        "trace": [position for _ in picks],
    }


def test_piles_that_are_alike_are_played() -> None:
    entry = separated(["Bear"] * 3, ["Bear", None, "Bear", None])
    refuse_random_piles(cast(Cards, Whims()), entry)


@pytest.mark.parametrize(
    ("battlefield", "picks"),
    [
        (["Bear", "Bear", "Ox"], ["Bear", None, "Bear", None]),
        (["Bear"] * 3, [None, None]),
        # Everything in the first pile leaves nothing to ask about.
        (["Bear"] * 3, ["Bear"] * 3),
    ],
)
def test_piles_that_differ_are_refused(
    battlefield: list[str], picks: list[str | None]
) -> None:
    with pytest.raises(Unsupported):
        refuse_random_piles(cast(Cards, Whims()), separated(battlefield, picks))


def test_random_discard_that_checks_discarded_types_after_draw_is_refused() -> None:
    cards = FakeCards(
        {"Rowdy Crew": {"Draw", "DiscardAtRandom"}},
        {
            "Rowdy Crew": (
                "When this creature enters, draw three cards, then discard two cards "
                "at random. If two cards that share a card type are discarded this way, "
                "put two +1/+1 counters on this creature."
            )
        },
    )
    setup: Json = {"players": [{"hand": ["Rowdy Crew"]}]}
    with pytest.raises(Unsupported, match="random discard"):
        refuse_random_choices(cast(Cards, cards), setup)


def test_random_discard_that_checks_discarded_card_after_search_is_refused() -> None:
    cards = FakeCards(
        {"Reckless Handling": {"Search", "DiscardAtRandom"}},
        {
            "Reckless Handling": (
                "Search your library for an artifact card, reveal it, put it into your "
                "hand, shuffle, then discard a card at random. If an artifact card was "
                "discarded this way, Reckless Handling deals 2 damage to each opponent."
            )
        },
    )
    setup: Json = {"players": [{"hand": ["Reckless Handling", "Mountain"]}]}
    with pytest.raises(Unsupported, match="random discard"):
        refuse_random_choices(cast(Cards, cards), setup)


def test_random_discard_with_only_one_card_and_no_draw_or_search_is_allowed() -> None:
    cards = FakeCards(
        {"Checker": {"DiscardAtRandom"}},
        {
            "Checker": (
                "Discard a card at random. If a land card was discarded this way, "
                "draw a card."
            )
        },
    )
    setup: Json = {"players": [{"battlefield": ["Checker"], "hand": ["Mountain"]}]}
    refuse_random_choices(cast(Cards, cards), setup)


def test_plain_random_discard_is_allowed() -> None:
    cards = FakeCards(
        {"Stupor": {"DiscardAtRandom", "Discard"}},
        {"Stupor": "Target opponent discards a card at random, then discards a card."},
    )
    setup: Json = {"players": [{"hand": ["Stupor"]}, {"hand": ["Island", "Forest"]}]}
    refuse_random_choices(cast(Cards, cards), setup)


def test_random_discard_checking_only_whether_any_card_was_discarded_is_allowed() -> (
    None
):
    cards = FakeCards(
        {"Skullknocker Ogre": {"DiscardAtRandom", "Draw"}},
        {
            "Skullknocker Ogre": (
                "Whenever this creature deals damage to an opponent, that player "
                "discards a card at random. If they do, they draw a card."
            )
        },
    )
    setup: Json = {
        "players": [{"battlefield": ["Skullknocker Ogre"]}, {"hand": ["A", "B"]}]
    }
    refuse_random_choices(cast(Cards, cards), setup)


def test_choose_at_random_with_two_cards_in_hand_is_refused() -> None:
    cards = FakeCards({"Picker": {"ChooseAtRandom"}}, {})
    setup: Json = {"players": [{"hand": ["Picker", "Mountain"]}]}
    with pytest.raises(Unsupported, match="random choice"):
        refuse_random_choices(cast(Cards, cards), setup)


@pytest.mark.parametrize(
    ("action", "player", "card", "refused"),
    [
        ("Cast", 1, "Get Lost", True),
        ("PlayLand", 1, "Island", True),
        ("Cast", 0, "Get Lost", False),
        ("Cast", 1, "Oust", False),
        ("Answer", 1, "Island", False),
    ],
)
def test_a_play_of_a_card_a_random_discard_could_have_taken(
    action: str, player: int, card: str, refused: bool
) -> None:
    actions: list[Json] = [{"action": action, "player": player, "card": card}]
    trace: list[Json] = [{"random_discards": [[1, "Get Lost"], [1, "Island"]]}]
    if refused:
        with pytest.raises(Unsupported, match="could have taken"):
            refuse_random_discard_plays(actions, trace)
    else:
        refuse_random_discard_plays(actions, trace)


def test_a_keyword_chosen_at_random_is_refused_where_its_ability_resolves() -> None:
    name: str = "Blitzwing, Cruel Tormentor"
    back: str = "Blitzwing, Adaptive Assailant"

    class Back:
        """The back face alone chooses at random."""

        def instruction(
            self, card: str, kind: str, face: int | None = None
        ) -> Json | None:
            found = (card, face) in ((name, None), (name, 1), (back, 0))
            return {"kind": kind} if found and kind == "ModifyAtRandom" else None

    cards = cast(Cards, Back())

    def played(face: int, position: Json) -> Json:
        permanent: Json = {"card": name, "face": face}
        return {
            "setup": {"players": [{"battlefield": [permanent]}]},
            "actions": [],
            "trace": [position],
        }

    main: Json = {"step": "PrecombatMain", "stack": [{"name": name, "spell": True}]}
    end: Json = {"step": "End", "stack": []}
    refuse_random_keywords(cards, played(1, main))
    refuse_random_keywords(cards, played(0, end))
    front: Json = {"step": "End", "stack": [{"name": name, "spell": False}]}
    refuse_random_keywords(cards, played(0, front))
    ability: Json = {"step": "Upkeep", "stack": [{"name": back, "spell": False}]}
    for entry in (played(1, end), played(0, ability)):
        with pytest.raises(Unsupported, match="keyword chosen at random"):
            refuse_random_keywords(cards, entry)

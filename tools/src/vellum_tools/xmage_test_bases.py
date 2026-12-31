"""The base classes of XMage's tests: the game each one deals.

Each is a class under `org/mage/test/serverside/base/`, and a test class may override the
`createNewGameAndPlayers` of its base. Vellum has no range of influence (CR 801), so a test
class that chooses a range of one is unsupported. `CardTestMultiPlayerBase` has that range
by default, and its tests are read as if every player were in range: one that depends on the
limit disagrees, and its reader records it as `harness`.
"""

from __future__ import annotations

import re
from collections.abc import Callable
from dataclasses import dataclass, replace
from typing import cast

from .xmage_test_format import SEATS, Record, Setup
from .xmage_test_values import Unsupported

# The commanders that a deck file of `Mage.Tests` names in its sideboard.
Decks = Callable[[str], list[str]]

_DUEL_DECK = "CommanderDuel.dck"


@dataclass(frozen=True)
class Base:
    seats: int = 2
    life: int = 20
    commander: bool = False
    # The deck whose commanders each player has, in a Commander game that deals one.
    deck: str | None = None
    # `MultiplayerAttackOption.LEFT`: in a game of more than two, a creature attacks the
    # player to its controller's left.
    attack_left: bool = False


BASES: dict[str, Base] = {
    "CardTestPlayerBase": Base(),
    "CardTestMultiPlayerBase": Base(seats=4, attack_left=True),
    "CardTestMultiPlayerBaseWithRangeAll": Base(seats=4, attack_left=True),
    "CardTestCommander4Players": Base(seats=4, commander=True),
    "CardTestCommanderDuelBase": Base(life=40, commander=True, deck=_DUEL_DECK),
    "CardTestCommander3PlayersFFA": Base(
        seats=3, life=40, commander=True, deck=_DUEL_DECK
    ),
}


# The statements of an override, each with its spaces removed.
_SUPER = "returnsuper.createNewGameAndPlayers();"
_DECK: re.Pattern[str] = re.compile(
    r'(?:this\.)?(?:deckName([A-D])="([^"]*)"|setDecknamePlayer([A-D])\("([^"]*)"\));'
)
_GAME: re.Pattern[str] = re.compile(
    r"Gamegame=new(FreeForAll|CommanderFreeForAll)\(MultiplayerAttackOption\.(\w+),"
    r"RangeOfInfluence\.(\w+),.*,(\d+),7\);"
)
_PLAYER: re.Pattern[str] = re.compile(
    r'player[A-D]=createPlayer\(game,"Player[A-D]"(?:,deckName[A-D])?\);'
)


def dealt(base: Base, statements: list[str]) -> tuple[Base, dict[str, str]]:
    """The game an override of `createNewGameAndPlayers` deals in place of `base`, and the
    deck files it chooses by XMage's player letter."""
    decks: dict[str, str] = {}
    game: re.Match[str] | None = None
    seats = 0
    for statement in statements:
        if deck := _DECK.fullmatch(statement):
            decks[deck[1] or deck[3]] = deck[2] if deck[1] else deck[4]
        elif found := _GAME.fullmatch(statement):
            game = found
        elif _PLAYER.fullmatch(statement):
            seats += 1
        elif statement not in (_SUPER, "returngame;"):
            raise Unsupported("its own game setup")
    if game is None:
        return base, decks
    kind, attack, reach, life = game.groups()
    if seats not in (2, 3, 4):
        raise Unsupported("its own game setup")
    # With three players a range of one holds them all.
    if reach != "ALL" and seats > 3:
        raise Unsupported("range of influence")
    if attack not in ("MULTIPLE", "LEFT"):
        raise Unsupported("attack option")
    commander = kind == "CommanderFreeForAll"
    return (
        replace(
            base,
            seats=seats,
            life=int(life),
            commander=commander,
            deck=base.deck if commander else None,
            attack_left=attack == "LEFT",
        ),
        decks,
    )


def seat_of(xmage: str, seats: int) -> str:
    """Vellum's letter for XMage's player `xmage`. Vellum's letters are in turn order, and
    XMage's multiplayer games take turns A, D, C, B."""
    index = SEATS.index(xmage)
    return SEATS[-index % seats] if index < seats else xmage


def starting_life(base: Base) -> dict[str, int]:
    """The life totals a record states: Vellum's Commander games start at 40, so every
    Commander game states its own."""
    if base.life == 20 and not base.commander:
        return {}
    return dict.fromkeys(SEATS[: base.seats], base.life)


def commanders(base: Base, decks: dict[str, str], named: Decks) -> list[Setup]:
    """The command zone each player starts with: `decks` holds the deck files a test class
    chooses in place of the base's, by XMage's player letter."""
    if base.deck is None:
        return []
    return [
        Setup(player=seat, zone="command", card=card, count=1, tapped=False)
        for seat in SEATS[: base.seats]
        for card in named(decks.get(seat, base.deck))
    ]


def seated(record: Record, base: Base) -> Record:
    """A record that names XMage's players, rewritten into Vellum's seats, with the
    defender of each attack that XMage leaves to the direction of attack."""
    seats = base.seats
    if seats == 2:
        return record
    renamed = cast(Record, _renamed(cast(object, record), seats))
    if base.attack_left:
        for attack in renamed.get("attacks", []):
            if attack.get("defender") is None:
                left = (SEATS.index(attack["player"]) + 1) % seats
                attack["defender"] = {"player": SEATS[left]}
    return renamed


def _renamed(value: object, seats: int) -> object:
    """A copy, because a call that repeats an answer queues one object several times."""
    if isinstance(value, list):
        return [_renamed(entry, seats) for entry in cast(list[object], value)]
    if not isinstance(value, dict):
        return value
    fields: dict[str, object] = {}
    for name, field in cast(dict[str, object], value).items():
        if name == "player" and isinstance(field, str):
            fields[name] = seat_of(field, seats)
        elif name in ("life", "answers"):
            by_seat = cast(dict[str, object], field)
            fields[name] = {
                seat_of(seat, seats): _renamed(entry, seats)
                for seat, entry in by_seat.items()
            }
        else:
            fields[name] = _renamed(field, seats)
    return fields

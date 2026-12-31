"""What XMage's `assert*` and `check*` calls mean in the neutral test format.

The overloads are those of `CardTestPlayerAPIImpl.java`, and what a `check*` call counts
is that of `TestPlayer.java`, both in XMage's `Mage.Tests`.
"""

from __future__ import annotations

from collections.abc import Callable

from .xmage_test_format import (
    Check,
)
from .xmage_test_values import (
    Player,
    Unsupported,
    Value,
    arity,
    as_bool,
    as_colors,
    as_counter,
    as_int,
    as_keyword,
    as_member,
    as_name,
    as_seat,
    as_subtype,
    as_text,
    card_type,
)

# Checks. An `assert*` call is checked at the stop; a `check*` call during the game.

Make = Callable[[list[Value]], list[Check]]


def _check(kind: str, **fields: str | int | list[int] | None) -> Check:
    check: Check = {"check": kind}
    if (player := fields.get("player")) is not None:
        check["player"] = str(player)
    if (card := fields.get("card")) is not None:
        check["card"] = str(card)
    if (ability := fields.get("ability")) is not None:
        check["ability"] = str(ability)
    if (counter := fields.get("counter")) is not None:
        check["counter"] = str(counter)
    if "value" in fields:
        check["value"] = fields["value"]
    return check


def _unless(check: Check, holds: bool) -> Check:
    if not holds:
        check["not"] = True
    return check


def _count(kind: str, owned: bool) -> Make:
    """`(player, count)` or `(player, name, count)`; unless `owned`, also `(name, count)`."""

    def make(args: list[Value]) -> list[Check]:
        arity(args, 2, 3)
        if len(args) == 2 and isinstance(args[0], str) and not owned:
            return [_check(kind, card=as_name(args[0]), value=as_int(args[1]))]
        card = as_name(args[1]) if len(args) == 3 else None
        return [
            _check(kind, player=as_seat(args[0]), card=card, value=as_int(args[-1]))
        ]

    return make


def _life(args: list[Value]) -> list[Check]:
    arity(args, 2)
    return [_check("life", player=as_seat(args[0]), value=as_int(args[1]))]


def _power_toughness(args: list[Value]) -> list[Check]:
    arity(args, 4, 5)
    if len(args) == 5 and as_member(args[4], "ComparisonScope") != "Any":
        raise Unsupported("comparison scope")
    value = [as_int(args[2]), as_int(args[3])]
    return [
        _check(
            "power_toughness",
            player=as_seat(args[0]),
            card=as_name(args[1]),
            value=value,
        )
    ]


def _counters(args: list[Value]) -> list[Check]:
    arity(args, 3, 4)
    player = None
    first = args[0]
    if isinstance(first, Player):
        player, args = first.seat, args[1:]
    elif len(args) == 4 and args[0] is None:
        args = args[1:]
    card = as_name(args[0]) if len(args) == 3 else None
    return [
        _check(
            "counter_count",
            player=player,
            card=card,
            counter=as_counter(args[-2]),
            value=as_int(args[-1]),
        )
    ]


def _tapped(args: list[Value]) -> list[Check]:
    arity(args, 2)
    return [_unless(_check("tapped", card=as_name(args[0])), as_bool(args[1]))]


def _tapped_count(args: list[Value]) -> list[Check]:
    arity(args, 3)
    check = _check("tapped", card=as_name(args[0]), value=as_int(args[2]))
    return [_unless(check, as_bool(args[1]))]


def _ability(args: list[Value]) -> list[Check]:
    arity(args, 4, 5)
    if len(args) == 5 and args[4] != 1:
        raise Unsupported("ability count")
    check = _check(
        "ability",
        player=as_seat(args[0]),
        card=as_name(args[1]),
        value=as_keyword(args[2]),
    )
    return [_unless(check, as_bool(args[3]))]


def _card_type(args: list[Value]) -> list[Check]:
    arity(args, 3)
    card = as_name(args[0])
    kind = _check("type", card=card, value=card_type(args[1]))
    last = args[2]
    if isinstance(last, bool):
        return [_unless(kind, last)]
    if last is None:
        return [kind]
    return [kind, _check("subtype", card=card, value=as_subtype(last))]


def _of_card(kind: str, read: Callable[[Value], str], holds: bool) -> Make:
    def make(args: list[Value]) -> list[Check]:
        arity(args, 2)
        return [
            _unless(_check(kind, card=as_name(args[0]), value=read(args[1])), holds),
        ]

    return make


def _color(args: list[Value]) -> list[Check]:
    arity(args, 4)
    check = _check(
        "color",
        player=as_seat(args[0]),
        card=as_name(args[1]),
        value=as_colors(args[2]),
    )
    return [_unless(check, as_bool(args[3]))]


def _attached(args: list[Value]) -> list[Check]:
    arity(args, 4)
    check = _check(
        "attached_to",
        player=as_seat(args[0]),
        card=as_name(args[1]),
        value=as_name(args[2]),
    )
    return [_unless(check, as_bool(args[3]))]


ASSERTS: dict[str, Make] = {
    "assertLife": _life,
    "assertPermanentCount": _count("permanent_count", owned=False),
    "assertGraveyardCount": _count("graveyard_count", owned=False),
    "assertExileCount": _count("exile_count", owned=False),
    "assertHandCount": _count("hand_count", owned=True),
    "assertLibraryCount": _count("library_count", owned=True),
    "assertPowerToughness": _power_toughness,
    "assertCounterCount": _counters,
    "assertTapped": _tapped,
    "assertTappedCount": _tapped_count,
    "assertAbility": _ability,
    "assertType": _card_type,
    "assertNotType": _of_card("type", card_type, holds=False),
    "assertSubtype": _of_card("subtype", as_subtype, holds=True),
    "assertNotSubtype": _of_card("subtype", as_subtype, holds=False),
    "assertColor": _color,
    "assertAttachedTo": _attached,
}


# A `check*` call's arguments after `(name, turn, step, player)`, for the actor `seat`.
Timed = Callable[[str, list[Value]], Check]


def _timed_life(seat: str, args: list[Value]) -> Check:
    arity(args, 1)
    return _check("life", player=seat, value=as_int(args[0]))


def _timed_count(kind: str, named: bool) -> Timed:
    def make(seat: str, args: list[Value]) -> Check:
        arity(args, 2 if named else 1)
        card = as_name(args[0]) if named else None
        return _check(kind, player=seat, card=card, value=as_int(args[-1]))

    return make


def _timed_permanents(seat: str, args: list[Value]) -> Check:
    arity(args, 2, 3)
    if len(args) == 3 and as_seat(args[0]) != seat:
        raise Unsupported("check of another player's permanents")
    return _check(
        "permanent_count", player=seat, card=as_name(args[-2]), value=as_int(args[-1])
    )


def _timed_counters(seat: str, args: list[Value]) -> Check:
    arity(args, 3)
    return _check(
        "counter_count",
        player=seat,
        card=as_name(args[0]),
        counter=as_counter(args[1]),
        value=as_int(args[2]),
    )


def _timed_pt(seat: str, args: list[Value]) -> Check:
    arity(args, 3)
    value = [as_int(args[1]), as_int(args[2])]
    return _check("power_toughness", player=seat, card=as_name(args[0]), value=value)


def _timed_of_card(kind: str, read: Callable[[Value], str]) -> Timed:
    def make(seat: str, args: list[Value]) -> Check:
        arity(args, 3)
        check = _check(kind, player=seat, card=as_name(args[0]), value=read(args[1]))
        return _unless(check, as_bool(args[2]))

    return make


def _timed_playable(seat: str, args: list[Value]) -> Check:
    arity(args, 2)
    check = _check("playable", player=seat, ability=as_text(args[0]))
    return _unless(check, as_bool(args[1]))


CHECKS: dict[str, Timed] = {
    "checkLife": _timed_life,
    "checkStackSize": _timed_count("stack_size", named=False),
    "checkHandCount": _timed_count("hand_count", named=False),
    "checkHandCardCount": _timed_count("hand_count", named=True),
    "checkGraveyardCount": _timed_count("graveyard_count", named=True),
    "checkExileCount": _timed_count("exile_count", named=True),
    "checkLibraryCount": _timed_count("library_count", named=True),
    "checkPermanentCount": _timed_permanents,
    "checkPermanentCounters": _timed_counters,
    "checkPT": _timed_pt,
    "checkColor": _timed_of_card("color", as_colors),
    "checkType": _timed_of_card("type", card_type),
    "checkSubType": _timed_of_card("subtype", as_subtype),
    "checkAbility": _timed_of_card("ability", as_keyword),
    "checkPlayableAbility": _timed_playable,
}

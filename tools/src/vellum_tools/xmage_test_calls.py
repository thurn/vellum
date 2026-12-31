"""What each call of XMage's test API means in the neutral test format.

The overloads and their meanings are those of `CardTestPlayerAPIImpl.java`, and the
spellings inside strings (`^`, `targetPlayer=`, `[choice_skip]`) those of
`TestPlayer.java`, both in XMage's `Mage.Tests`. A call that the format can't say raises
`Unsupported` before it changes the record.
"""

from __future__ import annotations

import re
from collections.abc import Callable
from dataclasses import dataclass, field

from .xmage_test_format import (
    SEATS,
    Action,
    Answer,
    Amount,
    Answers,
    Attack,
    Block,
    Check,
    PlayerRef,
    Setup,
    Single,
    Target,
    Time,
    ZONES,
)


class Unsupported(Exception):
    """Why a statement is left out of the record."""


@dataclass(frozen=True)
class Player:
    seat: str


@dataclass(frozen=True)
class Constant:
    """A member of an enum or class of XMage that is not resolved to a value."""

    owner: str
    name: str


@dataclass(frozen=True)
class Keyword:
    """An ability object or class, by its class name."""

    name: str


@dataclass(frozen=True)
class Color:
    letters: str


Value = str | int | bool | None | Player | Constant | Keyword | Color

# The constants of `TestPlayer` that a test passes as a string.
TEST_PLAYER: dict[str, str] = {
    "TARGET_SKIP": "[target_skip]",
    "CHOICE_SKIP": "[choice_skip]",
    "MODE_SKIP": "[mode_skip]",
    "BLOCK_SKIP": "[block_skip]",
    "ATTACK_SKIP": "[attack_skip]",
    "NO_TARGET": "NO_TARGET",
}
_SKIPS = ("[target_skip]", "[choice_skip]", "[mode_skip]")

# `PhaseStep` of XMage to `TurnStep` of Vellum.
_STEPS = {
    "UNTAP": "Untap",
    "UPKEEP": "Upkeep",
    "DRAW": "Draw",
    "PRECOMBAT_MAIN": "PrecombatMain",
    "BEGIN_COMBAT": "BeginningOfCombat",
    "DECLARE_ATTACKERS": "DeclareAttackers",
    "DECLARE_BLOCKERS": "DeclareBlockers",
    "FIRST_COMBAT_DAMAGE": "FirstStrikeDamage",
    "COMBAT_DAMAGE": "CombatDamage",
    "END_COMBAT": "EndOfCombat",
    "POSTCOMBAT_MAIN": "PostcombatMain",
    "END_TURN": "End",
    "CLEANUP": "Cleanup",
}

# The keyword abilities that XMage's class names spell, with no argument that matters.
_KEYWORDS: frozenset[str] = frozenset(
    (
        "Banding Battlecry Cascade Changeling Convoke Deathtouch Decayed Defender Delve "
        "Devoid DoubleStrike Evolve Exalted Exploit Fear FirstStrike Flanking Flash "
        "Flying Haste Hexproof HexproofFromBlack HexproofFromBlue HexproofFromGreen "
        "HexproofFromRed HexproofFromWhite Horsemanship Indestructible Infect Intimidate "
        "Islandwalk Forestwalk Mountainwalk Plainswalk Swampwalk Lifelink Menace Myriad "
        "Persist Phasing Prowess Reach Rebound Shadow Shroud Skulk SplitSecond Storm "
        "Trample Undying Vigilance Wither"
    ).split()
)

# `CounterType` members whose counter is not named by the member's words.
_COUNTERS = {
    "M0M1": "-0/-1",
    "M0M2": "-0/-2",
    "M1M1": "-1/-1",
    "M1M0": "-1/-0",
    "M2M1": "-2/-1",
    "M2M2": "-2/-2",
    "P0P1": "+0/+1",
    "P1P0": "+1/+0",
    "P1P1": "+1/+1",
    "P1P2": "+1/+2",
    "P2P2": "+2/+2",
}

# `SubType` members whose printed name is not the member's words.
_SUBTYPES = {
    "POWER_PLANT": "Power-Plant",
    "URZAS": "Urza's",
    "ASSEMBLY_WORKER": "Assembly-Worker",
    "ATAT": "AT-AT",
    "CTAN": "C'tan",
    "EL_AURIAN": "El-Aurian",
    "EXPANSION_SYMBOL": "Expansion-Symbol",
    "JEMHADAR": "Jem'Hadar",
    "KELDOR": "KelDor",
    "LADYOFPROPERETIQUETTE": "Lady of Proper Etiquette",
    "MINDLESS_ONE": "Mindless-One",
    "SHIAR": "Shi'ar",
    "TWILEK": "Twi'lek",
    "OBI_WAN": "Obi-Wan",
}

_COLOR_NAMES = {"WHITE": "W", "BLUE": "U", "BLACK": "B", "RED": "R", "GREEN": "G"}


def _untap_of_turn_2() -> Time:
    """Where XMage stops a test that never calls `setStopAt`."""
    return {"turn": 2, "step": "Untap"}


@dataclass
class Game:
    """What the calls of one test have said so far."""

    strict: bool = False
    keep_library: bool = False
    executed: bool = False
    life: dict[str, int] = field(default_factory=dict[str, int])
    setup: list[Setup] = field(default_factory=list[Setup])
    actions: list[Action] = field(default_factory=list[Action])
    attacks: list[Attack] = field(default_factory=list[Attack])
    blocks: list[Block] = field(default_factory=list[Block])
    answers: dict[str, Answers] = field(default_factory=dict[str, Answers])
    checks: list[Check] = field(default_factory=list[Check])
    stop: Time = field(default_factory=_untap_of_turn_2)


# Argument readers. Each gives the argument in the format's terms or raises.


def _int(value: Value) -> int:
    if type(value) is int:
        return value
    raise Unsupported("unresolved number")


def _bool(value: Value) -> bool:
    if isinstance(value, bool):
        return value
    raise Unsupported("unresolved boolean")


def _text(value: Value) -> str:
    if isinstance(value, str):
        return value
    raise Unsupported("unresolved string")


def _name(value: Value) -> str:
    """A card or permanent name, without the ways XMage picks one of several."""
    name = _text(value)
    if "@" in name or re.search(r":\d+$", name):
        raise Unsupported("alias")
    if name.endswith(("[no copy]", "[only copy]")):
        raise Unsupported("copy mark")
    if "$" in name:
        raise Unsupported("inline command")
    if re.match(r"[A-Z0-9]{3}-|.+-[A-Z0-9]{3}$", name):
        raise Unsupported("set code")
    return name


def _seat(value: Value) -> str:
    if isinstance(value, Player):
        return value.seat
    raise Unsupported("unresolved player")


def _member(value: Value, owner: str) -> str:
    if isinstance(value, Constant) and value.owner == owner:
        return value.name
    raise Unsupported(f"unresolved {owner}")


def _step(value: Value) -> str:
    name = _member(value, "PhaseStep")
    if name in _STEPS:
        return _STEPS[name]
    raise Unsupported("unresolved PhaseStep")


def _counter(value: Value) -> str:
    if isinstance(value, str):
        return value
    name = _member(value, "CounterType")
    return _COUNTERS.get(name, name.lower().replace("_", " "))


def _type(value: Value) -> str:
    return _member(value, "CardType").lower()


def _subtype(value: Value) -> str:
    name = _member(value, "SubType")
    words = " ".join(word.capitalize() for word in name.split("_"))
    return _SUBTYPES.get(name, words)


def _keyword(value: Value) -> str:
    if isinstance(value, Keyword):
        name = value.name.removesuffix("Ability")
        if name in _KEYWORDS:
            return re.sub(r"(?<=[a-z])(?=[A-Z])", " ", name).lower()
    raise Unsupported("ability that is not a keyword")


def _colors(value: Value) -> str:
    if isinstance(value, Color):
        letters = value.letters
    elif isinstance(value, Constant) and value.owner == "ObjectColor":
        letters = _COLOR_NAMES.get(value.name, "")
    else:
        letters = _text(value)
    if letters and set(letters) <= set("WUBRG"):
        return letters
    raise Unsupported("unresolved color")


def _player_named(text: str) -> str | None:
    match = re.fullmatch(r"(?:targetPlayer=)?Player([A-D])", text)
    return match[1] if match else None


def _targets(value: Value) -> list[Target]:
    """The targets of one string of `castSpell` or `activateAbility`."""
    if value is None:
        return []
    found: list[Target] = []
    for part in _text(value).split("^"):
        part = part.removeprefix("target=")
        if part == "NO_TARGET":
            continue
        if part.startswith("mode="):
            raise Unsupported("mode target")
        if part in _SKIPS:
            raise Unsupported("skipped target")
        if part.startswith("targetPlayer="):
            seat = _player_named(part)
            if seat is None:
                raise Unsupported("unresolved player")
            found.append({"player": seat})
        else:
            found.append(_name(part))
    return found


def _single(part: str) -> Single:
    """One entry of an answer queue."""
    if part in _SKIPS:
        return {"skip": True}
    if part in ("Yes", "No"):
        return part == "Yes"
    if match := re.fullmatch(r"X=(\d+)", part):
        return {"x": int(match[1])}
    if seat := _player_named(part):
        return {"player": seat}
    if part.startswith("mode="):
        raise Unsupported("mode target")
    if "@" in part:
        raise Unsupported("alias")
    if part.endswith(("[no copy]", "[only copy]")):
        raise Unsupported("copy mark")
    return part


def _answer(value: Value) -> Answer:
    parts = [_single(part) for part in _text(value).split("^")]
    return parts[0] if len(parts) == 1 else parts


def _queue(game: Game, seat: str, kind: str, entries: list[Answer]) -> None:
    answers = game.answers.setdefault(seat, {})
    if kind == "choices":
        answers.setdefault("choices", []).extend(entries)
    elif kind == "targets":
        answers.setdefault("targets", []).extend(entries)
    else:
        answers.setdefault("modes", []).extend(entries)


def _arity(args: list[Value], *counts: int) -> None:
    if len(args) not in counts:
        raise Unsupported("unknown overload")


# Setup and settings.


def _add_card(game: Game, args: list[Value]) -> None:
    _arity(args, 3, 4, 5)
    zone = _member(args[0], "Zone").lower()
    if zone not in ZONES:
        raise Unsupported(f"zone {zone}")
    game.setup.append(
        {
            "player": _seat(args[1]),
            "zone": zone,
            "card": _name(args[2]),
            "count": _int(args[3]) if len(args) > 3 else 1,
            "tapped": _bool(args[4]) if len(args) > 4 else False,
        }
    )


def _set_life(game: Game, args: list[Value]) -> None:
    _arity(args, 2)
    seat, life = _seat(args[0]), _int(args[1])
    game.life[seat] = life


def _set_strict(game: Game, args: list[Value]) -> None:
    _arity(args, 1)
    game.strict = _bool(args[0])


def _set_stop(game: Game, args: list[Value]) -> None:
    _arity(args, 2)
    game.stop = {"turn": _int(args[0]), "step": _step(args[1])}


def _set_stop_turn(game: Game, args: list[Value]) -> None:
    _arity(args, 1)
    game.stop = {"turn": _int(args[0]), "step": "Untap"}


def _empty_library(game: Game, args: list[Value]) -> None:
    _arity(args, 1)
    _seat(args[0])
    game.keep_library = True


def _execute(game: Game, args: list[Value]) -> None:
    _arity(args, 0)
    if game.executed:
        raise Unsupported("second execute")
    game.executed = True


def _nothing(game: Game, args: list[Value]) -> None:
    """A call that changes nothing Vellum's player does differently."""


# Actions.


def _timed(args: list[Value]) -> tuple[str, int, str]:
    return _seat(args[2]), _int(args[0]), _step(args[1])


def _action(args: list[Value], do: str) -> Action:
    seat, turn, step = _timed(args)
    return {"player": seat, "turn": turn, "step": step, "do": do}


def _wait(seat: str, turn: int, step: str, one: bool) -> Action:
    action: Action = {"player": seat, "turn": turn, "step": step, "do": "wait"}
    if one:
        action["count"] = 1
    return action


def _play_land(game: Game, args: list[Value]) -> None:
    _arity(args, 4)
    action = _action(args, "play_land")
    action["card"] = _name(args[3])
    game.actions.append(action)


def _cast(game: Game, args: list[Value]) -> None:
    _arity(args, 4, 5, 6, 7)
    action = _action(args, "cast")
    action["card"] = _name(args[3])
    wait = False
    targets: list[Target] = []
    rest = args[4:]
    # A name of its own, because Pyre does not narrow the type of `rest[0]`.
    first = rest[0] if rest else None
    if isinstance(first, bool):
        _arity(rest, 1)
        wait = first
    elif isinstance(first, Player):
        if len(rest) > 1:
            raise Unsupported("mana in pool")
        targets = [{"player": first.seat}]
    elif rest:
        targets = _targets(rest[0])
        if len(rest) == 2 and isinstance(rest[1], bool):
            wait = rest[1]
        elif len(rest) > 1:
            if rest[1] is not None:
                action["on_stack"] = _name(rest[1])
            if len(rest) > 2:
                _while_on_stack(rest[2])
    if targets:
        action["targets"] = targets
    game.actions.append(action)
    if wait:
        game.actions.append(
            _wait(action["player"], action["turn"], action["step"], False)
        )


def _while_on_stack(value: Value) -> None:
    """The seventh argument: a `StackClause`, or the spell that must be on top."""
    if isinstance(value, Constant) and value.owner == "StackClause":
        if value.name != "WHILE_ON_STACK":
            raise Unsupported("stack clause")
    elif value not in (None, ""):
        raise Unsupported("spell on top of the stack")


def _activate(game: Game, args: list[Value]) -> None:
    if len(args) < 4:
        raise Unsupported("unknown overload")
    action = _action(args, "activate")
    ability = _text(args[3])
    if "$" in ability or "@" in ability:
        raise Unsupported("inline command")
    action["ability"] = ability
    targets: list[Target] = []
    rest = args[4:]
    first = rest[0] if rest else None
    if len(rest) == 1 and isinstance(first, Player):
        targets = [{"player": first.seat}]
    elif len(rest) == 2 or (len(rest) == 3 and isinstance(rest[2], Constant)):
        # Java picks `(targetName, spellOnStack)` over `String... targetNames`.
        targets = _targets(rest[0])
        if rest[1] not in (None, ""):
            action["on_stack"] = _name(rest[1])
        if len(rest) == 3:
            _while_on_stack(rest[2])
    else:
        for value in rest:
            targets += _targets(value)
    if targets:
        action["targets"] = targets
    game.actions.append(action)


def _mana(game: Game, args: list[Value]) -> None:
    _arity(args, 4, 5)
    action = _action(args, "mana")
    action["ability"] = _text(args[3])
    for _ in range(_int(args[4]) if len(args) > 4 else 1):
        game.actions.append(action.copy())


def _wait_stack(game: Game, args: list[Value]) -> None:
    _arity(args, 2, 3, 4)
    turn, step = _int(args[0]), _step(args[1])
    third = args[2] if len(args) > 2 else None
    if isinstance(third, Player):
        one = _bool(args[3]) if len(args) > 3 else False
        game.actions.append(_wait(third.seat, turn, step, one))
        return
    # Without a player both players wait, once for each resolution asked for.
    _arity(args, 2, 3)
    last = args[2] if len(args) > 2 else False
    one = last if isinstance(last, bool) else True
    times = 1 if isinstance(last, bool) else _int(last)
    for _ in range(times):
        game.actions.extend(_wait(seat, turn, step, one) for seat in SEATS[:2])


def _concede(game: Game, args: list[Value]) -> None:
    _arity(args, 3)
    game.actions.append(_action(args, "concede"))


def _attack(game: Game, args: list[Value]) -> None:
    _arity(args, 3, 4)
    turn, seat, card = _int(args[0]), _seat(args[1]), _name(args[2])
    if card == "[attack_skip]":
        return
    attack: Attack = {"player": seat, "turn": turn, "card": card}
    if len(args) > 3:
        defender = args[3]
        attack["defender"] = (
            PlayerRef(player=defender.seat)
            if isinstance(defender, Player)
            else _name(defender)
        )
    game.attacks.append(attack)


def _attack_skip(game: Game, args: list[Value]) -> None:
    """A test player attacks and blocks with nothing that the test does not name."""
    _arity(args, 2)


def _block(game: Game, args: list[Value]) -> None:
    _arity(args, 4)
    turn, seat = _int(args[0]), _seat(args[1])
    blocker, attacker = _name(args[2]), _name(args[3])
    if blocker != "[block_skip]":
        game.blocks.append(
            {"player": seat, "turn": turn, "card": blocker, "attacker": attacker}
        )


# Answers.


def _set_choice(game: Game, args: list[Value]) -> None:
    _arity(args, 2, 3)
    seat = _seat(args[0])
    choice = args[1]
    answer: Answer = choice if isinstance(choice, bool) else _answer(choice)
    times = _int(args[2]) if len(args) > 2 else 1
    _queue(game, seat, "choices", [answer] * times)


def _set_amounts(game: Game, args: list[Value]) -> None:
    if len(args) < 2:
        raise Unsupported("unknown overload")
    seat = _seat(args[0])
    amounts: list[Answer] = [Amount(amount=_int(value)) for value in args[1:]]
    _queue(game, seat, "choices", amounts)


def _set_mode(game: Game, args: list[Value]) -> None:
    _arity(args, 2)
    _queue(game, _seat(args[0]), "modes", [_answer(args[1])])


def _add_target(game: Game, args: list[Value]) -> None:
    _arity(args, 2, 3)
    seat = _seat(args[0])
    target = args[1]
    answer: Answer = (
        PlayerRef(player=target.seat)
        if isinstance(target, Player)
        else _answer(target)
    )
    times = _int(args[2]) if len(args) > 2 else 1
    _queue(game, seat, "targets", [answer] * times)


def _add_target_amount(game: Game, args: list[Value]) -> None:
    _arity(args, 2, 3)
    seat = _seat(args[0])
    target = args[1]
    if target == "[target_skip]":
        _queue(game, seat, "targets", [{"skip": True}])
        return
    _arity(args, 3)
    entry: Single = (
        PlayerRef(player=target.seat)
        if isinstance(target, Player)
        else _single(_text(target))
    )
    split: list[Single] = [entry, Amount(amount=_int(args[2]))]
    _queue(game, seat, "targets", [split])


Handler = Callable[[Game, list[Value]], None]

# The calls that come before `execute`, or are it.
BEFORE: dict[str, Handler] = {
    "addCard": _add_card,
    "setLife": _set_life,
    "setStrictChooseMode": _set_strict,
    "setStopAt": _set_stop,
    "setStopOnTurn": _set_stop_turn,
    "removeAllCardsFromLibrary": _empty_library,
    # Hands hold only what the test adds, and a library keeps the test's order.
    "removeAllCardsFromHand": _nothing,
    "skipInitShuffling": _nothing,
    "playLand": _play_land,
    "castSpell": _cast,
    "activateAbility": _activate,
    "activateManaAbility": _mana,
    "waitStackResolved": _wait_stack,
    "concede": _concede,
    "attack": _attack,
    "attackSkip": _attack_skip,
    "block": _block,
    "blockSkip": _attack_skip,
    "setChoice": _set_choice,
    "setChoiceAmount": _set_amounts,
    "setModeChoice": _set_mode,
    "addTarget": _add_target,
    "addTargetAmount": _add_target_amount,
}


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
        _arity(args, 2, 3)
        if len(args) == 2 and isinstance(args[0], str) and not owned:
            return [_check(kind, card=_name(args[0]), value=_int(args[1]))]
        card = _name(args[1]) if len(args) == 3 else None
        return [_check(kind, player=_seat(args[0]), card=card, value=_int(args[-1]))]

    return make


def _life(args: list[Value]) -> list[Check]:
    _arity(args, 2)
    return [_check("life", player=_seat(args[0]), value=_int(args[1]))]


def _power_toughness(args: list[Value]) -> list[Check]:
    _arity(args, 4, 5)
    if len(args) == 5 and _member(args[4], "ComparisonScope") != "Any":
        raise Unsupported("comparison scope")
    value = [_int(args[2]), _int(args[3])]
    return [
        _check(
            "power_toughness", player=_seat(args[0]), card=_name(args[1]), value=value
        )
    ]


def _counters(args: list[Value]) -> list[Check]:
    _arity(args, 3, 4)
    player = None
    first = args[0]
    if isinstance(first, Player):
        player, args = first.seat, args[1:]
    elif len(args) == 4 and args[0] is None:
        args = args[1:]
    card = _name(args[0]) if len(args) == 3 else None
    return [
        _check(
            "counter_count",
            player=player,
            card=card,
            counter=_counter(args[-2]),
            value=_int(args[-1]),
        )
    ]


def _tapped(args: list[Value]) -> list[Check]:
    _arity(args, 2)
    return [_unless(_check("tapped", card=_name(args[0])), _bool(args[1]))]


def _ability(args: list[Value]) -> list[Check]:
    _arity(args, 4, 5)
    if len(args) == 5 and args[4] != 1:
        raise Unsupported("ability count")
    check = _check(
        "ability", player=_seat(args[0]), card=_name(args[1]), value=_keyword(args[2])
    )
    return [_unless(check, _bool(args[3]))]


def _card_type(args: list[Value]) -> list[Check]:
    _arity(args, 3)
    card = _name(args[0])
    kind = _check("type", card=card, value=_type(args[1]))
    last = args[2]
    if isinstance(last, bool):
        return [_unless(kind, last)]
    if last is None:
        return [kind]
    return [kind, _check("subtype", card=card, value=_subtype(last))]


def _of_card(kind: str, read: Callable[[Value], str], holds: bool) -> Make:
    def make(args: list[Value]) -> list[Check]:
        _arity(args, 2)
        return [
            _unless(_check(kind, card=_name(args[0]), value=read(args[1])), holds),
        ]

    return make


def _color(args: list[Value]) -> list[Check]:
    _arity(args, 4)
    check = _check(
        "color", player=_seat(args[0]), card=_name(args[1]), value=_colors(args[2])
    )
    return [_unless(check, _bool(args[3]))]


def _attached(args: list[Value]) -> list[Check]:
    _arity(args, 4)
    check = _check(
        "attached_to",
        player=_seat(args[0]),
        card=_name(args[1]),
        value=_name(args[2]),
    )
    return [_unless(check, _bool(args[3]))]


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
    "assertAbility": _ability,
    "assertType": _card_type,
    "assertNotType": _of_card("type", _type, holds=False),
    "assertSubtype": _of_card("subtype", _subtype, holds=True),
    "assertNotSubtype": _of_card("subtype", _subtype, holds=False),
    "assertColor": _color,
    "assertAttachedTo": _attached,
}


# A `check*` call's arguments after `(name, turn, step, player)`, for the actor `seat`.
Timed = Callable[[str, list[Value]], Check]


def _timed_life(seat: str, args: list[Value]) -> Check:
    _arity(args, 1)
    return _check("life", player=seat, value=_int(args[0]))


def _timed_count(kind: str, named: bool) -> Timed:
    def make(seat: str, args: list[Value]) -> Check:
        _arity(args, 2 if named else 1)
        card = _name(args[0]) if named else None
        return _check(kind, player=seat, card=card, value=_int(args[-1]))

    return make


def _timed_permanents(seat: str, args: list[Value]) -> Check:
    _arity(args, 2, 3)
    if len(args) == 3 and _seat(args[0]) != seat:
        raise Unsupported("check of another player's permanents")
    return _check(
        "permanent_count", player=seat, card=_name(args[-2]), value=_int(args[-1])
    )


def _timed_counters(seat: str, args: list[Value]) -> Check:
    _arity(args, 3)
    return _check(
        "counter_count",
        player=seat,
        card=_name(args[0]),
        counter=_counter(args[1]),
        value=_int(args[2]),
    )


def _timed_pt(seat: str, args: list[Value]) -> Check:
    _arity(args, 3)
    value = [_int(args[1]), _int(args[2])]
    return _check("power_toughness", player=seat, card=_name(args[0]), value=value)


def _timed_of_card(kind: str, read: Callable[[Value], str]) -> Timed:
    def make(seat: str, args: list[Value]) -> Check:
        _arity(args, 3)
        check = _check(kind, player=seat, card=_name(args[0]), value=read(args[1]))
        return _unless(check, _bool(args[2]))

    return make


def _timed_playable(seat: str, args: list[Value]) -> Check:
    _arity(args, 2)
    check = _check("playable", player=seat, ability=_text(args[0]))
    return _unless(check, _bool(args[1]))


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
    "checkColor": _timed_of_card("color", _colors),
    "checkType": _timed_of_card("type", _type),
    "checkSubType": _timed_of_card("subtype", _subtype),
    "checkAbility": _timed_of_card("ability", _keyword),
    "checkPlayableAbility": _timed_playable,
}


def apply(game: Game, name: str, args: list[Value]) -> None:
    """Add what the call `name(args)` says to `game`."""
    if handler := BEFORE.get(name):
        if game.executed:
            raise Unsupported("call after execute")
        handler(game, args)
    elif name == "execute":
        _execute(game, args)
    elif make := ASSERTS.get(name):
        if not game.executed:
            raise Unsupported("assert before execute")
        game.checks.extend(make(args))
    elif timed := CHECKS.get(name):
        if game.executed:
            raise Unsupported("call after execute")
        if len(args) < 4:
            raise Unsupported("unknown overload")
        seat, turn, step = _seat(args[3]), _int(args[1]), _step(args[2])
        check = timed(seat, args[4:])
        check["at"] = {"turn": turn, "step": step}
        check["after"] = len(game.actions)
        game.checks.append(check)
    elif name.startswith("show"):
        return
    elif name.startswith("addCustom"):
        raise Unsupported("custom card")
    elif name.startswith("aiPlay"):
        raise Unsupported("AI play")
    elif name.startswith("rollback"):
        raise Unsupported("rollback")
    else:
        raise Unsupported(f"call {name}")

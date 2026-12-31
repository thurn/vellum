"""What each call of XMage's test API does to the record of a test.

The overloads and their meanings are those of `CardTestPlayerAPIImpl.java`, and the
spellings inside strings (`^`, `targetPlayer=`, `[choice_skip]`) those of
`TestPlayer.java`, both in XMage's `Mage.Tests`. A call that the format can't say raises
`Unsupported` before it changes the record.
"""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass, field

from .xmage_test_checks import (
    ASSERTS,
    CHECKS,
)
from .xmage_test_format import (
    SEATS,
    ZONES,
    Action,
    Amount,
    Answer,
    Answers,
    Attack,
    Block,
    Check,
    PlayerRef,
    Setup,
    Single,
    Target,
    Time,
)
from .xmage_test_values import (
    Constant,
    Player,
    Unsupported,
    Value,
    arity,
    as_answer,
    as_bool,
    as_int,
    as_member,
    as_name,
    as_seat,
    as_single,
    as_step,
    as_targets,
    as_text,
)


def _untap_of_turn_2() -> Time:
    """Where XMage stops a test that never calls `setStopAt`."""
    return {"turn": 2, "step": "Untap"}


@dataclass
class Game:
    """What the calls of one test have said so far."""

    seats: int = 2
    strict: bool = False
    keep_library: set[str] = field(default_factory=set[str])
    executed: bool = False
    life: dict[str, int] = field(default_factory=dict[str, int])
    setup: list[Setup] = field(default_factory=list[Setup])
    actions: list[Action] = field(default_factory=list[Action])
    attacks: list[Attack] = field(default_factory=list[Attack])
    blocks: list[Block] = field(default_factory=list[Block])
    answers: dict[str, Answers] = field(default_factory=dict[str, Answers])
    checks: list[Check] = field(default_factory=list[Check])
    stop: Time = field(default_factory=_untap_of_turn_2)


def _queue(game: Game, seat: str, kind: str, entries: list[Answer]) -> None:
    answers = game.answers.setdefault(seat, {})
    if kind == "choices":
        answers.setdefault("choices", []).extend(entries)
    elif kind == "targets":
        answers.setdefault("targets", []).extend(entries)
    else:
        answers.setdefault("modes", []).extend(entries)


# Setup and settings.


def _add_card(game: Game, args: list[Value]) -> None:
    arity(args, 3, 4, 5)
    zone = as_member(args[0], "Zone").lower()
    if zone not in ZONES:
        raise Unsupported(f"zone {zone}")
    game.setup.append(
        {
            "player": as_seat(args[1]),
            "zone": zone,
            "card": as_name(args[2]),
            "count": as_int(args[3]) if len(args) > 3 else 1,
            "tapped": as_bool(args[4]) if len(args) > 4 else False,
        }
    )


def _set_life(game: Game, args: list[Value]) -> None:
    arity(args, 2)
    seat, life = as_seat(args[0]), as_int(args[1])
    game.life[seat] = life


def _set_strict(game: Game, args: list[Value]) -> None:
    arity(args, 1)
    game.strict = as_bool(args[0])


def _set_stop(game: Game, args: list[Value]) -> None:
    arity(args, 2)
    game.stop = {"turn": as_int(args[0]), "step": as_step(args[1])}


def _set_stop_turn(game: Game, args: list[Value]) -> None:
    arity(args, 1)
    game.stop = {"turn": as_int(args[0]), "step": "Untap"}


def _empty_library(game: Game, args: list[Value]) -> None:
    arity(args, 1)
    game.keep_library.add(as_seat(args[0]))


def _execute(game: Game, args: list[Value]) -> None:
    arity(args, 0)
    if game.executed:
        raise Unsupported("second execute")
    game.executed = True


def _nothing(game: Game, args: list[Value]) -> None:
    """A call that changes nothing Vellum's player does differently."""


# Actions.


def _timed(args: list[Value]) -> tuple[str, int, str]:
    return as_seat(args[2]), as_int(args[0]), as_step(args[1])


def _action(args: list[Value], do: str) -> Action:
    seat, turn, step = _timed(args)
    return {"player": seat, "turn": turn, "step": step, "do": do}


def _wait(seat: str, turn: int, step: str, one: bool) -> Action:
    action: Action = {"player": seat, "turn": turn, "step": step, "do": "wait"}
    if one:
        action["count"] = 1
    return action


def _play_land(game: Game, args: list[Value]) -> None:
    arity(args, 4)
    action = _action(args, "play_land")
    action["card"] = as_name(args[3])
    game.actions.append(action)


def _cast(game: Game, args: list[Value]) -> None:
    arity(args, 4, 5, 6, 7)
    action = _action(args, "cast")
    action["card"] = as_name(args[3])
    wait = False
    targets: list[Target] = []
    rest = args[4:]
    # A name of its own, because Pyre does not narrow the type of `rest[0]`.
    first = rest[0] if rest else None
    if isinstance(first, bool):
        arity(rest, 1)
        wait = first
    elif isinstance(first, Player):
        if len(rest) > 1:
            raise Unsupported("mana in pool")
        targets = [{"player": first.seat}]
    elif rest:
        targets = as_targets(rest[0])
        if len(rest) == 2 and isinstance(rest[1], bool):
            wait = rest[1]
        elif len(rest) > 1:
            if rest[1] is not None:
                action["on_stack"] = as_name(rest[1])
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
    ability = as_text(args[3])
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
        targets = as_targets(rest[0])
        if rest[1] not in (None, ""):
            action["on_stack"] = as_name(rest[1])
        if len(rest) == 3:
            _while_on_stack(rest[2])
    else:
        for value in rest:
            targets += as_targets(value)
    if targets:
        action["targets"] = targets
    game.actions.append(action)


def _mana(game: Game, args: list[Value]) -> None:
    arity(args, 4, 5)
    action = _action(args, "mana")
    action["ability"] = as_text(args[3])
    for _ in range(as_int(args[4]) if len(args) > 4 else 1):
        game.actions.append(action.copy())


def _wait_stack(game: Game, args: list[Value]) -> None:
    arity(args, 2, 3, 4)
    turn, step = as_int(args[0]), as_step(args[1])
    third = args[2] if len(args) > 2 else None
    if isinstance(third, Player):
        one = as_bool(args[3]) if len(args) > 3 else False
        game.actions.append(_wait(third.seat, turn, step, one))
        return
    # Without a player both players wait, once for each resolution asked for.
    arity(args, 2, 3)
    last = args[2] if len(args) > 2 else False
    one = last if isinstance(last, bool) else True
    times = 1 if isinstance(last, bool) else as_int(last)
    for _ in range(times):
        game.actions.extend(
            _wait(seat, turn, step, one) for seat in SEATS[: game.seats]
        )


def _concede(game: Game, args: list[Value]) -> None:
    arity(args, 3)
    game.actions.append(_action(args, "concede"))


def _attack(game: Game, args: list[Value]) -> None:
    arity(args, 3, 4)
    turn, seat, card = as_int(args[0]), as_seat(args[1]), as_name(args[2])
    if card == "[attack_skip]":
        return
    attack: Attack = {"player": seat, "turn": turn, "card": card}
    if len(args) > 3:
        defender = args[3]
        attack["defender"] = (
            PlayerRef(player=defender.seat)
            if isinstance(defender, Player)
            else as_name(defender)
        )
    game.attacks.append(attack)


def _attack_skip(game: Game, args: list[Value]) -> None:
    """A test player attacks and blocks with nothing that the test does not name."""
    arity(args, 2)


def _block(game: Game, args: list[Value]) -> None:
    arity(args, 4)
    turn, seat = as_int(args[0]), as_seat(args[1])
    blocker, attacker = as_name(args[2]), as_name(args[3])
    if blocker != "[block_skip]":
        game.blocks.append(
            {"player": seat, "turn": turn, "card": blocker, "attacker": attacker}
        )


# Answers.


def _set_choice(game: Game, args: list[Value]) -> None:
    arity(args, 2, 3)
    seat = as_seat(args[0])
    choice = args[1]
    answer: Answer = choice if isinstance(choice, bool) else as_answer(choice)
    times = as_int(args[2]) if len(args) > 2 else 1
    _queue(game, seat, "choices", [answer] * times)


def _set_amounts(game: Game, args: list[Value]) -> None:
    if len(args) < 2:
        raise Unsupported("unknown overload")
    seat = as_seat(args[0])
    amounts: list[Answer] = [Amount(amount=as_int(value)) for value in args[1:]]
    _queue(game, seat, "choices", amounts)


def _set_mode(game: Game, args: list[Value]) -> None:
    arity(args, 2)
    _queue(game, as_seat(args[0]), "modes", [as_answer(args[1])])


def _add_target(game: Game, args: list[Value]) -> None:
    arity(args, 2, 3)
    seat = as_seat(args[0])
    target = args[1]
    answer: Answer = (
        PlayerRef(player=target.seat)
        if isinstance(target, Player)
        else as_answer(target)
    )
    times = as_int(args[2]) if len(args) > 2 else 1
    _queue(game, seat, "targets", [answer] * times)


def _add_target_amount(game: Game, args: list[Value]) -> None:
    arity(args, 2, 3)
    seat = as_seat(args[0])
    target = args[1]
    if target == "[target_skip]":
        _queue(game, seat, "targets", [{"skip": True}])
        return
    arity(args, 3)
    entry: Single = (
        PlayerRef(player=target.seat)
        if isinstance(target, Player)
        else as_single(as_text(target))
    )
    split: list[Single] = [entry, Amount(amount=as_int(args[2]))]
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
        seat, turn, step = as_seat(args[3]), as_int(args[1]), as_step(args[2])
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

"""XMage commands for a cost that removes counters from permanents: counters of any kind from
the source, counters of one kind or of any from among permanents its player chooses, and X
counters from one permanent.
"""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from . import xmage_classes
from .card_facts import Json, Unsupported
from .xmage_java import java_string
from .xmage_optional import emit_move_any_counters

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position

PURPOSE = "remove-counters-among"
# How many counters a spell's caster removes so that it costs less.
FOR_REDUCTION = "remove-counters-for-reduction"
# The parts of a cost that take counters from permanents its player chooses: from among them, and
# all from one of them.
AMONG, FROM_ONE = "RemoveCounter", "RemoveCountersFromOne"


def payer_name(asked: str, of: str | None, p: Position) -> str | None:
    """The card offering a counter payment on the stack (spell or triggered/activated ability)."""
    if asked != "pay-any-counters":
        return None
    if of:
        return of
    return cast(str, p.stack[-1]["name"]) if p.stack else None


def number_answer(who: str, payer: str | None, n: int, at: str) -> list[str]:
    """The commands that answer `n` to a number XMage asks with `getAmount`. `payer` is the card
    that offers a payment of any number of counters, if that is what is asked: a class that says
    "you may pay one or more {E}" asks yes or no first and then a number from 1. It asks no number
    of a player with one counter to pay, so a payment of 1 is answered only if the question comes
    by the step `at`."""
    number = f'setChoice({who}, "X={n}");'
    if payer is None or not xmage_classes.pays_one_or_more(payer):
        return [number]
    if n == 0:
        return [f"setChoice({who}, false);"]
    if n == 1:
        number = f'setOptionalChoice({who}, {at}, "X=1");'
    return [f"setChoice({who}, true);", number]


def queue_number(
    exporter: Exporter, who: str, asked: object, pick: Json, p: Position, of: str | None
) -> bool:
    """Queue answers XMage takes as numbers from `getAmount`."""
    if asked == FOR_REDUCTION:
        for_reduction(exporter, who, cast(int, pick["n"]))
        return True
    if asked == "bid-life":
        life_bid(exporter, who, cast(int, pick["n"]))
        return True
    if not isinstance(asked, str) or asked not in (
        "pay-any-counters",
        "pay-any-life",
        "put-counters",
        "choose-number",
        "read-ahead",
    ):
        return False
    n = cast(int, pick["n"])
    if not 0 <= n <= 2**31 - 1:
        raise Unsupported(f"{n} counters: outside XMage's integer range")
    if asked == "choose-number" and secret_guess(exporter, who, p, of, n):
        return True
    if asked == "put-counters" and emit_move_any_counters(exporter, who, p, of, n):
        return True
    payer = payer_name(asked, of, p)
    for line in number_answer(who, payer, n, exporter.at(p)):
        exporter.emit(line)
    return True


# What `TheToymakersTrapEffect` asks an opponent about the number its controller chose.
GUESSED_NUMBER = '"Guess which number was chosen"'


def secret_guess(
    exporter: Exporter, who: str, p: Position, of: str | None, n: int
) -> bool:
    """Queue a number chosen in secret, or an opponent's guess of it, which XMage asks for as one of
    a list of words. After the number it asks the controller which opponent guesses, even where
    only one can, which Vellum does not ask."""
    source = of or (cast(str, p.stack[-1]["name"]) if p.stack else None)
    if source is None or not xmage_classes.uses(source, GUESSED_NUMBER):
        return False
    exporter.emit(f"setChoice({who}, {java_string(str(n))});")
    if (
        p.stack
        and exporter.player(p.stack[-1]["controller"]) == who
        and len(p.creatures) == 2
    ):
        other = "PlayerB" if who == "playerA" else "PlayerA"
        exporter.emit(f"setChoice({who}, {java_string(other)});")
    return True


def for_reduction(exporter: Exporter, who: str, n: int) -> None:
    """XMage announces the X of its `RemoveVariableCountersTargetCost`, and takes the counters as a
    cost that removes a fixed number of them does, asking for nothing where X is 0."""
    exporter.emit(f'setChoice({who}, "X={n}");')
    if n == 0:
        return
    following = exporter.trace[exporter.index + 1 : exporter.index + 2]
    if not following or following[0].purpose != PURPOSE:
        raise Unsupported("counters taken from among permanents without a choice")
    exporter.counters_from_one = False
    exporter.counters_among = (n, [])


def life_bid(exporter: Exporter, who: str, n: int) -> None:
    """XMage asks for the opening bid, then asks whether to raise before each later amount."""
    high: int | None = None
    index = exporter.index
    while index > 0 and exporter.trace[index - 1].purpose == "bid-life":
        index -= 1
        action = exporter.actions[index]
        if action.get("action") == "Answer":
            prior = cast(int, cast(Json, action["pick"])["n"])
            high = max(high, prior) if high is not None else prior
    if high is not None:
        exporter.emit(f"setChoice({who}, {'true' if n > high else 'false'});")
        if n <= high:
            return
    exporter.emit(f'setChoice({who}, "X={n}");')


def cost_parts(exporter: Exporter, card: str, how: str, index: int) -> list[Json]:
    ability = exporter.cards.ability(card, how, index) or {}
    return cast(list[Json], cast(Json, ability.get("cost") or {}).get("parts", []))


def cast_option_parts(
    exporter: Exporter, card: str, face: int, costs: int
) -> list[Json]:
    """The parts of the casting options of `face` that the bits `costs` name."""
    return [
        part
        for option in exporter.cards.casting(card, face)
        if costs >> cast(int, option["bit"]) & 1
        for part in cast(list[Json], option.get("counters_among", []))
    ]


def activated(exporter: Exporter, card: str, how: str, index: int) -> None:
    """Notes how many counters the cost of an ability just activated takes from among
    permanents. XMage always asks which permanents they come from, where Vellum asks nothing
    when there is one way to pay, so such a payment has no pick to export."""
    starts_paying(exporter, cost_parts(exporter, card, how, index))


def starts_paying(exporter: Exporter, parts: list[Json]) -> None:
    """[`activated`] for the `parts` of any cost, a spell's too."""
    for part in parts:
        if part.get("of") != "Chosen" or part["action"] not in (AMONG, FROM_ONE):
            continue
        exporter.counters_from_one = part["action"] == FROM_ONE
        if part.get("exactly_x"):
            x = announced_x(exporter)
            if x > 0:
                exporter.counters_among = (x, [])
            continue
        following = exporter.trace[exporter.index + 1 : exporter.index + 2]
        if not following or following[0].purpose != PURPOSE:
            raise Unsupported("counters taken from among permanents without a choice")
        exporter.counters_among = (cast(int, part["count"]), [])


def announced_x(exporter: Exporter) -> int:
    """The X that the answers after the current activation announce for "remove X +1/+1 counters
    from among creatures you control". Vellum asks for it before the targets and the counters,
    and settles it unasked where no creature has a counter, so that X is 0. XMage takes nothing
    for an X of 0, and for a larger one always asks which permanents the counters come from.
    """
    x, picks = 0, 0
    for at in range(exporter.index + 1, len(exporter.actions)):
        action = exporter.actions[at]
        if action["action"] == "Assert":
            continue
        if action["action"] != "Answer":
            break
        if action["kind"] == "X":
            x = cast(int, cast(Json, action["pick"])["n"])
        picks += exporter.trace[at].purpose == PURPOSE
    if x > 0 and picks == 0:
        raise Unsupported("X counters taken from among permanents without a choice")
    return x


def picked(exporter: Exporter, who: str, p: Position, card: str) -> None:
    """One counter from `card`. XMage's `RemoveCounterCost` first chooses its permanents, one or
    more, then asks how many counters to take from each that has more than one while more than
    one is still to take. The answers wait for the last pick, since each permanent is named
    once however many counters it gives."""
    if exporter.counters_among is None:
        raise Unsupported("counters from among permanents outside an activation")
    count, picks = exporter.counters_among
    # Vellum asks once for the permanent that gives every counter.
    picks.extend([card] * (count if exporter.counters_from_one else 1))
    following = exporter.trace[exporter.index + 1 : exporter.index + 2]
    if following and following[0].purpose == PURPOSE:
        return
    exporter.counters_among = None
    for line in commands(who, exporter.at(p), count, picks):
        exporter.emit(line)


def commands(who: str, at: str, count: int, picks: list[str]) -> list[str]:
    """The commands for `picks`, a permanent for each of `count` counters."""
    if len(picks) != count:
        raise Unsupported("counters from among permanents with some left unasked")
    permanents = list(dict.fromkeys(picks))
    lines = [f"setChoice({who}, {java_string(name)});" for name in permanents]
    if len(permanents) < count:
        # XMage asks for no more once no other permanent has a counter.
        lines.append(f"setOptionalChoice({who}, {at}, TestPlayer.CHOICE_SKIP);")
    left = count
    for name in permanents:
        taken = picks.count(name)
        if taken > 1:
            lines.append(f"setChoiceAmount({who}, {taken});")
        elif left > 1:
            # Asked only where the permanent has a second counter.
            lines.append(f'setOptionalChoice({who}, {at}, "X=1");')
        left -= taken
    return lines


def remove_any_counters(
    exporter: Exporter, who: str, card: str, how: str, index: int
) -> None:
    """XMage's `RemoveCountersSourceCost` of counters of any kind asks how many of each kind on
    the source to remove (`getMultiAmount`), even of one kind. Vellum asks the kind only where
    the source has two or more kinds, and that answer is refused (`xmage_answer`), so here the
    source has one kind and every counter the part removes comes from it."""
    ability = exporter.cards.ability(card, how, index) or {}
    for part in cast(
        list[Json], cast(Json, ability.get("cost") or {}).get("parts", [])
    ):
        if part.get("of") != "This" or part.get("counter") is not None:
            continue
        if part["action"] == "RemoveCounter":
            exporter.emit(f"setChoiceAmount({who}, 1);")
        elif part["action"] == "RemoveCounters":
            exporter.emit(f"setChoiceAmount({who}, {cast(int, part['count'])});")

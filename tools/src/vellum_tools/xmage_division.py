"""Read the announced division of damage or counters from a Vellum cast."""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from . import distribution, xmage_classes
from .card_facts import Json, Unsupported
from .xmage_java import REPEATED, java_string
from .xmage_trace import Position

if TYPE_CHECKING:
    from .xmage import Exporter

DIVISION_PURPOSES: tuple[str, ...] = ("divide-damage", distribution.PURPOSE)
ANNOUNCEMENT_KINDS = ("Mode", "X", "TargetCount", "Target")


def announcements(exporter: Exporter) -> list[Json]:
    """Casting answers in order, including earlier forced answers at each action."""
    first = exporter.index + 1
    if first < len(exporter.trace) and exporter.trace[first].purpose in REPEATED:
        first += 1
    answers = []
    for action, position in zip(exporter.actions[first:], exporter.trace[first:]):
        answers.extend(
            forced for forced in position.forced if forced["kind"] in ANNOUNCEMENT_KINDS
        )
        if action["action"] == "Assert":
            continue
        if action["action"] != "Answer" or (
            action["kind"] not in ANNOUNCEMENT_KINDS
            and position.purpose not in DIVISION_PURPOSES
        ):
            break
        answers.append(action)
    return answers


def number(answer: Json) -> int:
    return cast(int, cast(Json, answer["pick"])["n"])


def waiting(
    exporter: Exporter, card: str, activated: list[Json]
) -> tuple[list[Json], int] | None:
    """The division of X that a trigger of `card` announces once the ability being activated
    resolves, such as "when this becomes monstrous", with the X it was activated with.
    """
    later = [e for e in exporter.cards.instructions(card) if e.get("divided") == "X"]
    x = next((number(a) for a in announcements(exporter) if a["kind"] == "X"), None)
    if not later or x is None or any("divided" in effect for effect in activated):
        return None
    return later, x


def queue_cast(
    exporter: Exporter, who: str, position: Position, card: str, face: int, costs: int
) -> None:
    """Queue the shares of a spell whose selected targets take amounts in XMage."""
    instructions = exporter.cards.instructions(card, face)
    if not any("divided" in instruction for instruction in instructions):
        return
    kicker = exporter.cards.casting_bit(card, "Kicker", face)
    if (
        kicker is not None
        and not costs & (1 << kicker)
        and xmage_classes.uses(card, "ConditionalTargetAdjuster(KickedCondition.ONCE,")
        and xmage_classes.uses(
            card, "new TargetCreaturePermanent(), new TargetAnyTargetAmount("
        )
    ):
        # The target adjuster enables the divided targets only after paying kicker.
        return
    queue(exporter, instructions, who, position)


def queue(
    exporter: Exporter,
    instructions: list[Json],
    who: str,
    position: Position,
    x: int | None = None,
) -> None:
    """XMage chooses each target together with its share of the announced total.
    `instructions` are those of the spell or activated ability being announced."""
    divisions = [effect for effect in instructions if "divided" in effect]
    if not divisions:
        return
    answers = announcements(exporter)
    modes = {
        number(a)
        for a in answers
        if a["kind"] == "Mode" and "n" in cast(Json, a["pick"])
    }
    chosen = [
        d for d in divisions if "division_mode" not in d or d["division_mode"] in modes
    ]
    if not chosen:
        return
    if len(chosen) != 1:
        raise Unsupported("more than one division on the chosen modes")
    divided = chosen[0]["divided"]
    if divided == "X":
        value = next((number(a) for a in answers if a["kind"] == "X"), x)
        if value is None:
            raise Unsupported("divided effect without an announced X")
        divided = value
    elif isinstance(divided, dict):
        # "X damage", times a number once the announced X reaches another.
        value = next((number(a) for a in answers if a["kind"] == "X"), None)
        if value is None:
            raise Unsupported("divided effect without an announced X")
        rule = cast(Json, divided)
        times = cast(int, rule["times"]) if value >= cast(int, rule["from"]) else 1
        divided = value * times
    if not isinstance(divided, int):
        raise Unsupported("a divided total the export cannot work out")

    targets = [a for a in answers if a["kind"] == "Target"]
    shares = iter(number(a) for a in answers if a["kind"] == "ChooseObject")
    remaining = divided
    for index, answer in enumerate(targets):
        if exporter.player(answer["player"]) != who:
            raise Unsupported("another player chooses a divided effect's target")
        pick = cast(Json, answer["pick"])
        if "card" in pick:
            name = position.object_name(cast(str, pick["card"]))
        elif "player" in pick:
            name = f"targetPlayer=P{exporter.player(pick['player'])[1:]}"
        else:
            raise Unsupported("a divided effect's target that is not a card or player")
        others = len(targets) - index - 1
        if not others:
            share = remaining
        elif remaining == others + 1:
            share = 1
        else:
            share = next(shares, 0)
        if not 1 <= share <= remaining - others:
            raise Unsupported(
                "a divided effect without an announced share for each target"
            )
        exporter.emit(f"addTargetAmount({who}, {java_string(name)}, {share});")
        remaining -= share
    if remaining or next(shares, None) is not None:
        raise Unsupported("the announced division does not match the total")
    exporter.taken.update(id(a) for a in answers if a["kind"] not in ("Mode", "X"))


def resolving(exporter: Exporter, who: str, position: Position) -> None:
    """XMage asks which permanents get counters distributed on resolution together with the
    share of each, and asks nothing about a permanent that gets none. A trigger's division
    that waited for this resolution ([`waiting`]) is announced now."""
    if exporter.division is not None:
        instructions, x = exporter.division
        exporter.division = None
        queue(exporter, instructions, who, position, x)
    later = cast("list[Json]", exporter.entry["trace"])[exporter.index + 1 :]
    shares = distribution.shares(exporter.cards, position.stack, later)
    if shares is None:
        return
    for share in shares:
        name = java_string(position.object_name(cast(str, share["card"])))
        exporter.emit(f"addTargetAmount({who}, {name}, {share['count']});")
    for index in range(exporter.index + 1, len(exporter.actions)):
        if exporter.trace[index].kind == "Priority":
            break
        if exporter.trace[index].purpose == distribution.PURPOSE:
            exporter.taken.add(id(exporter.actions[index]))

"""Read the announced division of damage or counters from a Vellum cast."""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from . import distribution, xmage_classes
from .card_facts import Cards, Json, Unsupported
from .xmage_java import REPEATED, java_string
from .xmage_retarget import target_command
from .xmage_trace import Position

if TYPE_CHECKING:
    from .xmage import Exporter

DIVISION_PURPOSES: tuple[str, ...] = ("divide-damage", distribution.PURPOSE)
ANNOUNCEMENT_KINDS = ("Mode", "X", "TargetCount", "Target")


def announcements(exporter: Exporter, trigger: list[Json] | None = None) -> list[Json]:
    """Answers in order, including forced ones. A trigger's choices end at priority."""
    first = exporter.index + 1
    if first < len(exporter.trace) and exporter.trace[first].purpose in REPEATED:
        first += 1
    answers = []
    for action, position in zip(exporter.actions[first:], exporter.trace[first:]):
        if trigger is not None and position.stack != trigger:
            break
        answers.extend(
            forced for forced in position.forced if forced["kind"] in ANNOUNCEMENT_KINDS
        )
        if trigger is not None and position.kind == "Priority":
            break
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
    instructions = exporter.cards.instructions(card, face, ability_kind="Spell")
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
    shares = [number(a) for a in answers if a["kind"] == "ChooseObject"]
    queue_amounts(exporter, who, position, targets, shares, divided)
    exporter.taken.update(id(a) for a in answers if a["kind"] not in ("Mode", "X"))


def queue_amounts(
    exporter: Exporter,
    who: str,
    position: Position,
    targets: list[Json],
    shares: list[int],
    divided: int,
) -> None:
    """Queue each target of one division, filling in its forced shares."""
    announced = iter(shares)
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
            share = next(announced, 0)
        if not 1 <= share <= remaining - others:
            raise Unsupported(
                "a divided effect without an announced share for each target"
            )
        exporter.emit(f"addTargetAmount({who}, {java_string(name)}, {share});")
        remaining -= share
    if remaining or next(announced, None) is not None:
        raise Unsupported("the announced division does not match the total")


CARRIED = "the carried amount"
"""How the export writes a total that a reflexive trigger carries, such as the X that was
paid before it."""


def carried(exporter: Exporter) -> int:
    """The latest X announced, answered or forced, before the trigger's targets."""
    for index in range(exporter.index, -1, -1):
        action = exporter.actions[index]
        if action["action"] == "Answer" and action["kind"] == "X":
            return number(action)
        for answer in reversed(exporter.trace[index].forced):
            if answer["kind"] == "X":
                return number(answer)
    raise Unsupported("a carried divided total without an announced X")


def trigger_division(cards: Cards, source: str) -> tuple[int | None, bool] | None:
    """The announced total, none for a carried one, and whether XMage takes its division
    before a plain target."""
    for ability in cards.abilities(source):
        if ability["kind"] != "Triggered":
            continue
        instructions = cast(list[Json], ability.get("instructions", []))
        for effect in instructions:
            total = effect.get("divided")
            if total == CARRIED:
                total = None
            elif not isinstance(total, int):
                continue
            if (
                effect.get("objects") == "Target 0"
                and len(cast(list[Json], ability.get("targets", []))) == 1
                and any(
                    xmage_classes.uses(source, constructor)
                    for constructor in (
                        "new TargetPermanentAmount(",
                        "new TargetCreaturePermanentAmount(",
                        "new TargetCreatureOrPlaneswalkerAmount(",
                        "new TargetAnyTargetAmount(",
                    )
                )
            ):
                return total, False
            if (
                effect["kind"] == "AddCounters"
                and effect.get("objects") == "Target 1"
                and any(
                    e["kind"] == "Destroy" and e.get("objects") == "Target 0"
                    for e in instructions
                )
                and xmage_classes.uses(source, "new TargetCreaturePermanentAmount(")
                and xmage_classes.uses(source, "new SecondTargetPointer()")
            ):
                return total, True
    return None


def announce_trigger(
    exporter: Exporter, action: Json, position: Position, source: str | None
) -> bool:
    """Queue a trigger's targets with their shares before any plain target XMage asks last."""
    if (
        action["kind"] not in ("Target", "TargetCount")
        or not position.stack
        or position.stack[-1].get("spell") is not False
    ):
        return False
    source = source or cast(str, position.stack[-1]["name"])
    division = trigger_division(exporter.cards, source)
    if division is None:
        return False
    total, has_destroy_target = division
    answers = [a for a in position.forced if a["kind"] in ("Target", "TargetCount")]
    if exporter.actions[exporter.index] is action:
        answers.append(action)
    if position.kind != "Priority":
        answers.extend(announcements(exporter, position.stack))
    targets = [a for a in answers if a["kind"] == "Target"]
    counts = [number(a) for a in answers if a["kind"] == "TargetCount"]
    divided = targets[1:] if has_destroy_target else targets
    if not targets or counts != [len(divided)]:
        raise Unsupported(
            "a divided counter trigger with unfinished or interrupted targets"
        )
    shares = [number(a) for a in answers if a["kind"] == "ChooseObject"]
    who = exporter.player(targets[0]["player"])
    if divided:
        queue_amounts(
            exporter,
            who,
            position,
            divided,
            shares,
            carried(exporter) if total is None else total,
        )
    elif shares:
        raise Unsupported("a divided counter trigger with shares and no recipients")
    else:
        exporter.emit(f"addTarget({who}, TestPlayer.TARGET_SKIP);")
    if has_destroy_target:
        exporter.emit(
            target_command(who, cast(Json, targets[0]["pick"]), position, exporter)
        )
    exporter.taken.update(id(answer) for answer in answers)
    return True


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
        if exporter.trace[index].purpose == distribution.PURPOSE or (
            exporter.trace[index].purpose == "may"
            and distribution.chooses_some(
                exporter.cards, position.stack, exporter.actions[index]
            )
        ):
            exporter.taken.add(id(exporter.actions[index]))

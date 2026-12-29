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


def counters_before_other_target(cards: Cards, source: str) -> bool:
    """Whether XMage announces the divided counters before the other target of a trigger."""
    return (
        any(
            ability["kind"] == "Triggered"
            and [
                (e["kind"], e.get("objects"))
                for e in cast(list[Json], ability.get("instructions", []))
                if e["kind"] in ("Destroy", "DistributeCounters")
            ]
            == [("Destroy", "Target 0"), ("DistributeCounters", "Target 1")]
            for ability in cards.abilities(source)
        )
        and xmage_classes.uses(
            source,
            "new TargetCreaturePermanentAmount(",
        )
        and xmage_classes.uses(source, "new SecondTargetPointer()")
    )


def announce_trigger_counters(
    exporter: Exporter, action: Json, position: Position, source: str | None
) -> bool:
    """Reorder a trigger's target queues where XMage takes the divided targets first."""
    if (
        action["kind"] not in ("Target", "TargetCount")
        or not position.stack
        or position.stack[-1].get("spell") is not False
    ):
        return False
    source = source or cast(str, position.stack[-1]["name"])
    if not counters_before_other_target(exporter.cards, source):
        return False
    answers = [a for a in position.forced if a["kind"] in ("Target", "TargetCount")]
    if exporter.actions[exporter.index] is action:
        answers.append(action)
    answers.extend(
        a for a in announcements(exporter) if a["kind"] in ("Target", "TargetCount")
    )
    targets = [a for a in answers if a["kind"] == "Target"]
    index = next(
        (
            i
            for i in range(exporter.index, len(exporter.actions))
            if exporter.actions[i]["action"] not in ("Answer", "Assert")
        ),
        None,
    )
    if (
        not targets
        or index is None
        or exporter.actions[index]["action"] != "Resolve"
        or exporter.trace[index].stack != position.stack
    ):
        raise Unsupported(
            "a divided counter trigger with unfinished or interrupted targets"
        )
    destroy, *divided = targets
    trace = cast("list[Json]", exporter.entry["trace"])
    shares = distribution.shares(exporter.cards, position.stack, trace[index + 1 :])
    chosen_names = sorted(cast(str, cast(Json, a["pick"])["card"]) for a in divided)
    if shares is None or sorted(cast(str, s["card"]) for s in shares) != chosen_names:
        raise Unsupported(
            "a divided counter trigger without the shares for its original targets"
        )
    who = exporter.player(destroy["player"])
    if not shares:
        exporter.emit(f"addTarget({who}, TestPlayer.TARGET_SKIP);")
    for share in shares:
        name = java_string(position.object_name(cast(str, share["card"])))
        exporter.emit(f"addTargetAmount({who}, {name}, {share['count']});")
    exporter.emit(target_command(who, cast(Json, destroy["pick"]), position, exporter))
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
    if (
        position.stack
        and position.stack[-1].get("spell") is False
        and counters_before_other_target(
            exporter.cards, cast(str, position.stack[-1]["name"])
        )
    ):
        return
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

"""Queuing what XMage asks where Vellum asks nothing, for the XMage exporter (`xmage.py`)."""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import TYPE_CHECKING, cast

from . import (
    xmage_behold,
    xmage_classes,
    xmage_exile,
    xmage_forced,
    xmage_guards,
    xmage_piles,
    xmage_retarget,
)
from .card_facts import Json
from .xmage_retarget import unchanged_targets
from .xmage_stack import ward_triggers
from .xmage_take import automatic_take
from .xmage_trace import Position

if TYPE_CHECKING:
    from .xmage import Exporter


@dataclass
class HandCards:
    """What the exporter remembers about cards that act from the hand."""

    # The names of the cards spliced onto each spell scripted so far.
    spliced: dict[str, list[str]] = field(default_factory=dict)
    # The players XMage asks whether to cast a discarded card for its madness cost, where Vellum
    # asks nothing because it cannot be paid.
    unoffered_madness: list[str] = field(default_factory=list)
    # How far a cost that beholds several objects has been answered.
    beheld: xmage_behold.Together = field(default_factory=xmage_behold.Together)


def stop_short_of_most(
    exporter: Exporter, who: str, action: Json, p: Position, source: str | None
) -> None:
    """Tells XMage to stop after the last target chosen, a card or a player: it asks for "up to N"
    targets until N are chosen or it is told to stop."""
    if exporter.targets_short is None:
        return
    exporter.targets_short -= 1
    if exporter.targets_short != 0:
        return
    exporter.targets_short = None
    if "purpose" in action:
        if source is not None and xmage_classes.uses(
            source, "new TargetCardInYourGraveyard("
        ):
            # Vellum treats same-name cards in a graveyard as interchangeable. XMage
            # can still offer the other copies after the final scripted target.
            exporter.emit(f"stopTargetingIfOffered({who});")
        elif xmage_retarget.offers_itself(exporter, action, p, source):
            exporter.emit(f"addTarget({who}, TestPlayer.TARGET_SKIP);")
    elif not xmage_exile.graveyard_used_up(exporter, action, p, source):
        exporter.emit(f"addTarget({who}, TestPlayer.TARGET_SKIP);")


def answer_target_count(
    exporter: Exporter,
    who: str,
    action: Json,
    p: Position,
    source: str | None,
    n: int,
) -> None:
    """What XMage is told when Vellum is told how many targets there are, `n`."""
    counted = cast("int | None", action.get("target_most", p.target_most))
    most = xmage_guards.target_limit(exporter, source or "", counted)
    if (
        n == 0
        and "purpose" in action
        and source is not None
        and xmage_guards.triggers_on_spell_or_permanent(exporter.cards, source)
    ):
        # Vellum answered silently because there is no target. XMage's `canChoose` then
        # says no even for "up to one", so XMage drops the trigger without asking.
        pass
    elif xmage_piles.one_per_opponent(exporter, who, source, n, action):
        pass
    # XMage removes the target of "up to X target" or "up to that many target" when the number
    # is 0, so it asks nothing.
    elif n == 0 and counted != 0 and (most > 0 or exporter.announced_x != 0):
        skip = f"addTarget({who}, TestPlayer.TARGET_SKIP);"
        # A card per color is one target choice in XMage (Rogues' Gallery), so it takes one
        # skip for all of Vellum's five.
        if not (
            source
            and xmage_classes.uses(source, "ColorAssignment")
            and exporter.lines[-1:] == [skip]
        ):
            exporter.emit(skip)
    elif n < most:
        exporter.targets_short = exporter.targets_announced = n


def unasked(exporter: Exporter, p: Position) -> None:
    """For each `Cards.unless_pays` counterspell that left the stack without Vellum asking its
    payer, the no XMage asks for (optional, should it not ask). The same for each ward trigger
    that left the stack without Vellum asking its payer, who could not pay (CR 118.3); and the
    payer of each new ward trigger, the opponent of its controller."""
    on_stack = {cast(str, item["name"]) for item in p.stack}
    for card, payer in list(exporter.unless_pays.items()):
        if card not in on_stack:
            del exporter.unless_pays[card]
            exporter.emit(f'setOptionalChoice({payer}, {exporter.at(p)}, "No");')
    wards = ward_triggers(exporter.cards, p)
    while len(exporter.ward_payers) > len(wards):
        payer = exporter.ward_payers.pop()
        exporter.emit(f'setOptionalChoice({payer}, {exporter.at(p)}, "No");')
    for item in wards[len(exporter.ward_payers) :]:
        exporter.ward_payers.append(exporter.opponent(cast(int, item["controller"])))


def forced_answers(exporter: Exporter, p: Position) -> None:
    """The answers Vellum gave at `p` without asking, with the automatic takes among them in
    order, then the old target of each spell that had to change a target and could not.
    """
    forced = 0
    xmage_forced.identical_take(exporter, p)
    for take in p.automatic_takes:
        for answer in p.forced[forced : take.after_forced]:
            exporter.forced(answer, p)
        forced = take.after_forced
        automatic_take(exporter, take)
    for answer in p.forced[forced:]:
        exporter.forced(answer, p)
    if exporter.hand_cards.unoffered_madness and p.purpose != "discard":
        # XMage asks a player who discarded a card with madness whether to cast it, as the
        # discard ends, even when its cost cannot be paid (CR 702.35a: "may cast it"), where
        # Vellum asks nothing.
        for who in exporter.hand_cards.unoffered_madness:
            exporter.emit(f"setChoice({who}, false);")
        exporter.hand_cards.unoffered_madness.clear()
    unchanged_targets(exporter, p)

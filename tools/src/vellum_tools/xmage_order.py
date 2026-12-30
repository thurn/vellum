"""The orders a player chooses: of triggers, and of the copies of several spells."""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from . import oracle_choices, xmage_classes
from .card_facts import Json, Unsupported
from .trigger_facts import (
    first_trigger_text,
    is_batched_trigger,
    trigger_selector,
    xmage_trigger_text,
)
from .xmage_java import trigger_order_choice
from .xmage_trace import Position, cast_targets

if TYPE_CHECKING:
    from .xmage import Exporter

# What an XMage class says that copies each target of its spell in the order they were chosen.
COPIES_EACH_TARGET = (
    "getTargetPointer().getTargets(game, source)",
    ".createCopyOnStack(game, source, source.getControllerId(), true)",
)
# What an XMage class says that copies every spell, and then every other ability, of its controller,
# each from the top of the stack down.
COPIES_FROM_THE_TOP = (
    "castStream(game.getStack().stream(), Spell.class)",
    ".createCopyOnStack(game, source, source.getControllerId(), true)",
)


def trigger_choice(
    exporter: Exporter, card: str, pick: Json, ref: Json | None
) -> str | None:
    """Match the recorded source and any rule needed to identify its trigger."""
    source = exporter.source_alias(ref) if ref else card
    if pick["pick"] == "Trigger":
        index = cast(int, pick["ability"])
        selector, keyword = trigger_selector(exporter.cards, card, index)
        return trigger_order_choice(
            source,
            selector if keyword else xmage_trigger_text(selector, card),
            keyword=keyword,
            batched=is_batched_trigger(exporter.cards, card, index),
        )
    if ref:
        return trigger_order_choice(source, "", keyword=False, batched=False)
    return order_by_card(exporter, card)


def order_by_card(exporter: Exporter, card: str) -> str | None:
    """The start of XMage's text of `card`'s first trigger, where `card` has two on one event
    (`first_trigger_text`). None where the source's name says enough: it has one such trigger,
    or its first is its own enters trigger and another object entered, so that only the other
    of its triggers is waiting (Airbender Ascension as a creature enters)."""
    text = first_trigger_text(exporter.cards, card)
    if text is None or not text.startswith("When {this} enters") or not exporter.index:
        return text
    before = exporter.actions[exporter.index - 1]
    stack = exporter.trace[exporter.index - 1].stack
    if before["action"] == "PlayLand":
        entered = before.get("card")
    else:
        entered = cast(str, stack[-1]["name"]) if stack else None
    return None if entered is not None and entered != card else text


def cast_place(exporter: Exporter, source: str | None) -> int | None:
    """The place of the last cast of `source` among the actions up to the current one."""
    for i in range(min(exporter.index, len(exporter.actions) - 1), -1, -1):
        action = exporter.actions[i]
        if action["action"] == "Cast" and action.get("card") == source:
            return i
    return None


def copy_picks(exporter: Exporter, place: int, source: str) -> list[str]:
    """The spells the player chose to copy next as `source`, cast at `place`, resolved, in turn.
    The last spell is not among them, because Vellum asks only while two or more are left.
    """
    picks: list[str] = []
    for i in range(place + 1, len(exporter.trace)):
        p = exporter.trace[i]
        if all(item["name"] != source for item in p.stack):
            break
        asked = [a for a in p.forced if a.get("purpose") == oracle_choices.COPY_ORDER]
        if p.purpose == oracle_choices.COPY_ORDER and i < len(exporter.actions):
            asked.append(exporter.actions[i])
        picks += [cast(str, cast(Json, answer["pick"])["card"]) for answer in asked]
    return picks


def copied_target(exporter: Exporter, source: str | None, card: str) -> str:
    """The target to give XMage where Vellum's answer names `card` as a target of `source`.

    XMage never asks the order of the copies of several target spells: it copies each target in
    the order they were chosen. So the targets are given in the order in which Vellum's player
    later copied them, and the first copied goes lowest on the stack in both."""
    place = cast_place(exporter, source)
    if source is None or place is None:
        return card
    picks = copy_picks(exporter, place, source)
    if not picks:
        return card
    targets = [
        cast("str | None", cast(Json, target.answer["pick"]).get("card"))
        for target in cast_targets(exporter.actions, exporter.trace, place)
        if target.answer["kind"] == "Target"
    ]
    names = [name for name in targets if name is not None]
    if len(set(names)) != len(targets) or len(set(picks)) != len(picks):
        raise Unsupported("the order of copies of spells that share a name")
    if card not in names or not set(picks) < set(names):
        raise Unsupported("the order of copies of spells that were not all targets")
    ordered = [*picks, *(name for name in names if name not in picks)]
    return ordered[names.index(card)]


def copied_from_the_top(exporter: Exporter, card: str, p: Position) -> bool:
    """Whether `card` names the topmost of the spells, or of the abilities, that the player at `p`
    has left to copy, where one effect copies them all."""
    before: list[Position] = []
    for earlier in reversed(exporter.trace[: exporter.index]):
        if earlier.purpose not in (oracle_choices.COPY_ORDER, "retarget"):
            break
        if earlier.purpose == oracle_choices.COPY_ORDER:
            before.insert(0, earlier)

    def left(at: Position, spells: bool) -> list[str]:
        """The names of the player's spells or abilities below the resolving ability, top first."""
        return [
            cast(str, item["name"])
            for item in reversed(at.stack[:-1])
            if bool(item.get("spell")) == spells
            and item.get("controller") == at.decider
        ]

    # The spells are all copied before the first ability is, so the stack where the player is first
    # asked of the abilities still holds each of those once.
    picked = [
        cast(
            str, cast(Json, exporter.actions[exporter.trace.index(at)]["pick"])["card"]
        )
        for at in before
    ]
    asks = [*zip(before, picked, strict=True), (p, card)]
    first = asks[0][0]
    spells = left(first, True)
    if card in spells:
        order = spells
    else:
        asks = [ask for ask in asks if ask[1] not in spells]
        order = left(asks[0][0], False)
    if len(set(order)) != len(order):
        raise Unsupported("the order of copies of spells that share a name")
    return [name for _, name in asks] == order[: len(asks)]


def orders_copies(
    exporter: Exporter, purpose: object, source: str | None, pick: Json, p: Position
) -> bool:
    """Whether `pick` chose which copy goes on the stack next. Nothing is queued for it where
    the order of the targets already said it (`copied_target`)."""
    if purpose == "copy-target-order":
        raise Unsupported(
            "the order of copies, which XMage's question names by the random ids of their targets"
        )
    if purpose != oracle_choices.COPY_ORDER:
        return False

    def says(parts: tuple[str, ...]) -> bool:
        return source is not None and all(
            xmage_classes.uses(source, part) for part in parts
        )

    if says(COPIES_FROM_THE_TOP) and not says(COPIES_EACH_TARGET):
        if not copied_from_the_top(exporter, cast(str, pick["card"]), p):
            raise Unsupported("an order of copies other than from the top of the stack")
        return True
    oracle_choices.refuse_like_spells(pick, p.stack)
    if (
        source is None
        or cast_place(exporter, source) is None
        or not says(COPIES_EACH_TARGET)
    ):
        raise Unsupported("the order of copies that XMage doesn't take from targets")
    return True

"""The answers Vellum gave without asking, queued for XMage by the exporter (`xmage.py`)."""

from __future__ import annotations

import re
from collections import Counter
from dataclasses import replace
from typing import TYPE_CHECKING, cast

from .additional_costs import beholds_several
from . import xmage_arrange, xmage_classes
from .card_facts import KEEP_BY_TYPE, SEARCH_PURPOSES, Json, Unsupported
from .xmage_guards import refuse_declined_siege_cast
from .xmage_keep import assigns_types
from .xmage_java import STEPS, java_string
from .xmage_rooms import chosen_name
from .xmage_take import (
    conditionally_takes,
    discards_together,
    hidden_pick_directly,
    opponent_picks_revealed,
    queue_discard,
    queue_take,
)
from .xmage_choice_kinds import (
    chooses_creature,
    chooses_put_back,
    chooses_to_counter,
    exiles_as_target,
    returns_as_target,
    searches_a_target_library,
)
from .xmage_trace import (
    FORCED_ASKED,
    FORCED_CHOICES,
    FORCED_COSTS,
    FORCED_TARGETS,
    Position,
)

if TYPE_CHECKING:
    from .xmage import Exporter


def searching(exporter: Exporter, top: str | None) -> bool:
    """Whether the object that resolved last, `top` or the latest one on the stack in an
    earlier position, searches in a way XMage asks as a target (`Cards.choices_as_targets`,
    `searches_a_target_library`).
    A forced answer belongs to the position after its object resolved."""
    if exporter.index and exporter.actions[exporter.index - 1]["action"] == "Resolve":
        # A spell under the one that searched can still be on the stack.
        stack = exporter.trace[exporter.index - 1].stack
        if stack:
            top = cast(str, stack[-1]["name"])
    top = top or resolved_last(exporter)
    return top is not None and (
        exporter.cards.choices_as_targets(top)
        or searches_a_target_library(exporter, top)
    )


def resolved_last(exporter: Exporter) -> str | None:
    """The latest object on top of the stack in this position or an earlier one."""
    return next(
        (
            cast(str, q.stack[-1]["name"])
            for q in reversed(exporter.trace[: exporter.index + 1])
            if q.stack
        ),
        None,
    )


def asked_just_before(exporter: Exporter) -> str:
    """The object on top of the stack as the action before this position began."""
    stack = exporter.trace[exporter.index - 1].stack if exporter.index else []
    return cast(str, stack[-1]["name"]) if stack else ""


def empty_hand_pick(exporter: Exporter, answer: Json) -> bool:
    """Whether XMage asks if the player wants to make a hand pick with no eligible cards.
    The trace records Vellum's forced Done after the source has left the stack."""
    i = exporter.index
    if (
        answer["kind"] != "ChooseUpTo"
        or answer.get("purpose") != "look"
        or cast(Json, answer["pick"]).get("pick") != "Done"
        or not i
        or exporter.actions[i - 1]["action"] != "Resolve"
    ):
        return False
    stack = exporter.trace[i - 1].stack
    if not stack:
        return False
    source = cast(str, stack[-1]["name"])
    return exporter.cards.hidden_pick(source) and not hidden_pick_directly(
        exporter.cards, source
    )


def crafting(exporter: Exporter, p: Position) -> str | None:
    """The topmost object on the stack that has a craft ability. What its cost exiled may have
    triggered by this position, as Market Gnome does, and then lies above it."""
    names = (cast(str, item["name"]) for item in reversed(p.stack))
    return next((name for name in names if exporter.cards.crafts(name)), None)


def harmonizing(exporter: Exporter) -> bool:
    """Whether the last spell or ability queued is a cast for a harmonize cost, for which XMage
    asks whether to tap a creature even when only one can be tapped."""
    commands = ("activateAbility(", "castSpell(")
    last = next((x for x in reversed(exporter.lines) if x.startswith(commands)), "")
    return '"Harmonize {' in last


def forced(exporter: Exporter, answer: Json, p: Position) -> None:
    """A question with one answer that Vellum answered silently: queued like a scripted
    answer where XMage asks it too, optional where it may not."""
    if id(answer) in exporter.taken:
        return
    if id(answer) in exporter.cost_choices:
        exporter.answer(answer, p)
        return
    if answer.get("kind") == "TriggerOrder" and answer.get("source_ref"):
        exporter.answer(answer, p)
        return
    if answer.get("enter_as_copy"):
        exporter.answer(answer, p, enter_as_copy=True)
        return
    if answer.get("purpose") == KEEP_BY_TYPE:
        exporter.answer(
            answer, p, cast("str | None", answer.get("keep_by_type_source"))
        )
        return
    if answer.get("purpose") == "look" and assigns_types(asked_just_before(exporter)):
        # `take_of_each_type` queued it with the yes before it.
        return
    if answer.get("purpose") == "copy-target-order":
        # Vellum doesn't ask the order of copies whose targets are alike. XMage asks it of any
        # two copies, and puts the rest on the stack in any order when the question is skipped.
        copies = [a for a in p.forced if a.get("purpose") == "copy-target-order"]
        if len(copies) > 1 and answer is copies[0]:
            who = exporter.player(answer["player"])
            exporter.emit(f"setChoice({who}, TestPlayer.CHOICE_SKIP);")
        return
    kind = answer["kind"]
    if kind == "Target":
        # The open decision at p may target a different copy after this forced pick.
        p = replace(p, target_ref=cast(Json | None, answer.get("target_ref")))
    if damage_split := cast(Json | None, answer.get("damage_split")):
        exporter.answer(
            answer,
            replace(p, turn=cast(int, answer["turn"]), damage_split=damage_split),
        )
        return
    if answer.get("purpose") == "exile-cost" and (source := crafting(exporter, p)):
        exporter.answer(answer, p, source)
        return
    scrying = exporter.scry is not None and kind == "ChooseObject"
    # Silent combat declarations still determine the attacks, blocks and damage XMage scripts.
    if kind in ("Attacker", "Blocker"):
        exporter.answer(
            answer,
            replace(p, turn=cast(int, answer["turn"]), step=cast(str, answer["step"])),
        )
        return
    asked = kind in FORCED_ASKED or answer.get("purpose") in FORCED_COSTS
    if answer.get("purpose") == "tap-cost" and (
        exporter.conspire_taps_pending or harmonizing(exporter)
    ):
        exporter.answer(answer, p)
        return
    # Each player's hidden pick, which XMage asks of every player as Vellum does. A forced
    # answer belongs to the position after it, where the spell may have resolved and what
    # it put onto the battlefield triggered: then it answers the spell the last answer did.
    top = cast(str, p.stack[-1]["name"]) if p.stack else None
    hiding = [
        c for c in (top, exporter.last_answer[0]) if exporter.cards.hidden_pick(c)
    ]
    if kind == "ChooseUpTo" and hiding:
        exporter.answer(answer, p, hiding[0])
        return
    if answer.get("purpose") == "blight" and xmage_classes.blight_as_target(top or ""):
        exporter.answer(answer, p, top)
        return
    if (
        answer.get("purpose") == "creature-type"
        and top is not None
        and beholds_several(exporter.cards, top)
    ):
        # XMage offers every creature type for "choose a creature type and behold two creatures
        # of that type", also where one alone can be paid for.
        exporter.answer(answer, p, top)
        return
    if (
        answer.get("purpose") == "creature-type"
        and cast(Json, answer["pick"]).get("name") == "Another creature type"
        and (source := top or resolved_last(exporter)) is not None
        and xmage_classes.uses(source, "new ChoiceCreatureType(")
    ):
        # With no creature type to tell apart Vellum asks nothing, and XMage asks all the
        # same (Defensive Maneuvers).
        exporter.answer(answer, p, source)
        return
    if (
        answer.get("purpose") == "choose"
        and top is not None
        and p.purpose == "discard"
        and exporter.cards.instruction(top, "Connive") is not None
    ):
        # Vellum's pick of the one permanent that connives. XMage asks nothing, and an
        # answer left queued would be taken by the discard that follows.
        return
    if answer.get("purpose") == "choose":
        source = top or resolved_last(exporter)
        if source is not None and chooses_creature(source):
            # XMage takes the one creature it could choose from its target queue.
            exporter.answer(answer, p, source)
            return
        if source is not None and xmage_classes.uses(source, "AmassEffect"):
            # XMage asks which Army gets the counters only where there are two or more. An
            # answer left queued for a lone Army would be taken by the next question, such
            # as the sacrifice that a later spell costs.
            return
        if exporter.index and exporter.may_choose is not None:
            # A permanent that the yes before this pick turned face up has its name by this
            # position, and XMage is asked for it while it is face down still.
            before = exporter.trace[exporter.index - 1].face_down
            p = replace(p, face_down=before)
    if (
        asked
        or exporter.may_choose is not None
        or scrying
        or answer.get("purpose") == "surveil"
    ):
        exporter.answer(answer, p)
        return
    pick = cast(Json, answer["pick"])
    if kind == "ChooseObject" and "card" in pick and exporter.index:
        previous = exporter.trace[exporter.index - 1]
        if (
            answer.get("purpose") == "choose"
            and exporter.actions[exporter.index - 1]["action"] == "Resolve"
            and previous.stack
            and opponent_picks_revealed(
                exporter.cards,
                cast(str, previous.stack[-1]["name"]),
                previous,
                answer["player"],
            )
        ):
            # XMage skips this prompt only when fewer than two cards were revealed.
            who = exporter.player(answer["player"])
            name = java_string(
                f"vellum:revealed:{previous.stack[-1]['name']}\t{pick['card']}"
            )
            exporter.emit(f"setOptionalChoice({who}, {exporter.at(previous)}, {name});")
            return
    if (kind == "CastOffer" and pick.get("pick") == "Pass") or empty_hand_pick(
        exporter, answer
    ):
        # XMage may ask whether to put a card from hand onto the battlefield or
        # cast a card or copy before checking whether any card is eligible.
        # Leave the decline optional so it does not consume a later choice.
        if kind == "CastOffer":
            refuse_declined_siege_cast(exporter, top)
        who = exporter.player(answer["player"])
        turn = exporter.turn(cast(int, answer["turn"]))
        step = STEPS[cast(str, answer["step"])]
        exporter.emit(f'setOptionalChoice({who}, {turn}, PhaseStep.{step}, "No");')
        return
    if (
        kind in FORCED_CHOICES
        and "card" in pick
        and not (
            answer.get("purpose") == "put-back"
            and chooses_put_back(top or resolved_last(exporter) or "")
        )
        and (
            answer.get("purpose") in FORCED_TARGETS
            or (
                answer.get("purpose") == "choose"
                and (
                    returns_as_target(source := top or resolved_last(exporter) or "")
                    or xmage_classes.returns_as_target(source)
                    or exiles_as_target(source)
                    or xmage_classes.voter_chooses_as_target(source)
                )
            )
            or (
                answer.get("purpose") == "choose"
                and chooses_to_counter(
                    exporter.cards, top or resolved_last(exporter) or ""
                )
            )
        )
    ):
        who = exporter.player(answer["player"])
        exporter.emit(f"addTarget({who}, {java_string(cast(str, pick['card']))});")
        return
    if kind in FORCED_CHOICES and "card" in pick:
        who = exporter.player(answer["player"])
        if answer.get("purpose") == "arrange" and exporter.index:
            previous = exporter.trace[exporter.index - 1]
            source = cast(str, previous.stack[-1]["name"]) if previous.stack else ""
            if xmage_arrange.orders_library_top(
                exporter.cards, source
            ) or xmage_arrange.takes_then_orders_library_top(exporter.cards, source):
                if exporter.surveil is not None:
                    # Vellum finished the order silently once only identical cards remained.
                    xmage_arrange.finish_order(exporter, who, exporter.surveil)
                    exporter.surveil = None
                return
        if answer.get("purpose") == "arrange" and (
            (source := resolved_last(exporter)) is not None
            and xmage_classes.uses(source, "RevealLibraryPickControllerEffect")
            and not xmage_classes.reveal_pick_optional(source)
        ):
            # XMage asks for the revealed card even when Vellum could pick it silently.
            exporter.emit(f"addTarget({who}, {java_string(cast(str, pick['card']))});")
            return
        if answer.get("purpose") == "discard":
            # The final discard can leave a madness trigger on the stack. The preceding
            # discard still shows the ability asking for the cards.
            previous = exporter.trace[exporter.index - 1] if exporter.index else p
            stack = previous.stack if previous.purpose == "discard" else p.stack
            source = cast(str, stack[-1]["name"]) if stack else resolved_last(exporter)
            if discards_together(exporter, source or ""):
                queue_discard(exporter, who, cast(str, pick["card"]))
                return
        # A search of identical cards (Beseech the Mirror's, of a library of Islands) is
        # asked as a target even when Vellum had one card to find (CR 701.23a).
        if answer.get("purpose") in SEARCH_PURPOSES and searching(exporter, top):
            exporter.emit(f"addTarget({who}, {java_string(cast(str, pick['card']))});")
            return
        turn = exporter.turn(cast(int, answer["turn"]))
        step = STEPS[cast(str, answer["step"])]
        name = cast(str, pick["card"])
        if (
            answer.get("purpose") == "sacrifice"
            and exporter.cards.shapes.get(name) == "Room"
        ):
            name = chosen_name(exporter.setup, cast(int, answer["player"]), name)
        card = java_string(name)
        exporter.emit(f"setOptionalChoice({who}, {turn}, PhaseStep.{step}, {card});")


def refuse_forced_hand_pick(exporter: Exporter, p: Position) -> None:
    """A conditional dig (Flow State's) asks XMage which card goes to hand. When the cards
    are identical Vellum picks without asking, and its forced answers don't say how many of
    them went to hand rather than to the bottom."""
    if not exporter.index or not p.forced:
        return
    stack = exporter.trace[exporter.index - 1].stack
    if not stack or not conditionally_takes(exporter, cast(str, stack[-1]["name"])):
        return
    dig = exporter.cards.instruction(cast(str, stack[-1]["name"]), "Dig")
    arranged = sum(1 for a in p.forced if a.get("purpose") == "arrange")
    if dig is not None and arranged == dig.get("count"):
        raise Unsupported("a pick for hand among identical cards Vellum did not ask")


def identical_take(exporter: Exporter, p: Position) -> None:
    """Queues the hand pick of a dig whose cards looked at are identical. Vellum then takes
    without asking, and XMage still asks for the cards as one target list. Two shapes are
    read: a dig that puts the rest back in any order, where the trace shows every card
    looked at being arranged (Arcane Investigator), and one that takes more if kicked and
    bottoms the rest at random, where it shows only the rest (Consult the Star Charts).
    """
    i = exporter.index
    if not i or exporter.actions[i - 1]["action"] != "Resolve":
        return
    stack = exporter.trace[i - 1].stack
    if not stack or not p.forced:
        return
    source = cast(str, stack[-1]["name"])
    dig = exporter.cards.instruction(source, "Dig")
    if dig is None or dig.get("top") or exporter.cards.looks_twice(source):
        return
    if any(a.get("purpose") != "arrange" for a in p.forced):
        return
    names = {cast("str | None", cast(Json, a["pick"]).get("card")) for a in p.forced}
    name = names.pop()
    if names or name is None:
        return
    taken = dig.get("take")
    if isinstance(taken, int):
        if len(p.forced) != dig.get("count"):
            return
        if xmage_arrange.takes_then_orders_library_top(exporter.cards, source):
            who = exporter.player(p.forced[0]["player"])
            count = min(taken, len(p.forced))
            queue_take(exporter, who, [name] * count)
            xmage_arrange.finish_order(
                exporter, who, xmage_arrange.Surveil([name] * (len(p.forced) - count))
            )
            if exporter.take_pending == source:
                exporter.take_pending = None
            return
        if dig.get("rest") != "Any":
            return
        count = taken
    else:
        instead = re.search(
            r"If this spell was kicked, put (two|three) of those cards into your hand",
            exporter.cards.oracle.get(source, ""),
        )
        if dig.get("rest") != "Random" or not isinstance(taken, dict) or not instead:
            return
        spell = next(
            a
            for a in reversed(exporter.actions[:i])
            if a["action"] == "Cast" and a["card"] == source
        )
        kicker = exporter.cards.casting_bit(source, "Kicker")
        kicked = kicker is not None and cast(int, spell["costs"]) & (1 << kicker)
        count = cast(int, taken["instead" if kicked else "base"])
    queue_take(exporter, exporter.player(p.forced[0]["player"]), [name] * count)


def refuse_merged_triggers(p: Position) -> None:
    """Vellum keeps identical triggers, as two Sagas' first chapters, in one stack entry with
    a count, where XMage has an object for each, so the two stacks can't be compared. It shows
    as more trigger-order answers for a source than the stack has entries of it."""
    if p.kind != "Priority":
        return
    ordered = Counter(
        cast(Json, a["pick"]).get("card")
        for a in p.forced
        if a.get("kind") == "TriggerOrder"
    )
    rows = Counter(item["name"] for item in p.stack)
    if any(n > 1 and 0 < rows[card] < n for card, n in ordered.items()):
        raise Unsupported("identical triggers that Vellum keeps in one stack entry")


def refuse_unaskable(exporter: Exporter, p: Position) -> None:
    """Refuses the positions whose forced answers XMage's questions can't be matched to."""
    refuse_forced_hand_pick(exporter, p)
    refuse_merged_triggers(p)

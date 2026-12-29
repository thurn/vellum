"""Queuing scripted and forced answers for the XMage exporter (`xmage.py`)."""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import TYPE_CHECKING, cast

from .card_facts import (
    KEEP_BY_TYPE,
    SEARCH_PURPOSES,
    Cards,
    Json,
    Unsupported,
)
from . import (
    xmage_arrange,
    oracle_choices,
    xmage_behold,
    xmage_chosen_x,
    xmage_cipher,
    xmage_classes,
    xmage_commander,
    xmage_counters,
    xmage_craft,
    xmage_evidence,
    xmage_exile,
    xmage_forced,
    xmage_guards,
    xmage_modes,
    xmage_devour,
    xmage_piles,
    xmage_retarget,
    xmage_rooms,
    xmage_waterbend,
)
from .given_costs import refuse_madness_choice
from .xmage_choices import (
    choose_player,
    color_choice,
    named_choice,
    top_or_bottom_answered,
    xmage_color_set,
)
from .xmage_optional import (
    answer_optional_pick,
    cascade_land_pick,
    discard_or_another,
    emit_move_any_counters,
    forced_to_discard_next,
    granted_hand_put,
    may_discard,
    optional_discard_cost,
    offered_card,
    optional_answer,
    pays_without_asking,
    pick_hand_put,
    skipped_zones,
    x_answer,
)
from .xmage_order import copied_target, orders_copies, trigger_choice
from .xmage_retarget import ability_target, retargets, unchanged_targets
from .xmage_untap import untap_step_answer
from .xmage_costs import (
    life_in_resolution,
    queue_cast_cost_choice,
    puts_hand_card_without_asking,
    first_repeat,
    unasked_soulshift,
)
from .xmage_java import (
    ANOTHER_CARD,
    CHOICE_KINDS,
    YES_NO_KINDS,
    creature_type,
    planeswalker_type,
    java_string,
    permanent_target,
    return_cost_choice,
)
from .xmage_devour import queue_entry_sacrifice, queue_scry_bottom, start_scry
from .xmage_gives_up import emit_choice, queue_exiles_own, queue_gives_up
from .xmage_stack import ward_triggers
from .xmage_cast_choices import offered_cast_choices
from .xmage_take import (
    automatic_take,
    bottoms_second_pick,
    choice_command,
    conditionally_takes,
    decline,
    discards_together,
    exiles_one_looked_at,
    hidden_picks_as_one_choice,
    keep_by_power,
    keep_up_to,
    look_take,
    looks_else,
    pick_down_to_the_last,
    picks_hand_targets,
    puts_one_looked_at,
    queue_discard,
    queue_hidden_pick,
    take,
    taking_card,
    zone_pick,
)
from .xmage_trace import TAPPED_FOR_A_SPELL, Position

if TYPE_CHECKING:
    from .xmage import Exporter


def queue_answer(
    exporter: Exporter,
    action: Json,
    p: Position,
    of: str | None = None,
    *,
    enter_as_copy: bool = False,
) -> None:
    """Queues one answer's commands. `of` names what it answers where the stack at `p` no
    longer holds it, as for a forced answer of a spell that has since resolved."""
    if id(action) in exporter.taken or queue_cast_cost_choice(exporter, action, p):
        return
    if (asked := action.get("purpose", p.purpose)) in TAPPED_FOR_A_SPELL:
        raise Unsupported("convoke or improvise outside a scripted priority cast")
    who = exporter.player(action["player"])
    kind = cast(str, action["kind"])
    pick = cast(Json, action["pick"])
    what = cast(str, pick["pick"])
    card = cast("str | None", pick.get("card"))
    if action.get("purpose", p.purpose) == xmage_commander.COMMAND_ZONE:
        exporter.emit(xmage_commander.command_zone_answer(who, pick))
        return
    asked_untapping = untap_step_answer(who, card, p, action.get("purpose", p.purpose))
    if asked_untapping is not None:
        for line in asked_untapping:
            exporter.emit(line)
        return
    if asked == "phyrexian-cost":
        # XMage asks "Pay 2 life instead of {B}?" once for each symbol, which
        # `xmage_costs.phyrexian_life` answers from the mana the trace says was paid.
        life_in_resolution(exporter, action)
        return
    if chosen := oracle_choices.xmage_choice(exporter.faces.oracle, asked, pick, p):
        exporter.emit(f"setChoice({who}, {chosen});")
        return
    if asked in (
        "pay-any-counters",
        "pay-any-life",
        "put-counters",
        "choose-number",
        "read-ahead",
    ):
        # XMage asks how many counters to pay, put or enter with using `getAmount`, which its test
        # player answers from an "X=" choice, and asks nothing when the player has none.
        n = cast(int, pick["n"])
        if not 0 <= n <= 2**31 - 1:
            raise Unsupported(f"{n} counters: outside XMage's integer range")
        if asked == "put-counters" and emit_move_any_counters(exporter, who, p, of, n):
            return
        payer = of or p.spell_on_top() if asked == "pay-any-counters" else None
        for line in xmage_counters.number_answer(who, payer, n, exporter.at(p)):
            exporter.emit(line)
        return
    if asked == "pay-up-to":
        # XMage loops `cost.pay` up to `most` times without a `chooseUse`; float the mana Vellum
        # paid when paying one or more times.
        n = cast(int, pick["n"])
        if n > 0:
            exporter.payments.float_for_unless(exporter, who, p)
        return
    if named_choice(exporter, who, action.get("purpose", p.purpose), pick):
        return
    if action.get("purpose", p.purpose) == "forage":
        # XMage's DoIfCostPaid asks `chooseUse` whether to forage. Its ForageCost asks which
        # way only when both can be paid, which this answer does not say.
        exporter.emit(f"setChoice({who}, {'true' if what == 'Number' else 'false'});")
        return
    if action.get("purpose", p.purpose) == "cost-choice":
        # XMage's OrCost asks `chooseUse` between its first two payable costs, yes for the
        # first, in the card's order, as Vellum's alternatives are numbered.
        n = cast(int, pick["n"])
        if n > 1:
            raise Unsupported("a choice among more than two costs")
        exporter.emit(f"setChoice({who}, {'true' if n == 0 else 'false'});")
        return
    if xmage_devour.answered(exporter, who, action, p):
        return
    source = of or (cast(str, p.stack[-1]["name"]) if p.stack else None)
    if action.get("purpose", p.purpose) == "blight" and card is not None:
        # The shared BlightCost uses choose, but older card-specific costs can use chooseTarget.
        command = (
            "addTarget" if xmage_classes.blight_as_target(source or "") else "setChoice"
        )
        exporter.emit(f"{command}({who}, {java_string(p.object_name(card))});")
        return
    if action.get("purpose", p.purpose) in ("replicate", "multikicker", "squad"):
        # XMage's ReplicateAbility, KickerAbility for multikicker and SquadAbility loop
        # `chooseUse` until the player says false.
        n = cast(int, pick["n"])
        for _ in range(n):
            exporter.emit(f"setChoice({who}, true);")
        exporter.emit(f"setChoice({who}, false);")
        return
    purpose = action.get("purpose", p.purpose)
    if (
        purpose == "discard"
        and card is not None
        and exporter.cards.casting_bit(card, "Madness") is not None
        and xmage_guards.next_non_discard_purpose(exporter.trace, exporter.index)
        != "madness"
    ):
        exporter.hand_cards.unoffered_madness.append(who)
    if (
        purpose == "madness"
        and what == "Yes"
        and exporter.actions[exporter.index - 1]["action"] == "Cast"
    ):
        # The trigger of a card discarded for the spell's cost, which Vellum resolved without
        # giving a player priority.
        exporter.emit(f"resolveTop({exporter.at(p)}, {who});")
    source = of or (cast(str, p.stack[-1]["name"]) if p.stack else None)
    if xmage_color_set(exporter, who, action, p, source or ""):
        return
    if xmage_rooms.answered(exporter, who, pick, p, purpose, source):
        return
    if xmage_behold.answered(
        exporter, who, pick, p, purpose, source
    ) or queue_exiles_own(exporter, p, purpose, pick, who):
        return
    if kind == "Mode" and purpose == "learn" and what == "Number":
        # XMage's `LearnEffect` asks whether to reveal a Lesson (`WishEffect`, whose Lesson pick
        # follows as Vellum's own pick), and if not, whether to discard a card to draw one
        # (`DoIfCostPaid`, then the discard, which Vellum's pick of the card answers).
        learn = cast(int, pick["n"])
        if learn != 0:
            exporter.emit(f"setChoice({who}, false);")
            exporter.emit(f"setChoice({who}, {'true' if learn == 1 else 'false'});")
        return
    if xmage_cipher.answered(exporter, who, pick, p, purpose):
        return
    if xmage_piles.answered(exporter, who, action, p, purpose):
        return
    if xmage_modes.answered(exporter, who, action, p):
        return
    if action.get("purpose", p.purpose) == "surveil":
        surveil = exporter.surveil
        if surveil is None:
            if kind != "ChooseUpTo" or not p.surveil_look:
                raise Unsupported("a surveil without the cards looked at in its trace")
            surveil = xmage_arrange.Surveil(p.surveil_look.copy())
        if surveil.pick(kind, card):
            exporter.lines.extend(surveil.commands(who))
            exporter.surveil = None
        else:
            exporter.surveil = surveil
        return
    if enter_as_copy:
        # XMage asks whether to copy, then which permanent.
        exporter.emit(f"setChoice({who}, {'false' if card is None else 'true'});")
        if card is not None:
            exporter.emit(f"setChoice({who}, {java_string(p.object_name(card))});")
        return
    # A forced answer says its own; a scripted one answers the decision open at `p`.
    bending = action.get("purpose", p.purpose) == "waterbend"
    if action.get("purpose", p.purpose) == "pile-order":
        # XMage asks the order of a melded permanent's two cards, the first chosen lowest
        # as in Vellum (`ZonesHandler.chooseOrder`), and moves a merged permanent's cards
        # without asking.
        if card is not None and exporter.cards.shapes.get(card) == "Meld":
            exporter.emit(f"setChoice({who}, {java_string(p.object_name(card))});")
        return
    if orders_copies(exporter, action.get("purpose", p.purpose), source, pick, p):
        return
    if purpose == "look" and (
        cascade_land_pick(exporter, who, p, source, kind, card)
        or puts_one_looked_at(exporter, who, source or "", (kind, what), card)
    ):
        return
    if kind == "Target" and source is not None:
        if retargets(exporter, action, p, source, who):
            return
        # The last target each spell or ability was given, for a change of it Vellum does
        # not ask (`unchanged_targets`).
        exporter.targeted[source] = pick
    if source is not None and xmage_guards.forces_target_to_block(
        exporter.cards, source
    ):
        required = exporter.combat.required.setdefault(p.turn, {})
        if kind == "Target" and card is not None:
            required[source] = card
        elif kind == "YesNo" and what == "No":
            required.pop(source, None)
    if kind == "PaymentPlan" and (what == "Plan" or exporter.payments.as_made):
        # The payment's taps, replayed with the mana each made, chose the plan already.
        xmage_guards.refuse_unsaid_plan(exporter)
        return
    if kind == "ChooseUpTo" and what == "Cast":
        # XMage asks separately whether to cast and which card to cast before the find.
        raise Unsupported("casting while searching a library")
    if kind == "CastOffer" and what == "Pass":
        xmage_guards.refuse_declined_siege_cast(exporter, source)
    if kind == "CastOffer" and plays_offer(exporter.cards, source):
        # XMage's hideaway play (`HideawayPlayEffect`) asks which exiled card to play and then
        # plays it for nothing, asking nothing more: a land as a land play.
        if card is None:
            exporter.emit(f"setChoice({who}, TestPlayer.CHOICE_SKIP);")
        else:
            exporter.emit(f"setChoice({who}, {java_string(p.object_name(card))});")
        return
    if kind == "CastOffer" and what == "Cast":
        choices = offered_cast_choices(exporter.cards, who, pick)
        # XMage asks which card to cast first when two or more of the offered cards can be
        # cast, and Vellum's pick of the card is its answer. With one, it asks no such thing.
        choices.insert(
            0, offered_card(exporter, who, p, source, cast(str, pick["card"]))
        )
        if xmage_guards.casts_once_each_turn(
            exporter.faces.oracle.get(source or "", "")
        ):
            choices.insert(0, f"setChoice({who}, true);")
        exporter.payments.float_for_offer(
            who, exporter.at(p), p, exporter.payment(), exporter.lines
        )
        exporter.lines.extend(choices)
        return
    if what == "Yes" and purpose_of(action, p) in ("unless-pays", "may-pay"):
        exporter.payments.float_for_unless(exporter, who, p)
    if kind == "YesNo" and source is not None:
        exporter.unless_pays.pop(source, None)
        if exporter.ward_payers and exporter.cards.has_ward(source):
            exporter.ward_payers.pop()
    # "Include your tapped lands to untap?", XMage's shortcut for untapping them all,
    # asked only when its controller has no more tapped lands than it untaps: no leaves
    # the choice to Vellum's picks.
    untaps = source is not None and exporter.cards.untaps_up_to(source)
    if untaps and kind == "ChooseUpTo":
        # XMage only offers tapped lands. A payment either player delegated may have
        # left a land untapped that Vellum chose here.
        if card is not None and exporter.payments.left_to_xmage:
            raise Unsupported("an untap choice after XMage chose a payment's sources")
        if exporter.last_answer != (source, kind):
            exporter.emit(f'setOptionalChoice({who}, {exporter.at(p)}, "No");')
    exporter.last_answer = (source, kind)
    if purpose_of(action, p) == "keep-up-to":
        keep_up_to(exporter, who, card, p)
        return
    if purpose_of(action, p) == "keep-by-power":
        keep_by_power(exporter, who, card, p)
        return
    if kind == "ChooseUpTo" and purpose_of(action, p) == "pair":
        # XMage's soulbond asks whether to use it, and for the ability of the creature that
        # entered with soulbond, then which creature to pair it with.
        exporter.emit(f"setChoice({who}, {'false' if card is None else 'true'});")
        if card is not None and not p.pairs_entering:
            exporter.emit(f"setChoice({who}, {java_string(p.object_name(card))});")
        return
    if kind == "ChooseUpTo" and purpose_of(action, p) == "splice":
        splice_pick(exporter, who, source, card, p)
        return
    if kind == "ChooseUpTo" and picks_hand_targets(
        exporter, who, p, card, source, action
    ):
        return
    if kind == "ChooseUpTo" and puts_hand_card_without_asking(exporter, source):
        name = (
            "TestPlayer.CHOICE_SKIP"
            if card is None
            else java_string(p.object_name(card))
        )
        exporter.emit(f"setChoice({who}, {name});")
        return
    if (
        kind == "ChooseUpTo"
        and action.get("purpose", p.purpose) not in {*SEARCH_PURPOSES, "replace"}
        and hidden_picks_as_one_choice(exporter, source)
    ):
        # Vellum asks for the cards one pick after another, and asks again after a Done;
        # XMage asks once for up to that many cards, from its choices, and a skip ends them.
        # `exporter.hidden_picks` is 0 at the first pick, 1 at the second after a card and 2
        # at the second after a Done, which XMage does not ask for.
        state, exporter.hidden_picks = exporter.hidden_picks, 0
        if card is not None:
            exporter.hidden_picks = 1 if state == 0 else 0
            exporter.emit(f"setChoice({who}, {java_string(p.object_name(card))});")
        elif state != 2:
            exporter.hidden_picks = 2 if state == 0 else 0
            # XMage stops asking once no card of the hand fits, so the skip may go unasked.
            exporter.emit(
                f"setOptionalChoice({who}, {exporter.at(p)}, TestPlayer.CHOICE_SKIP);"
            )
        return
    if kind == "ChooseUpTo" and queue_hidden_pick(
        exporter, who, action, p, card, source
    ):
        return
    resolving = source or ""
    if xmage_chosen_x.answered(exporter, who, action, p, source, purpose):
        return
    if xmage_evidence.answered(exporter, who, action, p, card, source, purpose):
        return
    if top_or_bottom_answered(exporter, who, kind, what, p, purpose, resolving):
        return
    if (
        kind == "YesNo"
        and purpose == "sacrifice"
        and xmage_classes.sacrifices_up_to_one(resolving)
    ):
        # A yes is told by the pick that follows. XMage asks nothing with nothing to pick.
        if what == "No":
            skip = "TestPlayer.CHOICE_SKIP"
            exporter.emit(f"setOptionalChoice({who}, {exporter.at(p)}, {skip});")
        return
    if kind == "YesNo" and (
        (
            # Whether to sacrifice is asked as a sacrifice; whether to pay, as a payment.
            purpose in ("unless-pays", "sacrifice")
            and exporter.cards.unless(resolving, "Sacrifice")
        )
        or (
            purpose == "discard"
            and exporter.cards.discards_to_prevent_life_loss(resolving)
            and not xmage_classes.uses(resolving, "chooseUse(")
        )
    ):
        # XMage asks for zero or one cards directly. Vellum first asks whether to pay.
        if what == "No":
            exporter.emit(f"setChoice({who}, TestPlayer.CHOICE_SKIP);")
        elif p.sole_unless_candidate is not None:
            name = java_string(p.object_name(p.sole_unless_candidate))
            exporter.emit(f"setChoice({who}, {name});")
        return
    if kind == "ChooseUpTo" and exporter.cards.puts_any_on_bottom(resolving):
        # XMage's `TargetCardInHand` of any number takes the whole list at once from the
        # choice queue, so only the pick of none is queued, as a skip.
        if card is not None:
            raise Unsupported(
                "choosing hand cards for the library bottom one at a time"
            )
        exporter.emit(f"setChoice({who}, TestPlayer.CHOICE_SKIP);")
        return
    if (
        kind == "ChooseObject"
        and card is not None
        and p.purpose == "arrange"
        and xmage_arrange.orders_library_top(exporter.cards, resolving)
    ):
        xmage_arrange.reorder(exporter, who, p.surveil_look, card)
        return
    if (
        kind == "ChooseObject"
        and card is not None
        and p.purpose == "arrange"
        and bottoms_second_pick(exporter.cards, resolving)
    ):
        pick_down_to_the_last(exporter, who, resolving, card)
        return
    if (
        kind == "ChooseObject"
        and card is not None
        and p.purpose == "arrange"
        and (
            looks_else(exporter.cards, resolving)
            or exiles_one_looked_at(exporter.cards, resolving)
        )
    ):
        # The pick made when the first took nothing, or the only one of a look that exiles a
        # card, which XMage asks as a target.
        exporter.emit(f"addTarget({who}, {java_string(p.object_name(card))});")
    elif (
        kind == "ChooseObject"
        and card is not None
        and p.purpose == "arrange"
        and conditionally_takes(exporter, resolving)
    ):
        remaining = p.hand_picks_remaining
        if remaining is None:
            exporter.emit(f"setChoice({who}, {java_string(card)});")
        else:
            take(exporter, who, resolving, card, remaining)
    elif (card is not None and kind == "ChooseObject") and (
        taker := taking_card(exporter.cards, resolving)
    ):
        take(exporter, who, taker, card)
    elif (
        kind == "ChooseObject"
        and card is not None
        and (queue := zone_pick(exporter, resolving, p, action["player"]))
    ):
        exporter.emit(f"{queue}({who}, {java_string(p.object_name(card))});")
    elif kind == "ChooseUpTo" and (
        # A granted ability's scry is named for the card that grants it, whose own
        # abilities don't say it scries, so the decision's purpose says it too.
        purpose == "scry"
        or exporter.cards.scries(resolving)
    ):
        if exporter.scry is None:
            exporter.scry = start_scry(exporter, who, resolving)
        if card is not None:
            exporter.scry[1].append(card)
        else:
            queue_scry_bottom(exporter, done=True)
    elif exporter.scry is not None and kind == "ChooseObject" and card is not None:
        exporter.scry[2].append(card)
    elif (
        exporter.may_choose is not None and kind == "ChooseObject" and card is not None
    ):
        if exporter.may_choose:
            exporter.emit(f"{exporter.may_choose}({who}, {java_string(card)});")
        exporter.may_choose = None
    elif kind == "ChooseUpTo" and purpose in (
        "look",
        "separate",
        "separate-revealed",
    ):
        if purpose == "look" and (
            granter := granted_hand_put(exporter.cards, resolving)
        ):
            pick_hand_put(exporter, who, p, card, granter)
            return
        look_take(exporter, who, p, card, source)
        return
    elif kind == "YesNo" and answer_optional_pick(
        exporter, who, p, resolving, what, purpose
    ):
        return
    elif action.get("purpose", p.purpose) == "exile-cost" and exporter.cards.crafts(
        source or ""
    ):
        name = None if card is None else p.object_name(card)
        xmage_craft.material(exporter, who, name)
    elif purpose == "tap-cost" and exporter.cards.unless(resolving, "Tap"):
        # "Unless you tap an untapped permanent": XMage asks yes or no before which one.
        exporter.emit(f"setChoice({who}, {'false' if card is None else 'true'});")
        if card is not None:
            exporter.emit(f"setChoice({who}, {java_string(p.object_name(card))});")
    elif action.get("purpose", p.purpose) == "tap-cost":
        xmage_exile.tap_cost(exporter, who, p, card, resolving)
    elif action.get("purpose", p.purpose) == "enlist":
        xmage_exile.enlist(exporter, who, p, card)
    elif (
        action.get("purpose", p.purpose) == xmage_counters.PURPOSE and card is not None
    ):
        xmage_counters.picked(exporter, who, p, p.object_name(card))
    elif action.get("purpose", p.purpose) == "return-to-hand-cost" and card is not None:
        exporter.emit(return_cost_choice(who, p.object_name(card)))
    elif kind == "Target" and action.get("purpose") == "retarget":
        exporter.retargeted = who
        exporter.emit(f"setChoice({who}, false);")
    elif kind == "Target" and p.kept is not None and "purpose" not in action:
        exporter.retargeted = who
        copied = p.topmost_spell()
        abilities = copied is not None and exporter.cards.targets_abilities(copied)
        for line in p.new_target(who, pick, exporter.player, abilities):
            exporter.emit(line)
    elif kind == "Priority" and what == "Pass":
        if p.stack:
            exporter.prepare(who, p)
            if exporter.resolver not in (None, who):
                # XMage would consume this pass to resolve the other player's object.
                exporter.emit(p.stack_wait(exporter.at(p), who))
                exporter.resolver = None
            exporter.payments.resolve_at = (p.turn, p.step, len(exporter.lines))
            exporter.emit(f"resolveTop({exporter.at(p)}, {who});")
    elif kind == "Target" and card is not None:
        if p.target_ref is not None:
            name = permanent_target(p.target_ref, exporter.player)
        else:
            target = copied_target(exporter, source, card)
            name = ability_target(exporter, p, source, target)
        xmage_commander.queue_opponent_who_targets(exporter, who, p, source)
        exporter.emit(f"addTarget({who}, {java_string(name)});")
        stop_short_of_most(exporter, who, action, p, source)
    elif kind == "Target" and what == "Player":
        exporter.emit(f"addTarget({who}, {exporter.player(pick['player'])});")
        stop_short_of_most(exporter, who, action, p, source)
    elif kind == "TargetCount" and what == "Number":
        n = cast(int, pick["n"])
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
            exporter.emit(f"addTarget({who}, TestPlayer.TARGET_SKIP);")
        elif n < most:
            exporter.targets_short = exporter.targets_announced = n
    elif kind in (
        "Attacker",
        "AttackTarget",
        "Blocker",
        "BlockTarget",
        "DamageDivision",
    ):
        exporter.combat.answer(exporter, action, p)
    elif kind == "TriggerOrder" and card:
        ref = cast(Json | None, action.get("source_ref", p.source_ref))
        text = trigger_choice(exporter, card, pick, ref) or p.object_name(card)
        exporter.emit(f"setChoice({who}, {java_string(text)});")
    elif action.get("purpose", p.purpose) == "card-name":
        # XMage asks for a name (`ChooseACardNameEffect`); Vellum numbers the game's names.
        xmage_commander.queue_looked_at_opponent(exporter, who, source)
        exporter.emit(f"setChoice({who}, {java_string(card or ANOTHER_CARD)});")
    elif action.get("purpose", p.purpose) == "mana-color" and kind == "ChooseUpTo":
        # XMage asks whether to add mana before it asks for the color.
        exporter.emit(f"setChoice({who}, {'false' if what == 'Done' else 'true'});")
        if what == "Number":
            exporter.emit(f"setManaColorChoice({who}, {cast(int, pick['n'])});")
    elif (
        action.get("purpose", p.purpose) in ("color", "mana-color") and what == "Number"
    ):
        color_choice(exporter, who, p, resolving, cast(int, pick["n"]))
    elif action.get("purpose", p.purpose) == "choose-player" and what == "Player":
        if xmage_commander.opponent_chooses_target(source):
            exporter.emit(f"addTarget({who}, {exporter.player(pick['player'])});")
        elif not xmage_classes.targets_chosen_player(resolving):
            choose_player(exporter, who, pick["player"])
        elif "purpose" not in action:
            # The class chooses the player with `chooseTarget`, and only among several.
            exporter.emit(f"addTarget({who}, {exporter.player(pick['player'])});")
    elif purpose_of(action, p) == "choose-land-or-nonland" and what in ("Yes", "No"):
        # XMage asks "land or nonland" (`chooseUse`), yes for land, then which opponent
        # guesses, even where only one can, which Vellum does not ask.
        exporter.emit(f"setChoice({who}, {'true' if what == 'Yes' else 'false'});")
        other = "PlayerB" if who == "playerA" else "PlayerA"
        exporter.emit(f"setChoice({who}, {java_string(other)});")
    elif purpose_of(action, p) == "keep-flip":
        xmage_guards.keep_flip(what)
    elif purpose_of(action, p) == "guess-mana-value" and what == "Number":
        exporter.emit(f"setChoice({who}, {'true' if pick['n'] == 0 else 'false'});")
    elif purpose_of(action, p) == "parity" and what == "Named":
        # XMage asks "Odd or even?" (`chooseUse`), yes for odd, except as a permanent enters,
        # where the word itself is chosen (`ChooseModeEffect`).
        said = "true" if pick["name"] == "Odd" else "false"
        if xmage_classes.uses(resolving, "ModeChoice.ODD"):
            said = java_string(cast(str, pick["name"]).lower())
        exporter.emit(f"setChoice({who}, {said});")
    elif purpose_of(action, p) in ("basic-land-type", "card-type") and what == "Named":
        xmage_commander.queue_looked_at_opponent(exporter, who, source)
        exporter.emit(f"setChoice({who}, {java_string(cast(str, pick['name']))});")
    elif action.get("purpose", p.purpose) == "creature-type" and what == "Named":
        xmage_commander.queue_opponent_who_chooses(exporter, who, source)
        exporter.emit(f"setChoice({who}, {java_string(creature_type(pick['name']))});")
    elif purpose_of(action, p) == "planeswalker-type" and what == "Named":
        name = java_string(planeswalker_type(pick["name"]))
        exporter.emit(f"setChoice({who}, {name});")
    elif action.get("purpose", p.purpose) == "mutate" and what in ("Yes", "No"):
        # XMage asks "UNDER or OVER", yes for under (`PermanentImpl.mutate`). Vellum's is over.
        exporter.emit(f"setChoice({who}, {'true' if what == 'No' else 'false'});")
    elif action.get("purpose", p.purpose) == "wish":
        exporter.emit(f"setChoice({who}, {'false' if card is None else 'true'});")
        if card is not None:
            exporter.emit(f"setChoice({who}, {java_string(card)});")
    elif action.get("purpose", p.purpose) == "replace":
        refuse_madness_choice(exporter.cards)
        # Dredge's yes or no (`chooseUse`); mandatory effects' order by source name.
        yes = "false" if card is None else "true"
        name = java_string(p.object_name(card)) if card else yes
        exporter.emit(f"setChoice({who}, {name if kind == 'ChooseObject' else yes});")
    elif queue_entry_sacrifice(
        exporter, p, action, resolving, kind, card, who
    ) or queue_gives_up(exporter, p, action, resolving, card, who):
        pass
    elif (
        action.get("purpose", p.purpose) == "sacrifice"
        and card is not None
        and exporter.cards.unless(resolving, "Sacrifice")
    ):
        exporter.emit(f"setChoice({who}, {java_string(p.object_name(card))});")
    elif action.get("purpose", p.purpose) == KEEP_BY_TYPE and card is not None:
        # Queue the permanent for the callback the resolving effect uses.
        targets = exporter.cards.keep_by_type_as_targets(source or "")
        command = "addTarget" if targets else "setChoice"
        exporter.emit(f"{command}({who}, {java_string(p.object_name(card))});")
    elif (kind in CHOICE_KINDS or bending) and card is not None:
        # A card searched for is in a library, so it goes by its own name even when a
        # face-down permanent is the same card.
        name = java_string(card if purpose in SEARCH_PURPOSES else p.object_name(card))
        # XMage's simultaneous discard effect uses TargetDiscard for each player.
        if purpose == "discard" and discards_together(exporter, resolving):
            queue_discard(exporter, who, p.object_name(card))
            return
        elif purpose == "discard" and p.discards_hand is not None:
            return  # XMage discards a whole hand without asking.
        elif (
            purpose == "discard"
            and not xmage_classes.uses(resolving, "DrawDiscardControllerEffect(")
            and forced_to_discard_next(exporter)
        ):
            exporter.emit(optional_answer(exporter, who, p, p.object_name(card)))
            return
        elif purpose in ("discard", "sacrifice"):
            # These picks use the choice queue even when a later search needs targets.
            command = "setChoice"
            if purpose == "discard":
                name = discard_or_another(exporter, resolving, p.object_name(card))
            if card == resolving and xmage_guards.copies_itself_then_sacrifices(
                exporter.cards, resolving
            ):
                name = java_string(f"{p.object_name(card)}[no copy]")
        else:
            command = choice_command(exporter, source, kind, purpose)
        emit_choice(exporter, who, command, name, purpose, resolving)
        if bending and not xmage_waterbend.more_picks(exporter, action, p):
            xmage_waterbend.stop(exporter, who, p)
    elif action.get("purpose", p.purpose) == "proliferate" and what == "Player":
        # XMage's proliferate (`ProliferateEffect`) takes permanents and players from the
        # choice queue, a player by name ("PlayerA").
        variable = exporter.player(pick["player"])
        name = variable[0].upper() + variable[1:]
        exporter.emit(f"setChoice({who}, {java_string(name)});")
    elif action.get("purpose", p.purpose) == "delve" and what == "Done":
        pass  # XMage's delve ends once it has as many cards as generic mana left to pay
    elif bending and what == "Done":
        xmage_waterbend.stop(exporter, who, p)
    elif kind == "ChooseUpTo" and what == "Done":
        if decline(exporter, who, source, kind, purpose) == "setChoice":
            exporter.lines.extend(skipped_zones(exporter, who, resolving, p))
    elif kind == "CastOffer" and what == "Pass":
        exporter.emit(f"setChoice({who}, false);")
    elif kind == "CastOffer" and what == "Card" and card is not None:
        exporter.emit(offered_card(exporter, who, p, source, card))
        exporter.emit(f"setChoice({who}, true);")
    elif kind in YES_NO_KINDS and what in ("Yes", "No", "Card"):
        if action.get("purpose", p.purpose) == "repeat":
            exporter.lines.extend(first_repeat(exporter, who, resolving))
        if not unasked_soulshift(exporter, resolving, what):
            yes = "false" if what == "No" else "true"
            declines = what == "No" and may_discard(exporter.cards, resolving)
            unasked_yes = what == "Yes" and pays_without_asking(resolving)
            discard_cost = purpose == "may" and optional_discard_cost(resolving)
            exporter.emit(
                optional_answer(exporter, who, p, "No" if what == "No" else "Yes")
                if declines or unasked_yes or discard_cost
                else f"setChoice({who}, {yes});"
            )
    elif kind == "X" and what == "Number":
        exporter.announced_x = cast(int, pick["n"])
        exporter.emit(x_answer(exporter, who, p, exporter.announced_x))
    else:
        raise Unsupported(f"answering {kind} with {what}")


def stop_short_of_most(
    exporter: Exporter, who: str, action: Json, p: Position, source: str | None
) -> None:
    """Tells XMage to stop after the last target chosen, a card or a player: it asks for "up to N"
    targets until N are chosen or it is told to stop."""
    if exporter.targets_short is None:
        return
    exporter.targets_short -= 1
    if "purpose" in action:
        # Vellum answered silently because the target was the only one left, so XMage has no
        # candidate to ask about and queues no skip.
        exporter.targets_short = None
        if xmage_retarget.offers_itself(exporter, action, p, source):
            exporter.emit(f"addTarget({who}, TestPlayer.TARGET_SKIP);")
    elif exporter.targets_short == 0:
        exporter.targets_short = None
        if not xmage_exile.graveyard_used_up(exporter, action, p, source):
            exporter.emit(f"addTarget({who}, TestPlayer.TARGET_SKIP);")


def plays_offer(cards: Cards, card: str | None) -> bool:
    """Whether resolving `card` offers to play a card rather than cast it, as hideaway's "you
    may play the exiled card without paying its mana cost" does: Vellum asks one pick of the
    card or none, and XMage which card to play, from the choice queue, then plays it without
    asking more. A card that plays any number of cards has XMage ask of each as it does of a
    cast."""
    if card is None or xmage_classes.uses(card, "castMultipleWithAttributeForFree("):
        return False
    return any(
        i["kind"] == "MayCast" and i.get("cast_face") == "Played"
        for i in cards.instructions(card)
    )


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


def purpose_of(action: Json, p: Position) -> object:
    """The purpose of the decision an action answers."""
    return action.get("purpose", p.purpose)


def splice_pick(
    exporter: Exporter, who: str, spell: str | None, card: str | None, p: Position
) -> None:
    """Vellum's pick of a card to splice onto `spell`, or Done (CR 702.47a). XMage asks "Splice
    a card?", then which card as a target, then "Splice another card?" while one more card can
    be spliced, so each pick is a yes and a card, and Done is a no. Vellum asks again exactly
    while a card can still be spliced, as XMage does."""
    if card is None:
        exporter.emit(f"setChoice({who}, false);")
        return
    exporter.emit(f"setChoice({who}, true);")
    exporter.emit(f"addTarget({who}, {java_string(p.object_name(card))});")
    if spell is not None:
        exporter.hand_cards.spliced.setdefault(spell, []).append(p.object_name(card))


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

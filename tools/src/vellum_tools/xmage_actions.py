"""Cast spells and activate abilities from an XMage scenario export."""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from . import (
    xmage_costs,
    xmage_counters,
    xmage_division,
    xmage_exile,
    xmage_gift,
    xmage_guards,
    xmage_mana_choice,
    xmage_pool,
    xmage_recorded_mana,
    xmage_retarget,
    xmage_stack,
    xmage_waterbend,
)
from .card_facts import Json, Unsupported
from .xmage_cast_choices import cast_choices, pay_repeatedly
from .xmage_exile import asked_costs
from .xmage_java import (
    REPEATED,
    activate_on_stack,
    java_string,
    permanent_target,
    spell_cast,
)
from .xmage_take import activated_take, take_leading_permanent, take_targets
from .xmage_trace import ObjectPayment, Position, resolved_above

if TYPE_CHECKING:
    from .xmage import Exporter


def cast_spell(exporter: Exporter, action: Json, p: Position) -> None:
    exporter.conspire_taps_pending = 0
    who = exporter.player(action["player"])
    card = cast(str, action["card"])
    face = cast(int, action["face"])
    chosen = spell_cast(
        exporter.cards, card, face, p.supported_castings(exporter.cards, action)
    )
    xmage_retarget.cast_changer(exporter, card, who)
    xmage_guards.refuse_payment_taken_unasked(
        exporter.cards.card_of(card), exporter.faces.oracle.get(card, "")
    )
    name = chosen.command
    name += xmage_exile.using_plot(exporter, action)
    if xmage_exile.own_ability_cast(exporter, action, p, face):
        return
    no_mana = exporter.cards.forbids_spending_mana(card, face)
    objects = ObjectPayment.after_cast(exporter.actions, exporter.trace, exporter.index)
    # A split card is cast from its graveyard as one of its halves, never fused.
    split_half = exporter.cards.shapes.get(card) in ("Split", "Room") and face in (0, 1)
    whole = face == 0 and name == card
    if card in p.flashback and name == chosen.name and (whole or split_half):
        if objects is not None:
            raise Unsupported("flashback with convoke or improvise")
        xmage_exile.flashback(exporter, action, p, name)
        return
    missed_passes = exporter.prepare(who, p, starts=True)
    xmage_costs.phyrexian_life(exporter, who, exporter.faces.mana_cost.get(card, ""))
    xmage_stack.wait_for_top(exporter, who, p, missed_passes=missed_passes)
    # Even tapping a mana source gives the other test player another priority.
    # Wait for the earlier trigger before starting to pay for the response.
    spell = p.topmost_spell()
    if spell is not None and not exporter.cards.targets_abilities(card, chosen.face):
        exporter.lines.extend(
            resolved_above(
                exporter.trace,
                exporter.index,
                exporter.at(p),
                who,
                exporter.cards.split_second,
            )
        )
    cast_payment = None
    if objects is None:
        paid = exporter.payment()
        cast_payment = exporter.payments.for_triggering_cast(who, p, paid)
        if cast_payment is None and face == 0 and not action["costs"]:
            cast_payment = xmage_recorded_mana.for_cast(exporter, who, p, paid, card)
        if cast_payment is None:
            exporter.pay(who, p, None)
    else:
        if objects.delve and objects.objects and not no_mana:
            raise Unsupported("delve combined with convoke or improvise")
        cost = exporter.faces.mana_cost.get(card, "")
        if (
            face != 0
            or action["costs"]
            or any(s in cost for s in ("{S}", "{C}"))
            or "/" in cost
            and not no_mana
        ):
            raise Unsupported(f"{objects.purpose} with a nonstandard mana cost")
        exporter.taken.update(map(id, objects.answers))
    # XMage's stack clause asks for a spell anywhere on the stack, so a cast in response to
    # an ability above a spell (a storm trigger above its spell) waits for that spell too.
    targets = "TestPlayer.NO_TARGET"
    targets_in_cast = exporter.cards.targets_in_cast(card, chosen.face)
    if exporter.cards.targets_abilities(card, chosen.face):
        names = take_targets(exporter, action["player"])
        spells_by_name = {item["name"] for item in p.stack if item["spell"]}
        targets = java_string(
            "^".join(
                n if targets_in_cast and n in spells_by_name else p.stack_ability(n)
                for n in names
            )
        )
        # XMage names the ability by its prefix alone and takes any ability on the stack,
        # so the cast waits for the stack Vellum cast it at.
        exporter.emit(p.stack_wait(exporter.at(p), who))
    elif targets_in_cast:
        targets = java_string("^".join(take_targets(exporter, action["player"])))
    elif first := take_leading_permanent(exporter, action["player"]):
        targets = java_string(first)
    if p.stack and not any(cast(bool, item["spell"]) for item in p.stack):
        # XMage's spell abilities are named "Cast <card>"; an ability's text is its rule.
        exporter.emit(
            f"castSpell({exporter.at(p)}, {who}, {java_string(name)}, {targets}, "
            f'"Cast ", StackClause.WHILE_NOT_ON_STACK);'
        )
    elif spell is None and targets == "TestPlayer.NO_TARGET":
        exporter.emit(f"castSpell({exporter.at(p)}, {who}, {java_string(name)});")
    elif spell is None:
        exporter.emit(
            f"castSpell({exporter.at(p)}, {who}, {java_string(name)}, {targets});"
        )
    else:
        exporter.emit(
            f"castSpell({exporter.at(p)}, {who}, {java_string(name)}, {targets}, "
            f"{java_string(spell)});"
        )
    xmage_costs.prepare_cast_costs(exporter, action, p)
    cost_face = face if chosen.face is None else chosen.face
    conspire = exporter.cards.casting_bit(card, "Conspire", cost_face, chosen.costs)
    exporter.conspire_taps_pending = (
        2 if conspire is not None and chosen.costs >> conspire & 1 else 0
    )
    xmage_division.queue_cast(exporter, who, p, card, cost_face, chosen.costs)
    following = exporter.trace[exporter.index + 1 : exporter.index + 3]
    # Vellum asks for X before how often a repeated cost is paid, and XMage the other way
    # around (it announces additional costs first), so those answers are queued here.
    paid_after_x = [t.purpose for t in following[:1]] == ["x"] and any(
        t.purpose in REPEATED for t in following[1:]
    )
    exporter.lines.extend(
        cast_choices(
            exporter.cards,
            who,
            card,
            asked_costs(exporter.cards, chosen.costs),
            cost_face,
            at=exporter.at(p),
            asks_replicate=paid_after_x
            or bool(following and following[0].purpose in REPEATED),
        )
    )
    if paid_after_x:
        answer = exporter.actions[exporter.index + 2]
        pay_repeatedly(exporter, who, cast(int, cast(Json, answer["pick"])["n"]), card)
        exporter.taken.add(id(answer))
    xmage_gift.promise(exporter, who, card, chosen.costs, cost_face)
    xmage_counters.starts_paying(
        exporter,
        xmage_counters.cast_option_parts(exporter, card, cost_face, chosen.costs),
    )
    teamwork = exporter.cards.casting_bit(card, "Teamwork", cost_face)
    if teamwork is not None and chosen.costs >> teamwork & 1:
        xmage_costs.crew_picks(exporter, who, p, teamwork=True)
    if cast_payment is not None:
        exporter.emit(cast_payment)
    if objects is None and face == 0 and not action["costs"]:
        xmage_pool.spend_recorded(exporter, who, exporter.faces.mana_cost.get(card, ""))
    if objects is not None:
        if no_mana:
            exporter.lines.extend(xmage_exile.object_only_payment(who, objects))
            exporter.payments.as_made = True
        else:
            exporter.emit(exporter.payments.for_cast(who, objects))
    if exporter.cards.unless_pays(card, chosen.face):
        exporter.unless_pays[chosen.name] = xmage_retarget.target_controller(
            exporter, action["player"], card
        )
    if exporter.cards.takes(card, chosen.face) is not None:
        exporter.take_pending = chosen.name
        casualties = sum(
            1
            for option in exporter.cards.casting(card, cost_face, chosen.costs)
            if option["keyword"] == "Casualty"
            and chosen.costs >> cast(int, option["bit"]) & 1
        )
        if casualties:
            exporter.copy_takes[chosen.name] = casualties


def activate(exporter: Exporter, action: Json, p: Position) -> None:
    who = exporter.player(action["player"])
    card = cast(str, action["card"])
    written, how, index = exporter.cards.ability_card(card, action["ability"])
    exporter.cards.refuse_limited_mana(written, how, index)
    priced = exporter.cards.priced_activation_text(written, how, index)
    mana = exporter.cards.instant_mana_text(written, how, index)
    if mana is None and how == "Own":
        mana = priced or exporter.cards.tap_mana_text(written, how, index)
    if mana:
        exporter.prepare(who, p, starts=True)  # off the stack (CR 605.3b)
        if priced:
            exporter.pay(who, p, card)
            if " or " in mana:
                mana = xmage_mana_choice.split_mana_choice(exporter, mana)
        exporter.emit(exporter.cards.tap_source(exporter.at(p), who, card, mana))
        exporter.lines.extend(
            xmage_mana_choice.tapped_as_cost(exporter, who, card, (written, how, index))
        )
        if xmage_mana_choice.COMBINATION in mana:
            exporter.emit(xmage_mana_choice.combination_choice(exporter, who, mana))
        return None
    text = xmage_costs.ability_text(exporter.cards, written, how, index)
    if text is None:
        raise Unsupported(f"{card}'s ability {how} {index}")
    taps_itself = xmage_guards.taps_itself(exporter.cards, written, how, index)
    if taps_itself:
        xmage_guards.refuse_tapped_by_xmage(exporter, who, card)
    # Foretell, plot and suspend are special actions, which use no stack (CR 116.2).
    missed_passes = exporter.prepare(
        who, p, starts=not text.startswith(("Foretell", "Plot", "Suspend"))
    )
    # Only a {T} cost taps the source for itself; otherwise Vellum may have tapped it for mana.
    tapped = xmage_costs.taps_others(exporter.cards, written, how, index)
    xmage_stack.wait_for_top(exporter, who, p, missed_passes=missed_passes)
    exporter.pay(who, p, card if taps_itself else None, mana_only=tapped)
    xmage_costs.phyrexian_life(exporter, who, text.partition(":")[0])
    xmage_counters.remove_any_counters(exporter, who, written, how, index)
    xmage_counters.activated(exporter, written, how, index)
    activated_take(exporter, card, how, index)
    if text.startswith("Plot"):
        exporter.plotted.add(card)
    # VellumScenarioTest uses the name before the tab to disambiguate shared prefixes.
    # A face-down permanent has no name there (CR 708.2a).
    source = exporter.source_alias(p.source_ref) if p.source_ref else card
    named = text if card in p.face_down else f"{source}\t{text}"
    exporter.activated_text = text
    if (target := exporter.random_targets.get(exporter.index)) is None:
        exporter.emit(activate_on_stack(exporter.at(p), who, named, p.spell_on_top()))
    else:
        if p.stack:
            exporter.emit(
                p.stack_wait(exporter.at(p), who, top=str(p.stack[-1]["name"]))
            )
        if target["kind"] == "Player":
            seat = exporter.player(target["player"])
            name = f"targetPlayer={seat[0].upper() + seat[1:]}"
        else:
            name = permanent_target(cast(Json, target["object"]), exporter.player)
        exporter.emit(
            f"activateWithRandomTarget({exporter.at(p)}, {who}, {java_string(named)}, {java_string(name)});"
        )
    xmage_pool.spend_for_ability(exporter, who, written, how, index)
    xmage_costs.offered_free(exporter, who, card, p, text)
    if "waterbend {" in text.partition(":")[0].lower():
        if not xmage_waterbend.picks_next(exporter):
            xmage_waterbend.stop(exporter, who, p)
    # XMage reads the X of a discard from the target, and asks only the X of a sacrifice.
    if not any(
        part["action"] == "Discard"
        for part in xmage_counters.cost_parts(exporter, written, how, index)
    ):
        xmage_costs.settled_x(exporter, who)
    if ability := exporter.cards.ability(written, how, index):
        instructions = cast("list[Json]", ability.get("instructions", []))
        xmage_division.queue(exporter, instructions, who, p)
        exporter.division = xmage_division.waiting(exporter, card, instructions)
    if text.startswith(("Crew", "Saddle")):
        parts = xmage_counters.cost_parts(exporter, written, how, index)
        xmage_costs.crew_picks(
            exporter,
            who,
            p,
            alternate=xmage_costs.alternate_crew_power(parts) is not None,
        )

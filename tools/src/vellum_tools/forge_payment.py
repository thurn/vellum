"""Replay casting choices and mana payments in the Forge harness."""

from __future__ import annotations

from collections.abc import Sequence
from typing import cast

from . import forge_assist
from .card_facts import Cards, payment_position, printed_mode, Unsupported
from .mana_symbols import made_for_taps
from .oracle_choices import COPY_ORDER, name_counter, refuse_like_spells
from .forge_taps import recorded_tap
from .payment_trace import TAPPED_AS_COST, turns_face_up

JsonObject = dict[str, object]


def starts_payment(step: JsonObject) -> bool:
    """Whether the harness will pay for a spell or an activated ability."""
    return step["op"] in ("cast", "activate") or (
        step.get("kind") == "CastOffer"
        and cast(JsonObject, step["pick"])["pick"] == "Cast"
    )


def add_unless_payment(step: JsonObject, after: JsonObject, cards: Cards) -> None:
    """Keep Forge from spending a later spell's source on an earlier trigger."""
    if step["op"] != "answer":
        return  # An assertion about the open question pays for nothing.
    pick = cast(JsonObject, step["pick"])
    # The last answer about the dice to reroll pays for them.
    rerolls = step.get("purpose") == "reroll-dice"
    if not rerolls and (step.get("kind") != "YesNo" or pick["pick"] != "Yes"):
        return
    names = cast(list[str], after.get("taps", []))
    mana = cast(list[JsonObject], after.get("mana", []))
    recorded = [
        recorded_tap(cards, name, made)
        for name, made in zip(names, made_for_taps(names, mana), strict=True)
    ]
    if recorded and None not in recorded:
        step["pick"] = {**pick, "taps": recorded}


def add_assist_payment(
    step: JsonObject,
    actions: Sequence[JsonObject],
    trace: Sequence[JsonObject],
    index: int,
    cards: Cards,
) -> None:
    """Names the sources that the player who helps with assist taps for the amount that `step`, the
    answer at `actions[index]`, says."""
    start = next(i for i in range(index, -1, -1) if actions[i]["action"] == "Cast")
    after = trace[index + 1] if index + 1 < len(trace) else {}
    if forge_assist.undone(after, actions[start].get("card")):
        # Forge's harness can't begin a cast that it can't finish paying for.
        raise Unsupported("a cast undone because its caster can't pay after assist")
    pick = cast(JsonObject, step["pick"])
    if not pick["n"]:
        return
    names = cast(list[str], after.get("taps", []))
    made = made_for_taps(names, cast(list[JsonObject], after.get("mana", [])))
    count = forge_assist.helper_taps(after, cast(int, pick["n"]))
    taps_of_helper = [
        recorded_tap(cards, name, product) or name
        for name, product in zip(names[:count], made[:count], strict=True)
    ]
    step["pick"] = {**pick, "taps": taps_of_helper}


def refuse_cost_choice(purpose: object) -> None:
    """Refuses a choice that Forge's AI makes itself, asking its controller nothing."""
    if purpose in ("exile-cost", "exile-other-cost"):
        # It pays a spell's costs (AiCostDecision).
        raise Unsupported("a choice of the cards an exile cost takes")
    if purpose == "remove-counter-kind":
        # It pays a cost's counters (AiCostDecision), and chooses the kinds an effect removes
        # with its own logic.
        raise Unsupported("a choice of the kind of counter to remove")


def add_position_details(step: JsonObject, position: JsonObject) -> None:
    """Record what the harness must know of the position `step` was taken in: the source zone
    of a graveyard cast, the symbol a convoker pays, and how many objects were on the stack as
    a player with priority cast or activated something (`held`) or chose a mode (`mode_depth`). Vellum resolves an object with
    no `Resolve` action when both players could only pass, so `held` leaves that object out.
    Forge still has it on its stack, and the harness passes until it resolves. The object can
    put a trigger on the stack in its place, which leaves both stacks the same size, so
    `held_ability` says that an ability, not a spell, was on top."""
    name_counter(step, position)
    if step.get("purpose") == COPY_ORDER:
        refuse_like_spells(
            cast(JsonObject, step["pick"]),
            cast(list[JsonObject], position.get("stack", [])),
        )
    if step["op"] in ("cast", "activate") and position.get("kind") == "Priority":
        if stack := cast(list[JsonObject], position.get("stack", [])):
            step["held"] = len(stack)
            if not stack[-1].get("spell", True):
                step["held_ability"] = True
    if step["op"] == "cast" and position.get("cast_from") == "Graveyard":
        step["from_graveyard"] = True
    if step.get("kind") == "Mode":
        # Whose modes these are: an ability that triggered on a modal spell asks for its own
        # right after the spell's, with one more object on the stack.
        step["mode_depth"] = len(cast(list[JsonObject], position.get("stack", [])))
    if step.get("purpose") != "convoke":
        return
    symbol = {
        key: position[key]
        for key in ("convoke_color", "convoke_pair")
        if key in position
    }
    if symbol:
        step["pick"] = {**cast(JsonObject, step["pick"]), **symbol}


def add_mode_mana(step: JsonObject, answer: JsonObject, position: JsonObject) -> None:
    """Tell Forge which extra symbols the selected mode needs before it floats mana."""
    index = printed_mode(answer)
    if index is None:
        return
    costs = cast(list[str], position.get("mode_costs", []))
    mana = costs[index] if index < len(costs) else position.get("mode_cost")
    if mana and mana != "{0}":
        step["pick"] = {**cast(JsonObject, step["pick"]), "mode_mana": mana}


def replays_plan(action: JsonObject, paid_as_made: bool) -> bool:
    """Whether `action` answers a choice among the ways to pay ("PaymentPlan") that the
    harness need not answer: the payment before it tapped every one of its sources for the
    mana Vellum made, as for a source of restricted mana, so Forge pays from that mana.
    """
    return (
        paid_as_made
        and action["action"] == "Answer"
        and action["kind"] == "PaymentPlan"
    )


# The purpose of the question whether to move a commander to the command zone (CR 903.9a,
# CR 903.9b), which a resolving spell can lead to.
COMMAND_ZONE = "command-zone"


def resolve_after_choice(before: JsonObject, after: JsonObject) -> JsonObject | None:
    """Replay what Vellum resolved after its last casting choice (paying counters is none).
    The next decision may be a priority or the question whether to move a commander that the
    resolution killed to the command zone (CR 903.9a)."""
    if before.get("purpose") == "pay-any-counters":
        return None
    if before.get("purpose") in (
        "learn",
        "forage",
        "anchor",
        "form",
        "create-token-kind",
        "card-to-copy",
        "door",
        "one-of",
        "bid-life",
        "pay-any-life",
        "add-counter-kind",
        "choose-keyword",
        "vote",
        "choose-number",
        "choose-letter",
        "read-ahead",
        "pay-up-to",
        "sector",
        "ignore-die",
        "reroll-dice",
        "adjust-die",
        "die-direction",
        "exchange-die",
        "exchange-base-stat",
        "reroll-stored-dice",
        "sticker-object",
        "choose-sticker",
        "name-position",
    ):
        # Forge asks learn's one card, whether to forage, which token to create or card to
        # copy, an entering permanent's anchor word, form or starting chapter, the door to
        # unlock or lock, which instruction to follow, a letter, which counter or keyword to grant,
        # the sector an ability acts on, which roll to ignore, change, exchange or
        # make again, the life to pay, each player's bid or vote, or the object and
        # sticker to place and where its words go, while the spell or ability resolves.
        return None
    if before.get("purpose") in (
        "choose-pile",
        "choose-revealed-pile",
        "exiled-piles",
        "search-zone",
    ):
        # A pile and the zones to search are chosen as an ability resolves, inside the Resolve that
        # began it.
        return None
    if before.get("purpose") == "may-pay-either":
        # The way to pay is chosen as the effect resolves, inside the Resolve that began it.
        return None
    same_step = (before.get("turn"), before.get("step")) == (
        after.get("turn"),
        after.get("step"),
    )
    asked = after.get("kind") not in (None, "Priority")
    if "kind" not in after or not same_step:
        return None
    if asked and (after.get("purpose") != COMMAND_ZONE or "stack" not in after):
        return None
    pending = cast(list[JsonObject], before.get("stack", []))
    remaining = cast(list[JsonObject], after.get("stack", []))
    if len(pending) <= len(remaining) or pending[: len(remaining)] != remaining:
        return None
    # Forge still holds the spell or ability: resolve it before the next assertion.
    return {"op": "resolve", "stack": len(remaining) + 1}


def retargets_as_it_resolves(steps: Sequence[JsonObject], purpose: object) -> bool:
    """Whether an answer that chooses new targets belongs to a "resolve" step before it, as that of
    Psychic Battle's ability does. That step ends once the ability has left Forge's stack, so
    another would resolve the spell under it."""
    last = next((s for s in reversed(steps) if s["op"] not in ("answer", "assert")), {})
    return purpose == "retarget" and last.get("op") == "resolve"


def resolve_after_cast(
    before: JsonObject, after: JsonObject, *, before_assert: bool = False
) -> JsonObject | None:
    """Replay a spell that Vellum cast and began to resolve with no priority in between, before
    the question its resolution asked: whether to move a commander returned to its owner's hand
    to the command zone instead (CR 903.9b), asked with the spell still on the stack, or whether
    to move one that died to the command zone (CR 903.9a), asked after it left, or before an
    assertion that expects the spell already resolved (`before_assert=True`). Vellum gives no
    priority to a player who could only pass, so the trace goes from the cast straight to that
    question or assertion, while Forge still holds the spell. Only those cases are replayed so:
    Vellum asks others, such as the order of a cast trigger, where Forge has nothing to resolve
    yet. A spell still on the stack counts as resolving only once its costs were paid (`taps`),
    the last step of casting it (CR 601.2h)."""
    same_step = (before.get("turn"), before.get("step")) == (
        after.get("turn"),
        after.get("step"),
    )
    if "stack" not in after or not same_step:
        return None
    if not before_assert and after.get("purpose") != COMMAND_ZONE:
        return None
    stack = cast(list[JsonObject], before.get("stack", []))
    remaining = cast(list[JsonObject], after.get("stack", []))
    resolved = remaining == stack
    resolving = (
        not before_assert
        and len(remaining) == len(stack) + 1
        and remaining[: len(stack)] == stack
        and bool(after.get("taps"))
    )
    if not (resolved or resolving):
        return None
    return {"op": "resolve", "stack": len(stack) + 1}


def resolve_after_activation(
    steps: Sequence[JsonObject], before: JsonObject, after: JsonObject
) -> JsonObject | None:
    """Replay an ability that Vellum resolved as it was activated. Vellum gives no priority to a
    player who could only pass (a player with nothing left after sacrificing the source for the
    cost), so the trace goes from the activation to a priority with the same stack, while Forge
    still holds the ability. A mana ability uses no stack (CR 605.3b), and `activation` tells the
    harness to skip the step where Forge put nothing on the stack, as for a special action.
    """
    activated = next((s for s in reversed(steps) if s["op"] == "activate"), None)
    if activated is None or activated.get("mana"):
        return None
    if after.get("kind") != "Priority" or (before.get("turn"), before.get("step")) != (
        after.get("turn"),
        after.get("step"),
    ):
        return None
    stack = cast(list[JsonObject], before.get("stack", []))
    if cast(list[JsonObject], after.get("stack", [])) != stack:
        return None
    return {"op": "resolve", "stack": len(stack) + 1, "activation": True}


def resolved_silently(
    steps: Sequence[JsonObject],
    previous: JsonObject,
    before: JsonObject,
    after: JsonObject,
    current: JsonObject | None = None,
) -> list[JsonObject]:
    """The `resolve` step, if any, for what Vellum resolved within the `previous` action."""
    replay = None
    if previous["action"] == "Cast":
        before_assert = current is not None and current["action"] == "Assert"
        replay = resolve_after_cast(before, after, before_assert=before_assert)
    elif previous["action"] == "Activate":
        replay = resolve_after_activation(steps, before, after)
    return [] if replay is None else [replay]


def resolved_in_cast(
    actions: Sequence[JsonObject], trace: Sequence[JsonObject], resolve: int
) -> int:
    """How many objects resolved while Vellum played the Cast action before the Resolve at
    `resolve`: Vellum gives no priority to a player who could only pass, so a counterspell cast
    at a player with no answer resolves as it is cast, where the harness waits for a Resolve.
    The Cast may be followed by the answers it asked for as it was cast, such as its targets.
    Counted where the Resolve starts at a priority with the stack before the cast, the spell on
    top, less what resolved, and no trigger added."""
    if resolve >= len(trace):
        return 0
    at = resolve - 1
    while (
        at > 0
        and actions[at]["action"] == "Answer"
        and trace[at].get("kind") != "Priority"
    ):
        if trace[at].get("purpose") in (
            "look",
            "choose-keyword",
            "attack",
            "block",
        ):
            # Forge asks which card to put onto the battlefield or which keyword to grant
            # while the spell resolves. Combat declarations happen after the stack empties.
            # Reaching that answer already required passing on the spell.
            return 0
        at -= 1
    if (
        at < 0
        or actions[at]["action"] != "Cast"
        or trace[resolve].get("kind") != "Priority"
    ):
        return 0
    before, after = (
        [item["name"] for item in cast(list[JsonObject], trace[i].get("stack", []))]
        for i in (at, resolve)
    )
    cast_onto = len(before) + 1
    if len(after) < cast_onto and before[: len(after)] == after:
        return cast_onto - len(after)
    return 0


def chooses_as_cost(cards: Cards, card: str, face: int = 0) -> bool:
    """Whether an additional cost of the face only chooses an object ("choose a creature you
    control or a warped creature card you own in exile")."""
    faces = cards.faces.get(card, [])
    return 0 <= face < len(faces) and any(
        part.get("action") == "Choose"
        for part in cast(list[JsonObject], faces[face].get("additional_cost", []))
    )


def record_payment_pick(
    paying: JsonObject | None, answer: JsonObject, purpose: object
) -> bool:
    """Put the chosen cards on the cast or activation that pays their cost."""
    if answer.get("action") != "Answer" or purpose not in (
        "delve",
        "exile-cost",
        "exile-other-cost",
        "process",
        "return-to-hand-cost",
        "remove-counters-among",
        "sacrifice",
        "blight",
        "cost-choice",
        "tap-cost",
        "station",
        "crew",
        "saddle",
        "discard",
        "choose",
        "tap-x",
        "behold",
    ):
        return False
    if purpose == "behold" and "behold" not in (paying or {}):
        # Beholding alone changes nothing but what the players have seen, so Forge's AI may behold
        # another card of the quality than the one Vellum's player picked.
        return True
    # "Sacrifice an artifact: Add {C}{C}" and "Tap an untapped Druid you control: Add {G}".
    mana_cost = (
        purpose == "sacrifice"
        or purpose in ("choose", "tap-cost")
        and (paying is not None and paying.get("taps_chosen"))
    )
    if (
        paying is None
        or paying.get("mana")
        and not mana_cost
        or answer["player"] != paying["player"]
    ):
        if purpose == "return-to-hand-cost":
            raise Unsupported(
                "a return-to-hand cost outside a scripted cast or non-mana activation"
            )
        return False
    if purpose in ("choose", "tap-x", "tap-cost") and paying.get("taps_chosen"):
        purpose = "tap-chosen"
    if purpose == "tap-x":
        return False
    if (
        purpose == "choose"
        and "choose-cost" not in paying
        and "unattach-cost" not in paying
    ):
        return False
    if purpose == "tap-cost":
        options = str(paying.get("cost", "")).split(",")
        # A cast that lists its replicate cost's taps ("Replicate—Tap an untapped Dalek you control")
        # takes them as conspire's.
        if "Conspire" not in options and "tap-cost" not in paying:
            if "tap-chosen" not in paying:
                return False
            purpose = "tap-chosen"
    # A discard is a cost only of an activation that says how many cards it takes; a
    # spell's, and what an ability does as it resolves, are not scripted here.
    if purpose == "discard" and len(
        cast(list[JsonObject], paying.get("discard-cost", []))
    ) >= cast(int, paying.get("discards", 0)):
        return False
    exile = purpose in ("exile-cost", "exile-other-cost")
    # An activation's cost exiles what its player chooses, "Exile a creature you control"
    # or "Exile a card from your graveyard". So does a cast that lists its picks, "you may exile
    # any number of creature cards from your graveyard".
    if (
        exile
        and "exile-cost" not in paying
        and paying.get("cost") not in ("Escape", "Evoke")
        and paying["op"] != "activate"
    ):
        return False
    pick = cast(JsonObject, answer["pick"])
    if purpose == "cost-choice":
        # Which alternative of "blight 2 or pay {1}" the cast pays, by index.
        if pick["pick"] != "Number":
            raise Unsupported("a choice of costs answered with other than a number")
        paying["cost-choice"] = pick["n"]
        return True
    if purpose == "exile-cost" and "escape-permanent" in paying:
        # "Exile a land you control", beside the other cards from the graveyard.
        key = "escape-permanent"
    elif exile:
        key = "exile-cost"
    elif purpose == "sacrifice":
        key = "sacrifice-cost"
    elif purpose == "blight":
        key = "blight-cost"
    elif purpose == "discard":
        key = "discard-cost"
    elif purpose == "choose":
        key = "unattach-cost" if "unattach-cost" in paying else "choose-cost"
    else:
        key = str(purpose)
    picks = cast(list[JsonObject], paying.setdefault(key, []))
    if purpose in (*TAPPED_AS_COST, "tap-chosen"):
        # The trace's taps include the creatures tapped as a cost, and one with a mana
        # ability is not to be tapped for mana first.
        tapped = cast(list[object], paying.get("taps", []))
        if pick.get("card") in tapped:
            tapped.remove(pick.get("card"))
    if pick["pick"] == "Card":
        picks.append(pick)
    elif (
        purpose not in ("delve", "crew", "saddle", "exile-cost", "tap-chosen")
        or pick["pick"] != "Done"
    ):
        raise Unsupported(f"a {purpose} payment with a pick other than a card")
    return True


def refuse_payment_choice(
    actions: Sequence[JsonObject], trace: Sequence[JsonObject], index: int
) -> None:
    """Refuses a chosen payment that the taps the trace records don't say in full."""
    action, position = actions[index], trace[index] if index < len(trace) else {}
    plan = action.get("kind") == "PaymentPlan"
    if not plan and position.get("purpose") != "phyrexian-cost":
        return
    if plan and position.get("mana"):
        # Mana made before the plan, as by sacrificing an artifact to Krark-Clan Ironworks.
        raise Unsupported("a payment plan after mana made while paying")
    if plan and turns_face_up(actions, index):
        raise Unsupported("a choice between two costs of turning a card face up")
    paying = cast(list[JsonObject], position.get("stack", []))[-1:]
    after = trace[index + 1 : index + 2]
    if (
        paying
        and paying[0].get("spell")
        and after
        and paying[0] not in cast(list[JsonObject], after[0].get("stack", []))
    ):
        raise Unsupported("a spell that resolved with the answer that paid for it")


def refuse_unexported_pick(
    paying: JsonObject | None, answer: JsonObject, purpose: object
) -> None:
    """Do not let Forge choose a card that an escape payment failed to export, or decide for
    itself how many Phyrexian mana symbols to pay with life."""
    # An assertion about the open question answers nothing.
    pick = cast(JsonObject, answer.get("pick", {"n": 0}))
    if purpose == "phyrexian-cost" and pick.get("n") != 0:
        raise Unsupported(
            "a choice of how many Phyrexian mana symbols to pay with life"
        )
    if (
        paying is not None
        and paying.get("cost") == "Escape"
        and answer.get("action") == "Answer"
        and answer.get("kind") in ("ChooseObject", "ChooseUpTo")
        and cast(JsonObject, answer.get("pick", {})).get("pick") == "Card"
        and purpose not in ("convoke", "improvise")
    ):
        raise Unsupported(f"an unexported escape payment choice ({purpose})")


def mixed_mana(
    actions: Sequence[JsonObject], trace: Sequence[JsonObject], index: int
) -> bool:
    """Whether the payment for the cast or activation at `actions[index]` made mana of more
    than one color, so that which of it Forge's AI spends, and which is left over, is its choice.
    """
    at = payment_position(actions, trace, index)
    made = [] if at is None else cast(list[JsonObject], trace[at].get("mana", []))
    return len({m["color"] for m in made}) > 1


def floating_mana(
    actions: Sequence[JsonObject], trace: Sequence[JsonObject], index: int
) -> bool:
    """Whether mana made earlier in the step is still floating when the cast or activation at
    `actions[index]` is paid, in a color its payment does not make: the pool empties only as
    a step ends (CR 106.4), and Forge's AI may spend that mana instead of what the payment
    made, which leaves a different pool from Vellum's.
    """
    at = payment_position(actions, trace, index)
    if at is None:
        return False
    here = (trace[at].get("turn"), trace[at].get("step"))
    made = {m["color"] for m in cast(list[JsonObject], trace[at].get("mana", []))}
    return any(
        m["color"] not in made
        for earlier in trace[:at]
        if (earlier.get("turn"), earlier.get("step")) == here
        for m in cast(list[JsonObject], earlier.get("mana", []))
    )


def sick_setup(setup: JsonObject) -> list[JsonObject]:
    """Battlefield permanents marked summoning-sick in `setup` (CR 302.6)."""
    return [
        {"player": seat, "card": permanent["card"]}
        for seat, player in enumerate(cast(list[JsonObject], setup["players"]))
        for permanent in cast(list[JsonObject], player["battlefield"])
        if permanent.get("sick")
    ]

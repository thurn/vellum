"""Where Forge has to stand, in turn, phase and stack, for a step of a Forge scenario.

Vellum gives no priority to a player who could only pass, and it counts mana that Forge's
`ComputerUtilCost.canPayCost` does not, such as a filter land's. The two therefore stop at
different priorities unless the script says where Vellum stood.
"""

from __future__ import annotations

from collections.abc import Mapping, Sequence
from typing import cast

from .card_facts import Cards, Unsupported, payment_position
from .forge_payment import resolved_in_cast
from .forge_sources import payment
from .payment_trace import paying_position

JsonObject = dict[str, object]

# Vellum's TurnStep variants as Forge's PhaseType names.
PHASES: Mapping[str, str] = {
    "Untap": "UNTAP",
    "Upkeep": "UPKEEP",
    "Draw": "DRAW",
    "PrecombatMain": "MAIN1",
    "BeginningOfCombat": "COMBAT_BEGIN",
    "DeclareAttackers": "COMBAT_DECLARE_ATTACKERS",
    "DeclareBlockers": "COMBAT_DECLARE_BLOCKERS",
    "FirstStrikeDamage": "COMBAT_FIRST_STRIKE_DAMAGE",
    "CombatDamage": "COMBAT_DAMAGE",
    "EndOfCombat": "COMBAT_END",
    "PostcombatMain": "MAIN2",
    "End": "END_OF_TURN",
    "Cleanup": "CLEANUP",
}


def declined_empty_wish(
    cards: Cards,
    setup: JsonObject,
    action: JsonObject,
    position: JsonObject,
    purpose: object,
) -> bool:
    """Whether Vellum declined a wish whose player started with no sideboard."""
    if (
        purpose != "may"
        or action.get("action") != "Answer"
        or action.get("pick") != {"pick": "No"}
    ):
        return False
    stack = cast(list[JsonObject], position.get("stack", []))
    if not stack:
        return False
    seat = cast(int, action["player"])
    players = cast(list[JsonObject], setup["players"])
    wish = cards.instruction(cast(str, stack[-1]["name"]), "Wish")
    return bool(wish and wish.get("may") and not players[seat].get("sideboard"))


def leftover_mana(
    actions: Sequence[JsonObject], trace: Sequence[JsonObject], index: int
) -> list[int]:
    """The unused colors after a payment plan that made several colors (CR 106.4).

    The taps alone do not tell Forge which of those colors paid the generic cost.
    Older traces with no pool balance still replay their taps.
    """
    at = payment_position(actions, trace, index)
    if at is None or at <= index + 1 or actions[at - 1].get("kind") != "PaymentPlan":
        return []
    made = cast(list[JsonObject], trace[at].get("mana", []))
    if len({m["color"] for m in made}) < 2 or any(m.get("restricted") for m in made):
        return []
    seat = cast(int, actions[index]["player"])
    # With a preexisting balance the trace cannot identify the individual units,
    # such as restricted mana that shares a color with this payment's mana.
    if seat in dict(cast(list[tuple[int, list[int]]], trace[index].get("pools", []))):
        return []
    pools = dict(cast(list[tuple[int, list[int]]], trace[at].get("pools", [])))
    return pools.get(seat, [])


def advance_step(position: JsonObject) -> JsonObject:
    return {
        "op": "advance",
        "turn": position["turn"],
        "phase": PHASES[cast(str, position["step"])],
    }


def stack_size(position: JsonObject) -> int:
    return len(cast(list[JsonObject], position.get("stack", [])))


def advance_to_snapshot(
    actions: Sequence[JsonObject],
    trace: Sequence[JsonObject],
    snapshot: int | None,
) -> tuple[int, JsonObject] | None:
    """The index of the first assertion at the final priority, and the step that takes Forge
    to it: that turn and phase, a stack no larger than Vellum's, and the player Vellum asked.
    """
    if snapshot is None or snapshot >= len(trace):
        return None
    position = trace[snapshot]
    if position["kind"] != "Priority":
        return advance_to_unfinished_search(actions, position, snapshot)
    at = snapshot
    for i in reversed(range(snapshot)):
        if actions[i]["action"] != "Assert":
            break
        # Explicit assertions at this priority must wait for the same phase and
        # stack as the generated snapshot. Choices earlier in the trace stay put.
        if i + 1 == at and trace[i].get("kind") == "Priority":
            at = i
    step = advance_step(position) | {"stack": stack_size(position)}
    if "decider" in position:
        step["decider"] = position["decider"]
    return at, step


def advance_to_unfinished_search(
    actions: Sequence[JsonObject], position: JsonObject, snapshot: int
) -> tuple[int, JsonObject] | None:
    """The same for a scenario that ends in the search of an ability it activated, which
    Vellum began to resolve with no priority in between. Forge gives priority with the ability
    still on the stack, where the explicit assertions of its cost hold. With no choice left to
    script, it would pass that priority and check them turns later."""
    first = snapshot
    while first > 0 and actions[first - 1]["action"] == "Assert":
        first -= 1
    paid = first - 1
    while paid > 0 and actions[paid]["action"] == "Answer":
        paid -= 1
    if (
        position.get("purpose") != "search"
        or stack_size(position) == 0
        or "decider" not in position
        or first == snapshot
        or paid < 0
        or actions[paid]["action"] != "Activate"
    ):
        return None
    step = advance_step(position) | {"stack": stack_size(position)}
    return first, step | {"decider": position["decider"]}


def place(step: JsonObject, position: JsonObject) -> None:
    """Record where Forge should take the step."""
    if step.get("purpose") in ("discard", "one-of", "move") and "turn" in position:
        step.update(turn=position["turn"], phase=PHASES[cast(str, position["step"])])
    if position.get("kind") != "Priority":
        return
    op = step["op"]
    if op in ("cast", "activate", "play_land"):
        # Forge's affordability check can miss how the action is paid for, so give the
        # recorded payment a chance at the priority where the action was taken.
        if "turn" in position:
            step["turn"] = position["turn"]
            step["phase"] = PHASES[cast(str, position["step"])]
        if stack_size(position) == 0:
            # Vellum resolved any trigger of the action before without asking anyone.
            step["empty_stack"] = True
    elif op == "resolve" and position.get("decider") != position.get("active"):
        # Another player held priority, for a choice that Forge may not see.
        step["decider"] = position["decider"]
    elif op == "answer" and position.get("step") in (
        "FirstStrikeDamage",
        "CombatDamage",
    ):
        # Forge gives no priority in a combat damage step in which no damage is dealt.
        step["phase"] = PHASES[cast(str, position["step"])]


def last_setup_choice(steps: Sequence[JsonObject], opening: JsonObject) -> int | None:
    """The index of the last choice the script opens with for a trigger of the setup itself,
    as when a creature with toughness 0 dies in the first check of state-based actions. Forge
    can miss such a trigger as it loads the position, and then never asks."""
    if stack_size(opening) == 0 and opening.get("purpose") != "trigger-order":
        return None
    leading = 0
    while (
        leading < len(steps)
        and steps[leading]["op"] == "answer"
        and steps[leading].get("kind") != "Priority"
    ):
        leading += 1
    return leading - 1 if leading else None


def payment_doubt(
    action: JsonObject,
    actions: Sequence[JsonObject],
    trace: Sequence[JsonObject],
    index: int,
    tapped: Sequence[str | JsonObject],
) -> str | None:
    """Why Forge may be unable to pay for the legal cast or activation at `actions[index]`: a
    source that paid for it is not among `tapped`, the sources the step replays, or a
    permanent sacrificed to pay for it was its own target. None when neither is so.
    """
    at = payment_position(actions, trace, index)
    if at is None:
        return None
    named = payment(action, actions, trace, index)
    # A waterbend payment's taps are all replayed, so its trace positions are joined into one.
    waterbend = paying_position(actions, trace, index)
    assert waterbend is not None
    while (
        actions[at].get("kind") == "ManaPayment"
        and trace[at].get("purpose") != "waterbend"
        and at + 1 < len(trace)
    ):
        # `payment_position` stops at a convoke or improvise question, so the step replays
        # none of the taps that follow it.
        at += 1
        named = list(enumerate(cast(list[str], trace[at].get("taps", []))))
    position = waterbend[1] if trace[at].get("purpose") == "waterbend" else trace[at]
    choices = [
        (str(answer.get("purpose")), cast(JsonObject, answer["pick"]).get("card"))
        for i in range(index, at + 1)
        for answer in [
            *cast(list[JsonObject], trace[i].get("forced", [])),
            *(
                [{**actions[i], "purpose": trace[i].get("purpose")}]
                if index < i < at and "pick" in actions[i]
                else []
            ),
        ]
    ]
    targets = {card for purpose, card in choices if purpose == "target"}
    sacrificed = {card for purpose, card in choices if purpose == "sacrifice"}
    burned = {
        t["card"] for t in tapped if not isinstance(t, str) and t.get("sacrifice")
    }
    if lost := sorted(str(card) for card in burned & targets):
        # The harness makes the mana before Forge asks for targets (CR 601.2c asks first).
        raise Unsupported(f"mana from sacrificing the target {', '.join(lost)}")
    if lost := sorted(str(card) for card in sacrificed & targets if card):
        return f"a cost that sacrifices the target {', '.join(lost)}"
    scripted = {t if isinstance(t, str) else t["card"] for t in tapped}
    substitutes = {
        card for purpose, card in choices if purpose in ("convoke", "improvise")
    }
    paid = {m["source"] for m in cast(list[JsonObject], position.get("mana", []))} | {
        name for _, name in named
    }
    missing = sorted(str(name) for name in paid - scripted - substitutes)
    return f"a payment with {', '.join(missing)}" if missing else None


def split_optional_choice(
    steps: list[JsonObject], answer: JsonObject, position: JsonObject
) -> None:
    """Forge asks whether to act before asking which instruction to follow."""
    offer = cast(JsonObject, position.get("offer", {}))
    if not offer.get("optional"):
        return
    decline = cast(JsonObject, answer["pick"])["pick"] == "Done"
    question: JsonObject = {
        **answer,
        "kind": "YesNo",
        "purpose": "may",
        "pick": {"pick": "No" if decline else "Yes"},
    }
    if decline:
        answer.update(question)
    else:
        steps.append(question)


def resolve_cast_before(
    steps: list[JsonObject],
    converted: JsonObject,
    actions: Sequence[JsonObject],
    trace: Sequence[JsonObject],
    index: int,
) -> None:
    """Resolve a spell that resolved as it was cast in Vellum before a scripted Resolve or Assert."""
    if index <= 0 or not resolved_in_cast(actions, trace, index):
        return
    remaining = len(cast(list[JsonObject], trace[index].get("stack", [])))
    if converted["op"] == "assert":
        # A cast or its last target may already have emitted the resolution.
        # Forge asks for an "unless" payment while resolving the spell, so by
        # the time it checks the assertion that spell has also left the stack.
        if steps and steps[-1]["op"] in ("advance", "resolve"):
            return
        if trace[index - 1].get("purpose") == "unless-pays":
            return
        resolution: JsonObject = {"op": "resolve", "stack": remaining + 1}
        if any(
            pick.get("kind") == "TriggerOrder"
            for pick in cast(list[JsonObject], trace[index].get("forced", []))
        ):
            # CR 117.5 puts triggers on the stack before priority. Vellum also
            # passed on these triggers before it checked the assertion.
            resolution["remaining_stack"] = remaining
        steps.append(resolution)
        before = trace[index - 1]
        after = trace[index]
        if (
            "turn" in after
            and "step" in after
            and (before.get("turn"), before.get("step"))
            != (after["turn"], after["step"])
        ):
            # Vellum passed through later steps after resolving the spell before checking
            # this assertion, so advance Forge to that same turn and phase first.
            steps.append(advance_step(after))
    elif (
        converted["op"] == "resolve"
        and index + 1 < len(trace)
        and trace[index + 1].get("kind") == "Priority"
    ):
        # The spell cast just before, perhaps with targets answered as it was cast, resolved
        # as it was cast in Vellum, and Forge's stack still holds it: the harness resolves it
        # first, down to the stack Vellum had as the Resolve began. Only where the Resolve
        # ends at a priority: one that stops at a choice while an ability resolves leaves the
        # rest of the stack to later steps.
        converted["stack"] = remaining

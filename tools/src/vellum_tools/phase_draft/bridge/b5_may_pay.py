"""Readers for "you may pay [cost]. If you do", "When you do" and "If you don't":
`Effect::MayPay` of any cost the engine offers as an effect resolves, and `Effect::Unless`.

Phase writes the payment as a `PayCost` effect whose `sub_ability` carries what the
payment allows, under the condition `IfYouDo`, `WhenYouDo` or `IfYouDont`. A fold in
`FOLDS` reads that chain when it begins an ability. Phase gives the "may" twice on a
trigger, as the trigger's `optional` and as its `execute`'s, where Vellum's `MayPay` is
the only "may": a reader in `TRIGGER_LISTS` takes both flags off a trigger whose ability
begins with a `PayCost` and reads the rest as any trigger.

Phase never says who pays, so only the ability's controller is read as the payer, and
the ability's Oracle text must say "you may pay [cost]. If you do", "you may pay [cost].
When you do" or "unless you pay [cost]" with the cost read. Anything else is rejected,
including a payment by another player such as Chain Lightning's, whose copy belongs to
the payer.
"""

from __future__ import annotations

import copy
import re
from typing import cast

from ..chains import without_repeats
from ..build import Ability, Build
from ..compose import ability
from ..costs import mana_cost
from ..node import Json, Node, Unsupported, number
from ..registry import EFFECTS, FOLDS, TRIGGER_LISTS
from ..triggers import abilities
from . import b13_twin_events

MANA_TEXT: re.Pattern[str] = re.compile(r'\Amana\("(.*)"\)\Z')


def paid(value: object, build: Build) -> tuple[str, str, str]:
    """The constructor, the cost expression and the Oracle words of a `PayCost.cost`:
    `("may_pay", 'mana("{4}")', "pay {4}")` or `("may_pay_cost", "Cost::of(..)", "pay 2 life")`.
    """
    node = Node(value, "PayCost.cost")
    kind = node.take("type")
    if kind == "Mana":
        expression = mana_cost(node.take("cost"))
        node.finish()
        words = MANA_TEXT.match(expression)
        if words is None:
            raise Unsupported("PayCost.cost: no mana to pay", "PayCost.cost.cost")
        return "may_pay", expression, f"pay {words.group(1)}"
    if kind == "TapCreatures":
        from .b14_costs import may_tap

        expression, words = may_tap(node, build)
        return "may_pay_cost", expression, words
    if kind in ("Life", "PayLife", "Energy", "PayEnergy"):
        amount = Node(node.take("amount"), "PayCost.cost.amount")
        tag = amount.take("type")
        if tag != "Fixed":
            raise Unsupported(
                f"PayCost.cost.amount: unsupported {tag!r}",
                f"PayCost.cost.amount:{tag}",
            )
        n = number(amount.take("value"))
        amount.finish()
        node.finish()
        if not 0 < n < 256:
            raise Unsupported(
                "PayCost.cost.amount: out of range", "PayCost.cost.amount"
            )
        if kind in ("Life", "PayLife"):
            part, words = f"CostPart::Life({n})", f"{n} life"
        else:
            from .b14_energy import may_pay_energy

            part, words = may_pay_energy(n)
        return "may_pay_cost", f"Cost::of(ManaCost::NONE, &[{part}])", f"pay {words}"
    raise Unsupported(f"PayCost.cost: unsupported {kind!r}", f"cost:{kind}")


def says(build: Build, sentence: str) -> None:
    """Rejects an ability whose Oracle text does not hold `sentence`, case aside for its
    first letter."""
    description = build.description
    if sentence not in description and sentence.capitalize() not in description:
        raise Unsupported(
            f"PayCost: the ability does not say {sentence!r}", "PayCost.wording"
        )


def body(link: Node, build: Build) -> str:
    """The effect of a whole sub-ability (its own sub-abilities included), read without its
    condition, which the fold has read."""
    raw = dict(link.fields)
    raw["condition"] = None
    drafted = ability(raw, build, parent=True)
    if len(drafted.effects) == 1:
        return drafted.effects[0]
    return f"sequence(&[{', '.join(drafted.effects)}])"


def copies_for_payer(chain: list[Node], build: Build) -> None:
    """Rejects a payment whose sub-ability copies the spell: the copy's controller is the
    payer, who may be another player (Chain Lightning)."""
    if "you may " in build.description.lower():
        return
    for first, then in zip(chain, chain[1:], strict=False):
        effect = first.fields.get("effect")
        following = then.fields.get("effect")
        if (
            isinstance(effect, dict)
            and cast(Json, effect).get("type") == "PayCost"
            and isinstance(following, dict)
            and cast(Json, following).get("type") == "CopySpell"
        ):
            raise Unsupported(
                "PayCost: a payment whose sub-ability copies the spell",
                "PayCost.sub_ability:CopySpell",
            )


def pay_cost(chain: list[Node], build: Build) -> str | None:
    """`sequence(&[may_pay(..), if_then(if_you_do(), &..)])`, its "When you do" form, or
    `unless(&.., Players::You, ..)`, for a chain that begins with a `PayCost`."""
    copies_for_payer(chain, build)
    head = chain[0]
    effect = head.fields.get("effect")
    if not isinstance(effect, dict) or cast(Json, effect).get("type") != "PayCost":
        return None
    payment = Node(effect, "PayCost")
    payment.take("type")
    constructor, cost, words = paid(payment.take("cost"), build)
    payment.finish()
    if head.fields.get("duration") is not None:
        raise Unsupported("PayCost: a payment with a duration", "PayCost.duration")
    if len(chain) < 2:
        raise Unsupported("PayCost: nothing follows the payment", "PayCost.sub_ability")
    then = chain[1]
    condition = then.fields.get("condition")
    kind = cast(Json, condition).get("type") if isinstance(condition, dict) else None
    if kind == "IfYouDo":
        says(build, f"you may {words}. If you do, ")
        then.fields["sub_ability"] = without_repeats(then.fields.get("sub_ability"))
        return (
            f"sequence(&[{constructor}(you(), {cost}), "
            f"if_then(if_you_do(), &{body(then, build)})])"
        )
    if kind == "WhenYouDo":
        says(build, f"you may {words}. When you do, ")
        # The reflexive ability chooses its own targets after the payment (CR 603.12).
        outer = build.targets
        build.targets = []
        try:
            reflexive_effect = body(then, build)
            targets = tuple(build.targets)
        finally:
            build.targets = outer
        index = build.next_index() + 1
        build.following.append(
            Ability(
                "Ability::triggered(&Trigger::REFLEXIVE)",
                (reflexive_effect,),
                targets,
            ).expression()
        )
        return (
            f"sequence(&[{constructor}(you(), {cost}), "
            f"reflexive(Condition::Did, {index})])"
        )
    not_done = cast(Json, condition).get("condition") if kind == "Not" else None
    if not_done == {"type": "IfYouDo"}:
        says(build, f"you may {words}. If you don't, ")
        return (
            f"sequence(&[{constructor}(you(), {cost}), "
            f"if_then(Condition::Not(&Condition::Did), &{body(then, build)})])"
        )
    if kind == "IfYouDont":
        says(build, f"unless you {words}")
        unless_cost = f"Cost::mana({cost})" if constructor == "may_pay" else cost
        return f"unless(&{body(then, build)}, Players::You, {unless_cost})"
    raise Unsupported(
        f"PayCost: unsupported sub-ability condition {kind!r}",
        (
            f"PayCost.sub_ability.condition:{kind}"
            if kind
            else "PayCost.sub_ability.condition"
        ),
    )


def alone(node: Node, build: Build) -> str:
    """A `PayCost` that does not begin an ability, whose sub-ability no fold has read."""
    raise Unsupported(
        "PayCost: a payment only begins an ability", "PayCost.sub_ability"
    )


def payment_triggers(
    nodes: list[Node], build: Build
) -> tuple[set[int], list[Ability]] | None:
    """The first trigger whose ability begins with a `PayCost` that Phase marks optional
    twice, read with both flags taken off: the payment is the "may"."""
    # Two such triggers that one sentence names are read together.
    if b13_twin_events.joins_payments(nodes, build):
        return None
    for index, node in enumerate(nodes):
        execute = node.fields.get("execute")
        if not isinstance(execute, dict):
            continue
        effect = cast(Json, execute).get("effect")
        if not isinstance(effect, dict) or cast(Json, effect).get("type") != "PayCost":
            continue
        offered = cast(Json, execute).get("optional") is True
        # A payment to copy the spell is the "may" though the trigger has no flag.
        following = cast(Json, execute).get("sub_ability")
        then = (
            cast(Json, following).get("effect") if isinstance(following, dict) else None
        )
        if node.fields.get("optional") is not True and (
            not isinstance(then, dict) or cast(Json, then).get("type") != "CopySpell"
        ):
            continue
        if node.fields.get("optional") is not True and not offered:
            continue
        if not offered:
            raise Unsupported(
                "PayCost: an optional trigger whose payment is not optional",
                "trigger.optional",
            )
        raw = copy.deepcopy(node.fields)
        raw["optional"] = False
        cast(Json, raw["execute"])["optional"] = False
        return {index}, abilities(raw, build)
    return None


FOLDS.add(pay_cost)
EFFECTS.register("PayCost", alone)
TRIGGER_LISTS.add(payment_triggers)

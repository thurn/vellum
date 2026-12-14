"""Collect evidence (CR 701.59) and strive: `Cost::collect_evidence(n)`, the "you may
collect evidence N" form of `Effect::MayPay`, `CastingOption::Evidence(n)` and
`SpellCost::PerExtraTarget`.

Collect evidence:
- A cost part `{type: CollectEvidence, amount: n}` is `CostPart::collect_evidence(n)`.
- An ability that begins with the effect `{type: CollectEvidence, amount: n}` is the
  `may_pay_cost` form, read only where the Oracle text says "you may collect evidence N.
  If you do, " or "... When you do, ", and its `sub_ability` reads as `b5_may_pay` reads
  a payment's. Phase gives the "may" twice on a trigger, as `b5_may_pay` says of a
  `PayCost`, and a reader here takes both flags off. A `CollectEvidence` effect anywhere
  else is rejected: Lamplight Phoenix's "exile it and collect evidence 4" pays two costs
  together, and Conspiracy Unraveler's "collect evidence 10 rather than pay the mana cost"
  is an alternative cost Phase writes as a spell ability with no text.
- The card field `additional_cost: {type: Optional, data: {type: CollectEvidence, amount:
  n}}` is `CastingOption::Evidence(n)`, and the condition `AdditionalCostPaid` of such a
  face ("if evidence was collected") is `Condition::Paid(CastingKind::Evidence)`.

Strive: Phase gives the increase twice, as the card field `strive_cost` and as a
`RaiseCost` static ability counting targets. The static is read where its text is exactly
"Strive — This spell costs {cost} more to cast for each target beyond the first." with the
card field's cost, and the card field adds nothing of its own.
"""

from __future__ import annotations

import copy
from typing import cast

from ..build import Ability, Build
from ..costs import mana_cost
from ..node import Json, Node, Unsupported, number
from ..registry import CARD_FIELDS, CONDITIONS, COSTS, EFFECTS, FOLDS, STATIC_MODES
from ..registry import TRIGGER_LISTS, Reader
from ..triggers import abilities
from .b5_may_pay import body, says

EVIDENCE = "CollectEvidence"
CAST_WITH_EVIDENCE = "CastingOption::Evidence("


def evidence_amount(node: Node) -> int:
    """The N of a `CollectEvidence` node, whose `type` has been taken."""
    n = number(node.take("amount"), 1)
    node.finish()
    return n


def cost(node: Node, build: Build) -> tuple[str, list[str]]:
    """ "Collect evidence N" in an activation cost."""
    return "ManaCost::NONE", [f"CostPart::collect_evidence({evidence_amount(node)})"]


def collects(value: object) -> bool:
    return isinstance(value, dict) and cast(Json, value).get("type") == EVIDENCE


def may_collect(chain: list[Node], build: Build) -> str | None:
    """`sequence(&[may_pay_cost(you(), Cost::collect_evidence(n)), ..])` with "If you do"
    or "When you do", for a chain that begins with a `CollectEvidence` effect."""
    head = chain[0]
    effect = head.fields.get("effect")
    if not collects(effect):
        return None
    payment = Node(effect, EVIDENCE)
    payment.take("type")
    n = evidence_amount(payment)
    if head.fields.get("duration") is not None:
        raise Unsupported(
            f"{EVIDENCE}: a payment with a duration", f"{EVIDENCE}.duration"
        )
    if len(chain) < 2:
        raise Unsupported(
            f"{EVIDENCE}: nothing follows the payment", f"{EVIDENCE}.sub_ability"
        )
    then = chain[1]
    condition = then.fields.get("condition")
    kind = cast(Json, condition).get("type") if isinstance(condition, dict) else None
    paid = f"may_pay_cost(you(), Cost::collect_evidence({n}))"
    if kind == "IfYouDo":
        says(build, f"you may collect evidence {n}. If you do, ")
        return f"sequence(&[{paid}, if_then(if_you_do(), &{body(then, build)})])"
    if kind == "WhenYouDo":
        says(build, f"you may collect evidence {n}. When you do, ")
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
                "Ability::triggered(&Trigger::REFLEXIVE)", (reflexive_effect,), targets
            ).expression()
        )
        return f"sequence(&[{paid}, reflexive(Condition::Did, {index})])"
    raise Unsupported(
        f"{EVIDENCE}: unsupported sub-ability condition {kind!r}",
        (
            f"{EVIDENCE}.sub_ability.condition:{kind}"
            if kind
            else f"{EVIDENCE}.sub_ability"
        ),
    )


def alone(node: Node, build: Build) -> str:
    """A `CollectEvidence` that does not begin an ability: paid with another cost, or an
    alternative cost written as a spell ability."""
    raise Unsupported(
        f"{EVIDENCE}: collecting evidence only begins an ability", f"effect:{EVIDENCE}"
    )


def evidence_triggers(
    nodes: list[Node], build: Build
) -> tuple[set[int], list[Ability]] | None:
    """The first trigger whose ability begins with a `CollectEvidence` that Phase marks
    optional twice, read with both flags taken off: the payment is the "may"."""
    for index, node in enumerate(nodes):
        execute = node.fields.get("execute")
        if not isinstance(execute, dict) or not collects(
            cast(Json, execute).get("effect")
        ):
            continue
        if node.fields.get("optional") is not True:
            continue
        if cast(Json, execute).get("optional") is not True:
            raise Unsupported(
                f"{EVIDENCE}: an optional trigger whose payment is not optional",
                "trigger.optional",
            )
        raw = copy.deepcopy(node.fields)
        raw["optional"] = False
        cast(Json, raw["execute"])["optional"] = False
        return {index}, abilities(raw, build)
    return None


def additional_cost(value: object, build: Build) -> list[tuple[str, Ability]]:
    """ "As an additional cost to cast this spell, you may collect evidence N."""
    node = Node(value, "card.additional_cost")
    node.expect("type", "Optional", required=True)
    data = Node(node.take("data"), "card.additional_cost.data")
    node.finish()
    data.expect("type", EVIDENCE, required=True)
    n = evidence_amount(data)
    line = f"As an additional cost to cast this spell, you may collect evidence {n}."
    # The line may still carry its reminder text.
    if not any(o == line or o.startswith(f"{line} (") for o in build.oracle_lines):
        raise Unsupported(
            "additional_cost: no Oracle line for collecting evidence",
            "card:additional_cost",
        )
    build.casting.append(f"{CAST_WITH_EVIDENCE}{n})")
    return []


# The kicker's reader, which `b1_cost_slots` registered first.
KICKED: Reader = CONDITIONS.reader("AdditionalCostPaid")


def additional_cost_paid(node: Node, build: Build) -> str:
    """ "If evidence was collected" on a face with `CastingOption::Evidence`, and the
    kicker's condition otherwise."""
    if any(option.startswith(CAST_WITH_EVIDENCE) for option in build.casting):
        if not any("If evidence was collected" in line for line in build.oracle_lines):
            raise Unsupported(
                "condition: an additional cost paid, not said as evidence collected",
                "condition:AdditionalCostPaid",
            )
        return "Condition::Paid(CastingKind::Evidence)"
    return KICKED(node, build)


def strive_cost(value: object, build: Build) -> list[tuple[str, Ability]]:
    """Phase's copy of the strive increase that the `RaiseCost` static reads: checked to
    be a mana cost, and read there."""
    mana_cost(value)
    return []


def strive(node: Node, build: Build) -> Ability:
    """ "Strive — This spell costs {cost} more to cast for each target beyond the first." """
    mode = Node(cast(Json, node.take("mode")).get("RaiseCost"), "static.RaiseCost")
    increase = mana_cost(mode.take("amount"))
    mode.expect("spell_filter", None)
    mode.expect(
        "dynamic_count",
        {
            "type": "ObjectCount",
            "filter": {
                "type": "Typed",
                "type_filters": [],
                "controller": None,
                "properties": [],
            },
        },
        required=True,
    )
    mode.finish()
    node.expect(
        "affected",
        {
            "type": "Typed",
            "type_filters": ["Card"],
            "controller": None,
            "properties": [],
        },
        required=True,
    )
    node.expect("modifications", [])
    for key in ("affected_zone", "effect_zone"):
        node.expect(key, None)
    node.expect("active_zones", [])
    node.expect("characteristic_defining", False)
    symbols = increase.removeprefix('mana("').removesuffix('")')
    if build.description != (
        f"Strive — This spell costs {symbols} more to cast for each target beyond the "
        "first."
    ):
        raise Unsupported("RaiseCost: only strive's increase", "static:RaiseCost")
    return Ability(
        "Ability::rule_change(&RuleChange::spell_costs(Players::You, Filter::Any, "
        f"SpellCost::PerExtraTarget(&{increase}))).on_the_stack().strive()"
    )


COSTS.register(EVIDENCE, cost)
EFFECTS.register(EVIDENCE, alone)
FOLDS.add(may_collect)
TRIGGER_LISTS.add(evidence_triggers)
CARD_FIELDS.register("additional_cost", additional_cost)
CARD_FIELDS.register("strive_cost", strive_cost)
CONDITIONS.readers["AdditionalCostPaid"] = additional_cost_paid
STATIC_MODES.register("RaiseCost", strive)

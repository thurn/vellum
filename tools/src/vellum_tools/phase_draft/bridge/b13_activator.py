"""Who may activate an ability, what it costs less, and costs that Phase writes as effects.

`cost_reduction` is "This ability costs {1} less to activate for each ...", which is
`Ability::costs_less_by`, or "... costs {N} less to activate if ...", whose amount is N
under the condition and 0 otherwise. Power-up's own reduction is said by `.power_up()`
(`b13_zone`). A cost increase has no vocabulary.

`activator_filter` `All` is "Any player may activate this ability.", which no `Ability` or
`RuleChange` says, so it stays unsupported.

`cost:EffectCost` is a cost that Phase writes as an effect. The engine pays counters only
onto a chosen permanent, and prints "a -1/-1 counter on a creature you control" as blight,
so no shape of it can be said; each is named after its effect.
"""

from __future__ import annotations

from typing import cast

from ..amounts import amount, condition
from ..build import Build, Link
from ..node import Json, Node, Unsupported, number, tag
from ..registry import ABILITY_FIELDS, COSTS, OnAbility
from .b13_zone import POWER_UP_REDUCTION, activated_link


def reduction(value: object, build: Build, link: Link) -> OnAbility | None:
    ability = activated_link("cost_reduction", link)
    if ability.get("ability_tag") == {"type": "PowerUp"}:
        if value != POWER_UP_REDUCTION:
            raise Unsupported(
                "ability.cost_reduction: not power-up's reduction",
                "ability.cost_reduction@PowerUp",
            )
        return None
    if link.effect == "Mana":
        raise Unsupported(
            "ability.cost_reduction: a mana ability", "ability.cost_reduction@Mana"
        )
    node = Node(value, "ability.cost_reduction")
    mode = node.take("mode")
    if mode is not None:
        raise Unsupported(
            f"ability.cost_reduction.mode: unsupported {mode!r}",
            f"ability.cost_reduction.mode:{mode}",
        )
    each = number(node.take("amount_per"), 1, 255)
    counted = node.take("count")
    needed = node.take("condition")
    node.finish()
    if needed is not None:
        if counted != {"type": "Fixed", "value": 1}:
            raise Unsupported(
                "ability.cost_reduction.count: a count under a condition",
                "ability.cost_reduction.count@condition",
            )
        reduced = (
            f"Amount::If {{ condition: &{condition(needed, build)}, "
            f"then: &Amount::Fixed({each}), otherwise: &Amount::Fixed(0) }}"
        )
    else:
        if each != 1 or tag(counted) != "Ref":
            raise Unsupported(
                "ability.cost_reduction: expected {1} for each counted thing",
                "ability.cost_reduction.amount_per",
            )
        reduced = amount(counted, build)
    return OnAbility(suffix=f".costs_less_by(&{reduced})")


def effect_cost(node: Node, build: Build) -> tuple[str, list[str]]:
    effect = cast(Json, node.take("effect"))
    kind = f"cost:EffectCost.{tag(effect)}"
    if tag(effect) == "PutCounter":
        kind += f"@{tag(effect.get('target'))}"
    raise Unsupported(f"{kind}: no cost part says this effect", kind)


ABILITY_FIELDS.register("cost_reduction", reduction)
COSTS.register("EffectCost", effect_cost)


def activator(value: object, build: Build, link: Link) -> None:
    raise Unsupported(
        f"ability.activator_filter: unsupported {tag(value)}",
        f"ability.activator_filter:{tag(value)}",
    )


ABILITY_FIELDS.register("activator_filter", activator)

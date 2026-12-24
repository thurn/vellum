"""Activated mana abilities: the branch of `compose.ability` whose effect is `Mana`. What
mana one adds is read by `compose_mana` through `registry.PRODUCED`."""

from __future__ import annotations

from .build import Build
from .costs import restrictions
from .node import Node, Unsupported, items, node_kind, tag
from .registry import PRODUCED


def refuse(present: dict[str, bool]) -> None:
    """Rejects a mana ability with a field of an ability that no builder of one takes."""
    for field, found in present.items():
        if found:
            raise Unsupported(
                f"ability.{field}: unsupported on a mana ability",
                f"ability.{field}@Mana",
            )


def mana_ability(
    body: Node, build: Build, payment: str, child: object, restricted: object
) -> str:
    """The mana ability with the cost `payment`, whose effect is the `Mana` node `body`.
    `child` is the instruction after it, and `restricted` its `activation_restrictions`.
    """
    body.expect("type", "Mana")
    produced = Node(body.take("produced"), "mana produced")
    kind = produced.take("type")
    if kind not in PRODUCED:
        raise Unsupported(
            f"mana produced.type: unsupported value {kind!r}",
            node_kind("mana_produced", kind),
        )
    mana = PRODUCED.reader(kind)(produced, build, payment)
    produced.finish()
    # Imported here because every bridge module is imported with the `bridge` package.
    from .bridge.b13_manarider import with_rider, with_spending_limit

    mana = with_rider(mana, child, build)
    mana = with_spending_limit(mana, body, build)
    body.finish()
    if restricted is None:
        return mana
    # `Ability::once_each_turn` is built for activated abilities only, and a mana ability is
    # a different `AbilityKind`, so its limit has no builder.
    if any(tag(r) == "OnlyOnceEachTurn" for r in items(restricted)):
        raise Unsupported(
            "mana ability: activation_restrictions OnlyOnceEachTurn",
            "restriction.OnlyOnceEachTurn@Mana",
        )
    return restrictions(restricted, mana, build)

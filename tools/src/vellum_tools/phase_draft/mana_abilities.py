"""Activated mana abilities: the branch of `compose.ability` whose effect is `Mana`. What
mana one adds is read by `compose_mana` through `registry.PRODUCED`."""

from __future__ import annotations

from .build import Build
from .costs import restrictions
from .node import Node, Unsupported, node_kind
from .registry import PRODUCED


def refuse(present: dict[str, bool]) -> None:
    """Rejects a mana ability with a field of an ability that no builder of one takes."""
    for field, found in present.items():
        if found:
            raise Unsupported(
                f"ability.{field}: unsupported on a mana ability",
                f"ability.{field}@Mana",
            )


def kind_of(produced: Node) -> object:
    kind = produced.take("type")
    if kind not in PRODUCED:
        raise Unsupported(
            f"mana produced.type: unsupported value {kind!r}",
            node_kind("mana_produced", kind),
        )
    return kind


def mana_ability(
    body: Node, build: Build, payment: str, child: object, restricted: object
) -> str:
    """The mana ability with the cost `payment`, whose effect is the `Mana` node `body`.
    `child` is the instruction after it, and `restricted` its `activation_restrictions`.
    """
    body.expect("type", "Mana")
    # Imported here because every bridge module is imported with the `bridge` package.
    from .bridge.b13_manarider import with_rider, with_spending_limit
    from .bridge.b15_counter_cost import with_additional

    produced = Node(body.take("produced"), "mana produced")
    additional = with_additional(produced.fields, child, build)
    if additional is not None:
        mana, child = f"Ability::mana_of({payment}, {additional})", None
    else:
        mana = PRODUCED.reader(kind_of(produced))(produced, build, payment)
        produced.finish()

    mana = with_rider(mana, child, build)
    mana = with_spending_limit(mana, body, build)
    body.finish()
    if restricted is None:
        return mana
    return restrictions(restricted, mana, build)

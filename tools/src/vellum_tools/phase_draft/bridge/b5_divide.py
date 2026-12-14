"""Readers for divided damage and distributed counters: `Amount::Divided` (`deal_divided`,
`deal_x_divided`, `distribute_counters`).

Phase marks a divided damage or counter ability with `ability.distribute`:
- `{"type": "Damage"}` on `DealDamage` with a fixed amount `n` maps to `deal_divided(n)`
  and a target spec with `.range(min, n)` (0 when the Oracle text says "any number of", or
  `multi_target.min` when given, otherwise 1).
- `{"type": "Damage"}` on `DealDamage` with `amount: Ref(Variable("X"))` and
  `multi_target: {"min": 1, "max": null}` maps to `deal_x_divided()` with
  `TargetSpec::up_to_x(...)`.
- `{"type": "Counters", "data": ...}` on `PutCounter` with a fixed count `n` maps to
  `distribute_counters(CounterKind::<kind>, n)` and a target spec with `.range(min, n)`.

`distribute:EvenSplitDamage` (Fireball's "divided evenly, rounded down"), any other
quantity, and a `distribute` with no target are rejected.
"""

from __future__ import annotations

from typing import cast

from ..build import Build
from ..node import Json, Node, Unsupported, fixed, items, node_kind
from ..registry import EFFECTS, Reader
from ..targets import target, typed_filters

COUNTER_KINDS: dict[str, str] = {
    "P1P1": "PlusOne",
    "M1M1": "MinusOne",
    "Loyalty": "Loyalty",
    "Energy": "Energy",
    "Poison": "Poison",
    "Shield": "Shield",
    "Stun": "Stun",
    "Oil": "Oil",
    "Lore": "Lore",
    "Time": "Time",
    "Verse": "Verse",
    "Finality": "Finality",
    "Fade": "Fade",
    "Age": "Age",
    "Storage": "Storage",
    "Spore": "Spore",
    "Slime": "Slime",
    "Brick": "Brick",
    "Feather": "Feather",
    "Quest": "Quest",
    "Flood": "Flood",
    "Divinity": "Divinity",
    "Depletion": "Depletion",
    "Eon": "Eon",
    "Fungus": "Fungus",
    "Ki": "Ki",
    "Level": "Level",
    "Luck": "Luck",
    "Net": "Net",
    "Omen": "Omen",
    "Page": "Page",
    "Pressure": "Pressure",
    "Soul": "Soul",
    "Study": "Study",
    "Tide": "Tide",
    "Treasure": "Treasure",
    "Velocity": "Velocity",
    "Void": "Void",
    "Wish": "Wish",
}


def read_distribute(value: object, expected: str) -> None:
    """Consumes `ability.distribute` and requires its `type` to equal `expected`."""
    node = Node(value, "ability.distribute")
    kind = node.take("type")
    if kind != expected:
        raise Unsupported(
            f"ability.distribute: unsupported {kind!r}", node_kind("distribute", kind)
        )
    if expected == "Counters":
        node.take("data")
    node.finish()


def read_multi_target(value: object) -> tuple[int, int | None] | None:
    """Consumes `ability.multi_target`, returning `(min, max)` or `None` when absent."""
    if value is None:
        return None
    node = Node(value, "ability.multi_target")
    minimum = node.take("min")
    maximum = node.take("max")
    node.finish()
    if minimum is not None and (type(minimum) is not int or minimum < 0):
        raise Unsupported("ability.multi_target.min: expected a nonnegative integer")
    if maximum is not None and (type(maximum) is not int or maximum < 1):
        raise Unsupported("ability.multi_target.max: expected a positive integer")
    return (0 if minimum is None else minimum, maximum)


def is_x(value: object) -> bool:
    """Whether `value` is Phase's `{"type": "Ref", "qty": {"type": "Variable", "name": "X"}}`."""
    if not isinstance(value, dict):
        return False
    raw = cast(Json, value)
    if raw.get("type") != "Ref" or set(raw) != {"type", "qty"}:
        return False
    qty = raw.get("qty")
    if not isinstance(qty, dict):
        return False
    q = cast(Json, qty)
    return (
        q.get("type") == "Variable"
        and q.get("name") == "X"
        and set(q) == {"type", "name"}
    )


def divided_target(value: object, build: Build, *, up_to_x: bool) -> str:
    """The base `TargetSpec` for a divided target (without `.range(...)` when fixed)."""
    if value is None:
        raise Unsupported(
            "effect.target: missing target for distribute", "distribute.target"
        )
    if isinstance(value, dict) and cast(Json, value).get("type") == "Or":
        node = Node(value, "target")
        node.take("type")
        alternatives: list[str] = []
        for branch in items(node.take("filters")):
            branch_node = Node(branch, "target.filters")
            branch_node.expect("type", "Typed", required=True)
            kind, filters = typed_filters(branch_node, build)
            branch_node.finish()
            if kind != "Permanent" or not filters:
                raise Unsupported(
                    "target.filters: expected permanent types", "target:Or"
                )
            part = (
                filters[0]
                if len(filters) == 1
                else f"Filter::All(&[{', '.join(filters)}])"
            )
            alternatives.append(part)
        node.finish()
        if not alternatives:
            raise Unsupported("target.filters: empty Or", "target:Or")
        joined = f"Filter::AnyOf(&[{', '.join(alternatives)}])"
        if up_to_x:
            return f"TargetSpec::up_to_x(TargetKind::Permanent, {joined})"
        return f"TargetSpec::permanent({joined})"
    subject = target(value, build)
    if not subject.spec:
        raise Unsupported(
            "effect.target: expected a targeted recipient", "distribute.target"
        )
    if not up_to_x:
        return subject.spec
    if subject.spec == "TargetSpec::any_target()":
        return "TargetSpec::up_to_x(TargetKind::PermanentOrPlayer, Filter::Any)"
    if subject.spec == "TargetSpec::creature()":
        return (
            "TargetSpec::up_to_x(TargetKind::Permanent, Filter::Types(Types::CREATURE))"
        )
    if subject.spec == "TargetSpec::player()":
        return "TargetSpec::up_to_x(TargetKind::Player, Filter::Any)"
    prefix = "TargetSpec::one("
    if subject.spec.startswith(prefix):
        return f"TargetSpec::up_to_x({subject.spec[len(prefix):]}"
    raise Unsupported(
        f"effect.target: unsupported X-divided target {subject.spec}",
        "distribute.target",
    )


def fixed_range(
    multi: tuple[int, int | None] | None, total: int, description: str
) -> tuple[int, int]:
    """The `(min, max)` target count for a fixed divided total."""
    if multi is None:
        return (1, total)
    minimum, maximum = multi
    if maximum is not None and maximum != total:
        raise Unsupported(
            f"ability.multi_target: max {maximum} does not match total {total}",
            "ability.multi_target",
        )
    if "any number of" in description.lower():
        return (0, total)
    if minimum > 1:
        raise Unsupported(
            f"ability.multi_target: min {minimum} exceeds 1", "ability.multi_target"
        )
    return (minimum, total)


def wrap_deal_damage(fallback: Reader) -> Reader:
    """Extends `EFFECTS["DealDamage"]` with `ability.distribute: Damage`."""

    def read(code: Node, build: Build) -> str:
        scope = build.scope
        if scope.distribute is None:
            return fallback(code, build)
        if scope.duration is not None or scope.all_players:
            raise Unsupported(
                "DealDamage: unsupported duration or player_scope with distribute",
                "distribute:Damage",
            )
        read_distribute(scope.distribute, "Damage")
        multi = read_multi_target(scope.multi_target)
        raw_amount = code.take("amount")
        raw_target = code.take("target")
        if is_x(raw_amount):
            if multi is None or multi[0] not in (0, 1) or multi[1] is not None:
                raise Unsupported(
                    "DealDamage: X-divided damage requires multi_target {min: 1, max: null}",
                    "ability.multi_target",
                )
            spec = divided_target(raw_target, build, up_to_x=True)
            build.add_target(spec)
            return "deal_x_divided()"
        amount = fixed(raw_amount, 1, 255)
        spec = divided_target(raw_target, build, up_to_x=False)
        low, high = fixed_range(multi, amount, build.description)
        build.add_target(f"{spec}.range({low}, {high})")
        return f"deal_divided({amount})"

    return read


def wrap_put_counter(fallback: Reader) -> Reader:
    """Extends `EFFECTS["PutCounter"]` with `ability.distribute: Counters`."""

    def read(code: Node, build: Build) -> str:
        scope = build.scope
        if scope.distribute is None:
            return fallback(code, build)
        if scope.duration is not None or scope.all_players:
            raise Unsupported(
                "PutCounter: unsupported duration or player_scope with distribute",
                "distribute:Counters",
            )
        read_distribute(scope.distribute, "Counters")
        multi = read_multi_target(scope.multi_target)
        counter_type = code.take("counter_type")
        if not isinstance(counter_type, str) or counter_type not in COUNTER_KINDS:
            raise Unsupported(
                f"PutCounter.counter_type: unsupported value {counter_type!r}",
                node_kind("counter_type", counter_type),
            )
        count = fixed(code.take("count"), 1, 255)
        raw_target = code.take("target")
        spec = divided_target(raw_target, build, up_to_x=False)
        low, high = fixed_range(multi, count, build.description)
        build.add_target(f"{spec}.range({low}, {high})")
        return (
            f"distribute_counters(CounterKind::{COUNTER_KINDS[counter_type]}, {count})"
        )

    return read


EFFECTS.readers["DealDamage"] = wrap_deal_damage(EFFECTS.reader("DealDamage"))
EFFECTS.readers["PutCounter"] = wrap_put_counter(EFFECTS.reader("PutCounter"))

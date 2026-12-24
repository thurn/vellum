"""Replacements of how permanents enter that depend on a test or act on other permanents:
"enters tapped unless ...", "If this creature was kicked, it enters with ...", "Creatures your
opponents control enter tapped" and "Each other creature you control enters with an
additional +1/+1 counter on it".

Phase writes them as a `Moved` replacement with a `condition`, or a `ChangeZone` replacement
of the permanents its `valid_card` names. Every reader checks the wording of the description
for what the node leaves out, and rejects a shape Vellum has no entry for.
"""

from __future__ import annotations

import re
from typing import cast

from ..amounts import condition
from ..build import Ability, Build
from ..node import TYPES, Json, Node, Unsupported, items, node_kind, number
from ..registry import REPLACEMENTS
from ..targets import filter_of
from .b7_conditions_state import subtype_filter
from .b7_triggers_counters import counter_names

# Phase's spelling of the two counter kinds that change power and toughness by one.
PRINTED: dict[str, str] = {"P1P1": "+1/+1", "M1M1": "-1/-1"}
DIGITS = {"0": "Zero", "1": "One", "2": "Two"}
SIGNS = {"+": "Plus", "-": "Minus"}
PT: re.Pattern[str] = re.compile(r"([+-])([012])/([+-])([012])")
TAP_SELF: Json = {"type": "Tap", "target": {"type": "SelfRef"}}
QUIET = ("cost", "sub_ability", "duration", "description", "target_prompt", "condition")
FLAGS = ("sorcery_speed", "optional_targeting", "optional", "forward_result")


def reject(what: str, why: str) -> Unsupported:
    return Unsupported(f"{what}: {why}", what)


def counter_variant(name: object) -> str:
    """The `CounterKind` expression of Phase's counter type."""
    printed = PRINTED.get(name, name) if isinstance(name, str) else None
    if printed is None or printed not in counter_names():
        raise reject("replacement.execute.effect.counter_type", f"unknown {name!r}")
    stats = PT.fullmatch(printed)
    if printed in PRINTED.values():
        variant = "PlusOne" if printed == "+1/+1" else "MinusOne"
    elif stats:
        a, x, b, y = stats.groups()
        variant = f"{SIGNS[a]}{DIGITS[x]}{SIGNS[b]}{DIGITS[y]}"
    else:
        variant = "".join(word.capitalize() for word in re.split(r"[ -]", printed))
    return f"CounterKind::{variant}"


def body(value: object) -> Node:
    """The `effect` node of a replacement's `execute` ability, every other field checked."""
    execute = Node(value, "replacement.execute")
    execute.expect("kind", "Spell")
    for key in QUIET:
        execute.expect(key, None)
    for key in FLAGS:
        execute.expect(key, False)
    code = Node(execute.take("effect"), "replacement.execute.effect")
    execute.finish()
    return code


def effect_type(node: Node) -> object:
    execute = node.fields.get("execute")
    effect = cast(Json, execute).get("effect") if isinstance(execute, dict) else None
    return cast(Json, effect).get("type") if isinstance(effect, dict) else None


def fixed_counters(code: Node) -> tuple[str, int]:
    """The kind and number of a `PutCounter` of this permanent with a fixed count."""
    code.expect("type", "PutCounter", required=True)
    code.expect("target", {"type": "SelfRef"}, required=True)
    kind = counter_variant(code.take("counter_type"))
    count = Node(code.take("count"), "replacement.execute.effect.count")
    count.expect("type", "Fixed", required=True)
    n = number(count.take("value"), 1, 255)
    count.finish()
    code.finish()
    return kind, n


def filtered(value: object, build: Build, *, other: bool) -> str:
    """The `Filter` of a replacement's `valid_card`. An `Or` of `Typed` nodes that differ
    only in one type is one `Typed` node of any of them. With `other`, the node must say
    `Another`, which the renderer prints as "other", and the filter leaves it out."""
    what = "replacement.valid_card"
    node = dict(cast(Json, value)) if isinstance(value, dict) else {}
    if node.get("type") == "Or":
        branches = [cast(Json, b) for b in items(node.get("filters"))]
        first = branches[0] if branches else {}
        kinds: list[object] = []
        for branch in branches:
            types = branch.get("type_filters")
            if (
                {k: v for k, v in branch.items() if k != "type_filters"}
                != {k: v for k, v in first.items() if k != "type_filters"}
                or not isinstance(types, list)
                or len(cast(list[object], types)) != 1
            ):
                raise reject(f"{what}:Or", "branches that differ in more than a type")
            kinds.append(cast(list[object], types)[0])
        if len(kinds) < 2:
            raise reject(f"{what}:Or", "fewer than two branches")
        node = {**first, "type_filters": [{"AnyOf": kinds}]}
    if node.get("type") != "Typed":
        raise Unsupported(
            f"{what}: unsupported {node.get('type')!r}",
            node_kind("replacement.valid_card", node.get("type")),
        )
    properties = items(node.get("properties", []))
    another = {"type": "Another"}
    if (another in properties) != other:
        raise reject(f"{what}.properties", "whether the permanent itself is meant")
    node["properties"] = [p for p in properties if p != another]
    types = items(node.get("type_filters", []))
    core = card_types(types[0]) if len(types) == 1 else None
    if core is not None:
        node["type_filters"] = []
    typed = Node(node, what)
    typed.take("type")
    result = filter_of(typed, build)
    typed.finish()
    if core is None:
        return result
    if result == "Filter::Any":
        return core
    return f"Filter::All(&[{core}, {result}])"


def card_types(value: object) -> str | None:
    """ "Artifacts and creatures": one filter of any of several card types, or None for
    another kind of type filter."""
    if not isinstance(value, dict) or set(cast(Json, value)) != {"AnyOf"}:
        return None
    kinds = items(cast(Json, value)["AnyOf"])
    if len(kinds) < 2 or any(
        not isinstance(kind, str) or kind not in TYPES for kind in kinds
    ):
        return None
    first, *rest = [TYPES[str(kind)] for kind in kinds]
    return f"Filter::Types({first}{''.join(f'.union({more})' for more in rest)})"


def subtypes_filter(value: object) -> str:
    kind = "replacement.condition.subtypes"
    parts = [subtype_filter(v, kind) for v in items(value)]
    if not parts:
        raise reject(kind, "none")
    return parts[0] if len(parts) == 1 else f"Filter::AnyOf(&[{', '.join(parts)}])"


def yours_without_another(value: object, build: Build, *, another: bool) -> str:
    """The filter of "you control [permanents]", whose `controller` must be `You`."""
    what = "replacement.condition.filter"
    node = dict(cast(Json, value)) if isinstance(value, dict) else {}
    node.setdefault("type", "Typed")
    properties = items(node.get("properties", []))
    wanted = {"type": "Another"}
    if node.get("controller") != "You" or (wanted in properties) != another:
        raise reject(what, "whose permanents, or whether other ones")
    node["controller"] = None
    node["properties"] = [p for p in properties if p != wanted]
    typed = Node(node, what)
    typed.take("type")
    result = filter_of(typed, build)
    typed.finish()
    return result


def unless_control(n: int, filter_expression: str) -> str:
    return (
        "Ability::replacing(&Replacement::enters_tapped_unless_you_control("
        f"{n}, &{filter_expression}))"
    )


def tapped_unless(node: Node, build: Build) -> str:
    """The ability of "enters tapped" with the test of its `condition` node."""
    what = "replacement.condition"
    kind = node.take("type")
    text = build.description
    if "enters tapped unless " not in text:
        if kind != "IfControlsMatching":
            raise reject(what, "the wording is not 'enters tapped unless'")
    if kind == "UnlessControlsSubtype":
        return unless_control(1, subtypes_filter(node.take("subtypes")))
    if kind == "UnlessControlsMatching":
        return unless_control(
            1, yours_without_another(node.take("filter"), build, another=False)
        )
    if kind == "UnlessControlsCountMatching":
        least = number(node.take("minimum"), 2, 255)
        return unless_control(
            least, yours_without_another(node.take("filter"), build, another=True)
        )
    if kind == "UnlessControlsOtherLeq":
        n = number(node.take("count"), 0, 255)
        lands = yours_without_another(node.take("filter"), build, another=True)
        if lands != "land()" and lands != "Filter::Types(Types::LAND)":
            raise reject(f"{what}.filter", "few of something other than lands")
        return f"Ability::replacing(&Replacement::enters_tapped_unless_few_lands({n}))"
    tapped = "Ability::replacing(&Replacement::ENTERS_TAPPED)"
    if kind == "UnlessPlayerLifeAtMost":
        n = number(node.take("amount"), 1, 255)
        if f"a player has {n} or less life" not in text:
            raise reject(what, "the wording does not name a player's life")
        fewest = "Amount::Fewest(Players::EachPlayer, &Amount::Life(Players::You))"
        test = f"Condition::Compare({fewest}, Comparison::AtMost, Amount::Fixed({n}))"
        return f"{tapped}.only_if(&Condition::Not(&{test}))"
    raise Unsupported(f"{what}: unsupported {kind!r}", node_kind(what, kind))


def counted_if(node: Node, build: Build) -> str:
    """The `Condition` of "If ..., it enters with ..." from the `condition` node."""
    what = "replacement.condition"
    kind = node.take("type")
    text = build.description
    if kind == "CastViaKicker":
        if not re.search(r"\bwas kicked, it enters with\b", text) or not any(
            option.startswith("CastingOption::Kicker") for option in build.casting
        ):
            raise reject(what, "not this spell's one kicker")
        return "Condition::Paid(CastingKind::Kicker)"
    if kind == "CastViaEscape":
        if " escapes with " not in text:
            raise reject(what, "the wording is not 'escapes with'")
        return "Condition::Paid(CastingKind::Escape)"
    if kind == "OnlyIfQuantity":
        return condition(
            {
                "type": "QuantityComparison",
                "lhs": node.take("lhs"),
                "comparator": node.take("comparator"),
                "rhs": node.take("rhs"),
            },
            build,
        )
    if kind == "YouAttackedThisTurn":
        return condition({"type": "YouAttackedThisTurn"}, build)
    raise Unsupported(f"{what}: unsupported {kind!r}", node_kind(what, kind))


def said(node: Node, build: Build) -> str:
    """The replacement's description, which the quantity readers also read."""
    text = node.take("description")
    build.description = text if isinstance(text, str) else ""
    return build.description


def conditional(node: Node, build: Build) -> Ability:
    """A `Moved` replacement of this permanent with a `condition`."""
    node.expect("mode", {"type": "Mandatory"})
    node.expect("valid_card", {"type": "SelfRef"})
    node.expect("destination_zone", None)
    said(node, build)
    test = Node(node.take("condition"), "replacement.condition")
    execute = node.take("execute")
    code = body(execute)
    if code.fields == TAP_SELF:
        expression = tapped_unless(test, build)
    else:
        kind, n = fixed_counters(code)
        expression = (
            "Ability::replacing(&Replacement::enters_with_counters("
            f"{kind}, &Amount::Fixed({n}))).only_if(&{counted_if(test, build)})"
        )
    test.finish()
    build.description = ""
    return Ability(expression)


def others(node: Node, build: Build) -> Ability:
    """A `ChangeZone` replacement: how other permanents enter."""
    node.expect("mode", {"type": "Mandatory"})
    node.expect("condition", None)
    node.expect("destination_zone", "Battlefield")
    text = said(node, build)
    code = body(node.take("execute"))
    subject = node.take("valid_card")
    build.description = ""
    if code.fields == TAP_SELF:
        if not text.endswith(" enter tapped."):
            raise reject("replacement:ChangeZone", "the wording is not 'enter tapped'")
        objects = filtered(subject, build, other=False)
        return Ability(f"Ability::replacing(&Replacement::enter_tapped(&{objects}))")
    if "enters with an additional " not in text or not text.lower().startswith(
        "each other "
    ):
        raise reject("replacement:ChangeZone", "the wording is not 'each other'")
    kind, n = fixed_counters(code)
    objects = filtered(subject, build, other=True)
    return Ability(
        "Ability::replacing(&Replacement::others_enter_with_counters("
        f"&{objects}, {kind}, &Amount::Fixed({n})))"
    )


def moved(previous: object) -> object:
    def read(node: Node, build: Build) -> Ability:
        if node.fields.get("condition") is None or effect_type(node) not in (
            "Tap",
            "PutCounter",
        ):
            return previous(node, build)  # type: ignore[operator]
        return conditional(node, build)

    return read


REPLACEMENTS.readers["Moved"] = moved(REPLACEMENTS.readers["Moved"])  # type: ignore[assignment]
REPLACEMENTS.register("ChangeZone", others)

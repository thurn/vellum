"""Conditions on one object and on the mana or additional cost paid to cast a spell."""

from __future__ import annotations

from ..amounts import amount
from ..build import Build
from ..node import COLORS, TYPES, Node, Unsupported, items, node_kind, number
from ..registry import CONDITIONS, QUANTITIES, Reader
from ..targets import filter_of
from .b1_cost_slots import NON_MANA_KICKERS
from .b5_new_costs_evidence import CAST_WITH_EVIDENCE

# These types and subtypes occur in conditions. The target filter reader does not
# yet read them from type_filters, even though the vocabulary can express them.
SPELL_TYPES = {"Instant": "Types::INSTANT", "Sorcery": "Types::SORCERY"}
SUBTYPES: frozenset[str] = frozenset(
    "Angel Aura Cleric Detective Insect Phyrexian Pirate Saproling Scout Soldier "
    "Spirit Warrior Wizard".split()
)
COUNTERS = {"oil": "Oil", "quest": "Quest", "unlock": "Unlock"}


def negate(expression: str, negated: bool) -> str:
    return f"Condition::Not(&{expression})" if negated else expression


def flag(node: Node, key: str) -> bool:
    value = node.take(key, False)
    if not isinstance(value, bool):
        raise Unsupported(
            f"{node.path}.{key}: expected a boolean", node.field_kind(key)
        )
    return value


def card_type(value: object, kind: str) -> str:
    if isinstance(value, str):
        types = TYPES.get(value) or SPELL_TYPES.get(value)
        if types is not None:
            return f"Filter::Types({types})"
    raise Unsupported(f"{kind}: unsupported card type {value!r}", kind)


def typed_condition_filter(node: Node, build: Build, *, moved: bool, kind: str) -> str:
    node.expect("type", "Typed", required=True)
    if moved and node.fields.get("controller") is not None:
        raise Unsupported("zone-change filter: cannot read the old controller", kind)

    # Consume only the type entries that filter_of cannot read. It still owns the
    # ordinary types, controller, and properties, including nested stat amounts.
    extra: list[str] = []
    ordinary: list[object] = []
    for entry in items(node.fields.get("type_filters")):
        if isinstance(entry, str) and entry in SPELL_TYPES:
            extra.append(card_type(entry, kind))
        elif isinstance(entry, dict) and "Subtype" in entry:
            subtype = entry.get("Subtype")
            if (
                len(entry) != 1
                or not isinstance(subtype, str)
                or subtype not in SUBTYPES
            ):
                raise Unsupported(f"{kind}: unsupported subtype {entry!r}", kind)
            extra.append(f"Filter::Subtype(Subtype::{subtype})")
        # A plain Card adds no restriction to an object the effect already found.
        elif entry != "Card":
            ordinary.append(entry)
    node.fields["type_filters"] = ordinary
    ordinary_filter = filter_of(node, build)
    node.finish()
    if not extra:
        return ordinary_filter
    if ordinary_filter != "Filter::Any":
        extra.append(ordinary_filter)
    return extra[0] if len(extra) == 1 else f"Filter::All(&[{', '.join(extra)}])"


def tested_filter(
    value: object, build: Build, condition: str, *, moved: bool = False
) -> str:
    kind = f"condition:{condition}.filter"
    node = Node(value, kind)
    if moved and node.fields.get("type") == "Or":
        node.take("type")
        alternatives = [
            typed_condition_filter(Node(branch, kind), build, moved=True, kind=kind)
            for branch in items(node.take("filters"))
        ]
        node.finish()
        if len(alternatives) < 2 or "Filter::Any" in alternatives:
            raise Unsupported(
                "zone-change filter: expected two or more restricted alternatives", kind
            )
        return f"Filter::AnyOf(&[{', '.join(alternatives)}])"
    result = typed_condition_filter(node, build, moved=moved, kind=kind)
    if moved and result == "Filter::Any":
        # Phase drops chosen-name and chosen-word tests from some mill clauses.
        raise Unsupported("zone-change filter: Phase gives no card restriction", kind)
    return result


def revealed_type(node: Node, build: Build) -> str:
    if "additional_filter" in node.fields:
        raise Unsupported(
            "reveal condition: additional filter",
            "condition:RevealedHasCardType.additional_filter",
        )
    filter_expression = card_type(
        node.take("card_type"), "condition:RevealedHasCardType.card_type"
    )
    return negate(f"Condition::Is(those(), {filter_expression})", flag(node, "negated"))


def changed_zone(node: Node, build: Build) -> str:
    filter_expression = tested_filter(
        node.take("filter"), build, "ZoneChangedThisWay", moved=True
    )
    return f"Condition::Is(those(), {filter_expression})"


def target_matches(node: Node, build: Build) -> str:
    use_lki = flag(node, "use_lki")
    negated = flag(node, "negated")
    spec = None if use_lki else build.parent_target()
    filter_expression = tested_filter(node.take("filter"), build, "TargetMatchesFilter")
    subject = "those()"
    if spec is not None:
        build.uses.add("use vellum_card::SpecIx;")
        subject = f"Objects::Target(SpecIx::new({spec}))"
    return negate(f"Condition::Is({subject}, {filter_expression})", negated)


def source_matches(node: Node, build: Build) -> str:
    filter_expression = tested_filter(node.take("filter"), build, "SourceMatchesFilter")
    return f"Condition::Is(this(), {filter_expression})"


def source_tapped(node: Node, build: Build) -> str:
    filter_expression = (
        "Filter::Not(&Filter::Tapped)" if flag(node, "negated") else "Filter::Tapped"
    )
    return f"Condition::Is(this(), {filter_expression})"


def source_counters(node: Node, build: Build) -> str:
    counter = node.take("counter_type")
    if not isinstance(counter, str) or counter not in COUNTERS:
        raise Unsupported(
            f"unsupported counter type {counter!r}",
            "condition:SourceHasCounterAtLeast.counter_type",
        )
    minimum = number(node.take("count"), 1)
    threshold = amount({"type": "Fixed", "value": minimum}, build)
    return (
        f"Condition::Compare(Amount::Counters(Objects::This, CounterKind::{COUNTERS[counter]}), "
        f"Comparison::AtLeast, {threshold})"
    )


def source_power(node: Node, build: Build) -> str:
    minimum = number(node.take("minimum"), -128, 127)
    return f"Condition::Is(this(), power_at_least({minimum}))"


def source_condition(variant: str) -> Reader:
    def read(node: Node, build: Build) -> str:
        return f"Condition::{variant}(Objects::This)"

    return read


def mana_color_spent(node: Node, build: Build) -> str:
    color = node.take("color")
    if not isinstance(color, str) or color not in COLORS or color == "Colorless":
        raise Unsupported(
            f"unsupported mana color {color!r}", "condition:ManaColorSpent.color"
        )
    minimum = number(node.take("minimum"), 1)
    symbol = f"{{{COLORS[color]}}}"
    return f'Condition::SpentMana(mana("{symbol * minimum}"))'


def mana_spent_on_trigger(node: Node, build: Build) -> str:
    return "Amount::ManaSpent(Objects::TriggeredOn)"


# Kicker and evidence already share this key. Keep their existing translations
# for evidence and for the known kicker clauses whose cost Phase drops entirely.
LEGACY_ADDITIONAL_COST_PAID: Reader = CONDITIONS.reader("AdditionalCostPaid")


def additional_cost(negated: bool) -> Reader:
    def read(node: Node, build: Build) -> str:
        kinds = []
        for option in build.casting:
            if option.startswith("CastingOption::Kicker {"):
                kinds.append("Kicker")
            elif option in {"CastingOption::Bargain", "CastingOption::Gift"}:
                kinds.append(option.removeprefix("CastingOption::"))
            elif option.startswith(CAST_WITH_EVIDENCE):
                kinds.append("Evidence")
        if not negated and (
            kinds == ["Evidence"]
            or (
                not kinds
                and any(line in NON_MANA_KICKERS for line in build.oracle_lines)
            )
        ):
            return LEGACY_ADDITIONAL_COST_PAID(node, build)
        if len(kinds) != 1 or kinds == ["Evidence"]:
            group = f"{node_kind('condition', 'AdditionalCostPaid')}.kind"
            raise Unsupported("expected one supported additional casting cost", group)
        return negate(f"Condition::Paid(CastingKind::{kinds[0]})", negated)

    return read


for _key, _reader in (
    ("RevealedHasCardType", revealed_type),
    ("ZoneChangedThisWay", changed_zone),
    ("TargetMatchesFilter", target_matches),
    ("SourceMatchesFilter", source_matches),
    ("SourceIsTapped", source_tapped),
    ("SourceHasCounterAtLeast", source_counters),
    ("SourcePowerAtLeast", source_power),
    ("SourceIsMonstrous", source_condition("Monstrous")),
    ("SourceIsRenowned", source_condition("Renowned")),
    ("WasCast", source_condition("Cast")),
    ("ManaColorSpent", mana_color_spent),
    ("AdditionalCostNotPaid", additional_cost(negated=True)),
):
    CONDITIONS.register(_key, _reader)
CONDITIONS.readers["AdditionalCostPaid"] = additional_cost(negated=False)
QUANTITIES.register("ManaSpentOnTriggeringSpell", mana_spent_on_trigger)

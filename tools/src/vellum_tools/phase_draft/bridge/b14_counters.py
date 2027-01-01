"""Counters that are removed, moved and multiplied, and "if it had counters on it".

- A resolving `RemoveCounter` of a named kind or of any kind: a number, "up to" a number,
  or every one, from one object or (`scope` `All`) from each permanent a filter matches.
- A cost `RemoveCounter` from permanents its player chooses (`target`, with `selection`
  `SingleObject` or `AmongObjects`), and from the object it is on where the Oracle text
  names it or also sacrifices it.
- `MoveCounters`: "move a <kind> counter from A onto B", and "put its counters on B".
- `MultiplyCounter` by 2: "double the number of <kind> counters on".
- The condition `HadCounters`, and `CountersGE` of one counter of a named kind.

Vellum has no vocabulary for moving several, all or any number of counters, or for doubling counters on a set chosen earlier, so those stay refused.

`EFFECTS`, `COSTS` and `PROPERTIES` already hold `b1_any_counter`'s readers, which this
module replaces and calls for the shapes they read.
"""

from __future__ import annotations

import re
from ..amounts import amount
from ..build import Build, Target
from ..cost_words import phrases
from ..costs import CHOSEN_USE
from ..effects import affected, targeted, unsupported
from ..effects_players import permanents_of
from ..node import Node, Unsupported, fixed, number, tag
from ..registry import CONDITIONS, COSTS, EFFECTS, PROPERTIES
from ..targets import filter_of, take_another, target
from . import b1_any_counter
from .b7_amounts_refs import counter_variants

ACTION_USE = "use vellum_card::cost::CostAction;"
ALL = -1
PRINTED: dict[str, str] = {"P1P1": "+1/+1", "M1M1": "-1/-1"}
# The counts that stand for words in a cost (`b13_counters.UNCOUNTED`).
FIRST_UNCOUNTED = 4294967293


def refused(kind: str, what: str) -> Unsupported:
    return Unsupported(f"{kind}: unsupported {what}", f"{kind}.{what}")


def printed(kind: str) -> str:
    """How Oracle text writes Phase's counter type."""
    return PRINTED.get(kind, kind.lower())


def variant(kind: str, label: str) -> str:
    """The `CounterKind` of Phase's counter type."""
    found = counter_variants().get(kind)
    if found is None:
        raise Unsupported(
            f"{label}: counter_type {kind!r}", f"{label}.counter_type:{kind}"
        )
    return f"CounterKind::{found}"


def counter_type(value: object, label: str) -> str:
    """The counter type, "" for counters of any kind. Phase writes it as a string, or as
    `{"type": "OfType", "data": ..}` or `{"type": "Any"}`."""
    if value is None:
        return ""
    if isinstance(value, str):
        return value
    node = Node(value, f"{label}.counter_type")
    form = node.take("type")
    if form == "Any":
        node.finish()
        return ""
    if form != "OfType":
        raise refused(label, "counter_type")
    data = node.take("data")
    node.finish()
    if not isinstance(data, str) or not data:
        raise refused(label, "counter_type")
    return data


def says(build: Build, pattern: str) -> bool:
    return re.search(pattern, build.description, re.IGNORECASE) is not None


def check_targeted(build: Build, subject: Target, kind: str) -> None:
    """Phase writes "a creature you control", chosen as the effect resolves, the same way as
    a target."""
    if subject.spec and not says(build, r"\btarget\b"):
        raise refused(kind, "choice")


def words(n: int) -> str:
    if n < 1 or n > len(b1_any_counter.WORDS):
        raise refused("RemoveCounter", "count")
    return "(?:a|an|one)" if n == 1 else b1_any_counter.WORDS[n - 1]


def removal(code: Node, build: Build) -> str:
    """A resolving `RemoveCounter`."""
    label = "RemoveCounter"
    kind = counter_type(code.take("counter_type"), label)
    count = code.take("count")
    up_to = False
    every = False
    variable = ""
    n = 0
    if tag(count) == "UpTo":
        node = Node(count, f"{label}.count")
        node.take("type")
        most = node.take("max")
        node.finish()
        up_to = True
        if tag(most) == "Fixed":
            n = number(Node(most, f"{label}.count").fields.get("value"), 1, 255)
        elif says(build, r"\bup to X\b"):
            variable = amount(most, build)
        else:
            raise refused(label, "count")
    else:
        n = fixed_count(count)
        every = n == ALL
    scope = code.take("scope", None)
    if scope is None:
        subject = affected(code, build, label)
        if not subject.objects:
            raise unsupported(label)
        check_targeted(build, subject, label)
        spec, objects, single = subject.spec, subject.objects, True
    elif scope == {"type": "All"}:
        if not says(build, r"\bfrom (?:each|all)\b"):
            raise refused(label, "scope")
        spec, objects = permanents_of(code, build, label)
        single = False
        if spec:
            raise refused(label, "scope")
    else:
        raise refused(label, "scope")
    named = f"{re.escape(printed(kind))} " if kind else ""
    counter = variant(kind, label) if kind else ""
    option = f"Some({counter})" if kind else "None"
    if every:
        if not says(build, rf"\bremoves? all {named}counters from\b"):
            raise refused(label, "wording")
        if not kind:
            expression = f"remove_all_counters({objects})"
        elif single:
            expression = (
                f"Effect::Counters(CounterEffect::RemoveCounters {{ objects: {objects}, "
                f"kind: {option}, "
                f"count: Amount::Counters({objects}, {counter}), up_to: false }})"
            )
        else:
            raise refused(label, "count")
    else:
        said = "X" if variable else words(n)
        # Phase can drop "up to" from a count, so the ability's wording decides.
        up_to = up_to or says(
            build, rf"\bremoves? up to {said} {named}counters? from\b"
        )
        prefix = "up to " if up_to else ""
        if not says(build, rf"\bremoves? {prefix}{said} {named}counters? from\b"):
            raise Unsupported(f"{label}: unsupported wording", f"{label}@wording")
        if variable:
            expression = (
                f"Effect::Counters(CounterEffect::RemoveCounters {{ objects: {objects}, "
                f"kind: {option}, "
                f"count: {variable}, up_to: true }})"
            )
        elif up_to:
            expression = f"remove_up_to_counters({objects}, {option}, {n})"
        elif kind:
            expression = f"remove_counters({objects}, {counter}, {n})"
        else:
            expression = f"remove_any_counters({objects}, {n})"
    if spec:
        build.add_target(spec)
    return expression


def fixed_count(value: object) -> int:
    """A `Fixed` count, which the shape tables may already have written as a number."""
    if type(value) is int:
        return ALL if value == ALL else number(value, 1, 255)
    node = Node(value, "RemoveCounter.count")
    if node.take("type") != "Fixed":
        raise refused("RemoveCounter", "count")
    n = node.take("value")
    node.finish()
    return ALL if n == ALL else number(n, 1, 255)


# The last words of a cost that removes counters from the object it is on.
def own_object(build: Build) -> str:
    names = [build.card_name, build.card_name.split(",")[0]]
    named = "|".join(re.escape(name) for name in names if name)
    this = r"this [a-z]+"
    return f"(?:{this}|{named})" if named else this


def removal_cost(node: Node, build: Build) -> tuple[str, list[str]]:
    """A cost `RemoveCounter`, from the object it is on or from chosen permanents."""
    label = "cost"
    count = node.fields.get("count")
    if type(count) is int and count >= FIRST_UNCOUNTED:
        return b1_any_counter.remove_cost(node, build)
    selection = node.fields.get("selection", "SingleObject")
    if selection not in ("SingleObject", "AmongObjects"):
        raise refused(label, "selection")
    if node.fields.get("target") is not None:
        return chosen_cost(node, build)
    node.take("selection", None)
    kind = counter_type(node.fields.get("counter_type"), label)
    node.fields["counter_type"] = kind or "counter"
    n = count if type(count) is int else 0
    if not kind or not 1 <= n <= len(b1_any_counter.WORDS):
        return b1_any_counter.remove_cost(node, build)
    # "Remove an oil counter from Migloz", "from this enchantment and sacrifice it".
    said = re.compile(
        rf"{words(n)} {re.escape(printed(kind))} counters? from "
        rf"{own_object(build)}(?: and sacrifice it)?",
        re.IGNORECASE,
    )
    if not any(said.fullmatch(found) for found in phrases(build, "Remove")):
        return b1_any_counter.remove_cost(node, build)
    node.expect("target", None)
    node.take("counter_type")
    node.take("count")
    counter = variant(kind, "RemoveCounter")
    part = (
        f"CostPart::remove({counter})"
        if n == 1
        else f"CostPart::remove_n({counter}, {n})"
    )
    return "ManaCost::NONE", [part]


def chosen_cost(node: Node, build: Build) -> tuple[str, list[str]]:
    """ "Remove a +1/+1 counter from a creature you control", and "from among" them."""
    label = "cost"
    among = node.take("selection", "SingleObject") == "AmongObjects"
    kind = counter_type(node.take("counter_type"), label)
    n = number(node.take("count"), 1, 255)
    if n > 1 and not among:
        raise refused(label, "count")
    wanted = Node(node.take("target"), "cost.target")
    if wanted.take("type") != "Typed":
        raise refused(label, "target")
    if wanted.fields.get("controller") != "You":
        raise refused(label, "target")
    wanted.take("controller")
    wanted.fields["controller"] = None
    other = take_another(wanted)
    filters = filter_of(wanted, build)
    wanted.finish()
    named = f"{re.escape(printed(kind))} " if kind else ""
    article = "(?:a|an|another)" if n == 1 else words(n)
    start = "among " if among and n > 1 else ("another " if other else "(?:a |an )")
    said = re.compile(
        rf"{article} {named}counters? from {start}[\w ,'-]*you control", re.IGNORECASE
    )
    found = [text for text in phrases(build, "Remove") if said.fullmatch(text)]
    if not found or any(("another" in text.lower()) != other for text in found):
        raise refused(label, "wording")
    counter = variant(kind, "RemoveCounter") if kind else ""
    if not other and kind:
        if n == 1:
            part = f"CostPart::remove_counter_from({counter}, {filters})"
        else:
            part = f"CostPart::remove_counters_among({counter}, {n}, {filters})"
    elif not other and n > 1:
        part = f"CostPart::remove_any_counters_among({n}, {filters})"
    else:
        build.uses.add(CHOSEN_USE)
        build.uses.add(ACTION_USE)
        option = f"Some({counter})" if kind else "None"
        part = (
            f"CostPart::Chosen(CostAction::RemoveCounter({option}), Chosen {{ "
            f"zone: Zone::Battlefield, filter: {filters}, "
            f"other: {str(other).lower()}, measure: Measure::Count({n}) }})"
        )
    return "ManaCost::NONE", [part]


def side(value: object, build: Build, *, distinct: bool) -> str:
    """One permanent of a move, adding its target when it is targeted."""
    label = "MoveCounters"
    before = len(build.targets)
    read = target(value, build)
    if not read.objects or read.kind not in ("Permanent", "Parent", ""):
        raise refused(label, "target")
    if not read.spec:
        return read.objects
    build.add_target(read.spec + (".distinct()" if distinct and before else ""))
    return "target()" if before == 0 else f"nth_target({before})"


def move(code: Node, build: Build) -> str:
    label = "MoveCounters"
    scope = build.scope
    if scope.duration is not None or scope.up_to or scope.all_players:
        raise unsupported(label)
    mode = code.take("mode")
    if code.take("selection") != "StackTarget":
        raise refused(label, "selection")
    kind = counter_type(code.take("counter_type"), label)
    count = code.take("count")
    source, destination = code.take("source"), code.take("target")
    if mode == "Put":
        if kind or count is not None:
            raise refused(label, "count")
        if not says(build, r"\bput (?:its|those) counters on\b"):
            raise refused(label, "wording")
        first = side(source, build, distinct=False)
        # "Those counters" are the ones the permanent that left had.
        if source == {"type": "SelfRef"} and says(build, r"\bput those counters on\b"):
            first = "Objects::TriggeredOn"
        second = side(destination, build, distinct=False)
        return f"put_counters_of({first}, {second})"
    if mode != "Move":
        raise refused(label, "mode")
    if count is None or fixed_count(count) != 1 or not kind:
        raise refused(label, "count")
    if not says(build, rf"\bmove an? {re.escape(printed(kind))} counter from\b"):
        raise refused(label, "wording")
    counter = variant(kind, label)
    first = side(source, build, distinct=False)
    second = side(
        destination, build, distinct=says(build, r"\b(?:another|a second) target\b")
    )
    return f"move_counter({counter}, {first}, {second})"


def doubles_each(code: Node, build: Build) -> bool:
    """Whether this is "double the number of counters on each [permanent]"."""
    return tag(code.fields.get("target")) == "Typed" and says(
        build, r"\bcounters? on each\b"
    )


def chooses_nothing(code: Node, build: Build) -> bool:
    """Whether a doubling that Phase marks as a choice made at resolution has none to
    make: it is of each permanent, or of the one a pronoun names."""
    pronoun = tag(code.fields.get("target")) in ("ParentTarget", "TriggeringSource")
    return pronoun or doubles_each(code, build)


def multiply(code: Node, build: Build) -> str:
    label = "MultiplyCounter"
    if build.scope.duration is not None or build.scope.all_players:
        raise unsupported(label)
    kind = counter_type(code.take("counter_type"), label)
    if code.take("multiplier") != 2:
        raise refused(label, "multiplier")
    named = f"{re.escape(printed(kind))} counters" if kind else "each kind of counter"
    if not says(build, rf"\bdouble the number of {named} on\b"):
        raise refused(label, "wording")
    if doubles_each(code, build):
        spec, objects = permanents_of(code, build, label)
    else:
        subject = affected(code, build, label)
        if not subject.objects:
            raise unsupported(label)
        check_targeted(build, subject, label)
        spec, objects = subject.spec, subject.objects
    if spec:
        build.add_target(spec)
    if not kind:
        return f"double_each_kind_of_counter({objects})"
    return f"double_counters({objects}, {variant(kind, label)})"


def had_counters(node: Node, build: Build) -> str:
    """ "If it had a +1/+1 counter on it", of the permanent whose leaving triggered."""
    label = "condition:HadCounters"
    kind = counter_type(node.take("counter_type"), label)
    named = f"{re.escape(printed(kind))} " if kind else ""
    if not says(build, rf"\bif it had (?:an?|no|one or more)? ?{named}counters?\b"):
        raise refused(label, "wording")
    matching = f"with_counter({variant(kind, label)})" if kind else "with_any_counter()"
    return f"Condition::Is(Objects::TriggeredOn, {matching})"


def counters_at_least(node: Node, build: Build) -> str:
    """`CountersGE` of one counter of a named kind, or what `b1_any_counter` reads."""
    original = dict(node.fields)
    kind = node.fields.get("counter_type")
    if isinstance(kind, str) and kind in counter_variants():
        name = re.escape(printed(kind))
        if says(build, rf"\bwith (?:an? )?{name} counters? on (?:it|them)\b"):
            node.take("counter_type")
            try:
                fixed(node.take("count"), 1, 1)
            except Unsupported:
                node.fields.clear()
                node.fields.update(original)
            else:
                return f"with_counter({variant(kind, 'properties:CountersGE')})"
    return b1_any_counter.counters_at_least(node, build)


EFFECTS.readers["RemoveCounter"] = removal
COSTS.readers["RemoveCounter"] = removal_cost
PROPERTIES.readers["CountersGE"] = counters_at_least
EFFECTS.register("MoveCounters", move)
EFFECTS.register("MultiplyCounter", multiply)
CONDITIONS.register("HadCounters", had_counters)

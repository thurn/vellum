"""Counters of any kind: "Remove a counter from this creature", "Remove up to three counters
from target creature", and "with a counter on it" or "with no counters on it".

Vellum states these with the counter kind left out: `Effect::RemoveCounters` with no kind
(`remove_any_counters`, or `remove_up_to_counters` for "up to"), the cost parts
`CostPart::remove_any()` and `CostPart::remove_any_n(n)`, and `Filter::WithCounter(None)`
(`with_any_counter()`). Phase writes them as follows.

- A resolving `RemoveCounter` whose `counter_type` is empty: Heartless Act's second mode.
  Phase drops "up to", so the ability's Oracle text (`Build.description`) decides: "Remove up
  to <n> counters from" is `remove_up_to_counters(objects, None, n)` and "Remove <n>
  counter(s) from" is `remove_any_counters(objects, n)`, with `<n>` the number Phase gives.
  Any other wording is rejected (`RemoveCounter@wording`).
- A cost `RemoveCounter` whose `counter_type` is `counter` or `counters`: Loch Mare's "Remove
  a counter from this creature" and "Remove two counters from this creature". A cost of a
  +1/+1 or -1/-1 kind (`P1P1`, `M1M1`) is `CostPart::remove` or `remove_n` of that kind.
- A target or card property `CountersGE` of one counter: with `counter_type` `no` it is
  "with no counters on it" (`Filter::Not(&with_any_counter())`), and with an empty one "with
  a counter on it" (`with_any_counter()`), each only where the Oracle text says so.

"Remove any number of storage counters" (Bottomless Vault and the storage lands) is X in a
cost that is not mana, which Vellum cannot state yet: its `counter_type` `number` is rejected
as `RemoveCounter.count:any-number` (`b13_counters`, which also reads a cost of any other
named kind). An unknown counter type is rejected as `RemoveCounter.counter_type:<type>`.
"""

from __future__ import annotations

import re

from ..build import Build
from ..cost_words import phrases
from ..effects import affected, targeted, unsupported
from ..node import Node, Unsupported, fixed, number
from ..registry import COSTS, EFFECTS, PROPERTIES
from .b13_counters import check_counted, remove_named

# The numbers Oracle text writes as words, from one up.
WORDS: tuple[str, ...] = (
    "a",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
)
# The named kinds a cost may remove, by Phase's name.
KINDS: dict[str, str] = {"P1P1": "PlusOne", "M1M1": "MinusOne"}
# Phase also writes a cost's counter as the literal text, with no target: whose counter is
# removed is then only in the Oracle text.
LITERAL: dict[str, str] = {"+1/+1": "PlusOne", "-1/-1": "MinusOne"}


def counted(n: int, up_to: bool) -> str:
    """How Oracle text writes `n` counters: "a counter", "two counters", "up to one counter"."""
    if n < 1 or n > len(WORDS):
        raise Unsupported(
            f"RemoveCounter: unsupported count {n}", "RemoveCounter.count"
        )
    if n == 1:
        return "up to one counter" if up_to else "a counter"
    prefix = "up to " if up_to else ""
    return f"{prefix}{WORDS[n - 1]} counters"


def checked_type(value: object) -> str:
    """The `counter_type` of a `RemoveCounter`, rejecting "any number of"."""
    if value == "number":
        raise Unsupported(
            "RemoveCounter: any number of counters", "RemoveCounter.number"
        )
    if not isinstance(value, str):
        raise Unsupported(f"RemoveCounter: counter_type {value!r}")
    return value


def remove_effect(code: Node, build: Build) -> str:
    """A resolving `RemoveCounter` of counters of any kind."""
    kind = checked_type(code.take("counter_type"))
    if kind != "":
        raise Unsupported(
            f"effect.counter_type: unsupported {kind!r}",
            f"RemoveCounter.counter_type:{kind}",
        )
    n = number(code.take("count"), 1, 255)
    subject = affected(code, build, "RemoveCounter")
    if not subject.objects:
        raise unsupported("RemoveCounter")
    text = build.description
    for up_to in (True, False):
        if re.search(rf"\bRemove {counted(n, up_to)} from\b", text):
            expression = (
                f"remove_up_to_counters({subject.objects}, None, {n})"
                if up_to
                else f"remove_any_counters({subject.objects}, {n})"
            )
            return targeted(build, subject, expression)
    raise Unsupported(
        "RemoveCounter: the Oracle text says neither how many nor up to how many",
        "RemoveCounter@wording",
    )


def remove_cost(node: Node, build: Build) -> tuple[str, list[str]]:
    """A cost `RemoveCounter` from the object it is on."""
    node.expect("target", None)
    kind = checked_type(node.take("counter_type"))
    check_counted(node.fields.get("count"))
    n = number(node.take("count"), 1, 255)
    if kind in ("counter", "counters"):
        part = "CostPart::remove_any()" if n == 1 else f"CostPart::remove_any_n({n})"
    elif kind in LITERAL:
        # A null `target` hides whose counter goes, so the cost must say "from this <type>".
        if n > len(WORDS):
            raise Unsupported(f"cost: unsupported count {n}", "RemoveCounter.count")
        word = WORDS[n - 1]
        say = re.compile(
            rf"{word} {re.escape(kind)} counters? from this [a-z]+", re.IGNORECASE
        )
        if not any(say.fullmatch(found) for found in phrases(build, "Remove")):
            raise Unsupported(
                "cost: the Oracle text does not remove the counter from this object",
                "RemoveCounter.target",
            )
        counter = f"CounterKind::{LITERAL[kind]}"
        part = (
            f"CostPart::remove({counter})"
            if n == 1
            else f"CostPart::remove_n({counter}, {n})"
        )
    elif kind in KINDS:
        counter = f"CounterKind::{KINDS[kind]}"
        part = (
            f"CostPart::remove({counter})"
            if n == 1
            else f"CostPart::remove_n({counter}, {n})"
        )
    else:
        if n > len(WORDS):
            raise Unsupported(f"cost: unsupported count {n}", "RemoveCounter.count")
        part = remove_named(kind, n, WORDS[n - 1], build)
    return "ManaCost::NONE", [part]


# The counters that "with a <word> counter on it" names, and their `CounterKind` variants.
COUNTER_WORDS: dict[str, str] = {"P1P1": "+1/+1", "M1M1": "-1/-1"}
COUNTER_KINDS: dict[str, str] = KINDS


def counters_at_least(node: Node, build: Build) -> str:
    """`CountersGE` of one counter of any kind, or of none."""
    kind = node.take("counter_type")
    try:
        fixed(node.take("count"), 1, 1)
    except Unsupported:
        raise Unsupported(
            "CountersGE: more than one", "properties:CountersGE@count"
        ) from None
    text = build.description
    if kind == "no" and "with no counters on it" in text:
        return "Filter::Not(&with_any_counter())"
    if kind == "" and "with a counter on it" in text:
        return "with_any_counter()"
    if kind in COUNTER_WORDS and f"with a {COUNTER_WORDS[kind]} counter on it" in text:
        return f"with_counter(CounterKind::{COUNTER_KINDS[kind]})"
    raise Unsupported(
        f"CountersGE: counter_type {kind!r}", f"properties:CountersGE@{kind or 'any'}"
    )


EFFECTS.register("RemoveCounter", remove_effect)
COSTS.register("RemoveCounter", remove_cost)
PROPERTIES.register("CountersGE", counters_at_least)

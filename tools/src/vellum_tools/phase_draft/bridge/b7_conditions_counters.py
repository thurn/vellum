"""Read conditions on the counters the source has, and the station symbols of a Spacecraft.

Phase writes `HasCounters` with a counter kind and a `minimum`. It names no subject, and it
writes "exactly four" or "one or more" the same way, so the reader takes a condition only
when the ability's own wording says the same count of the same counter about the source.
"""

from __future__ import annotations

import re
from typing import cast

from .. import statics
from ..build import Ability, Build
from ..node import Json, Node, Unsupported, items, number, tag
from ..registry import CONDITIONS, KEYWORDS, STATIC_LISTS
from .b7_amounts_refs import counter_variants
from .b7_keywords_costs import keyword_line

KIND: str = "condition:HasCounters"
WORDS: tuple[str, ...] = tuple(
    (
        "zero one two three four five six seven eight nine ten eleven twelve thirteen "
        "fourteen fifteen sixteen seventeen eighteen nineteen twenty"
    ).split()
)
# Words that give "it" another antecedent than the source.
OTHERS: re.Pattern[str] = re.compile(
    r"\b(?:enchanted|equipped|another|target|creatures|that)\b"
)
LAYER: re.Pattern[str] = re.compile(r"modifications: &\[(.*)\] \}\)$")


def station_symbol(build: Build) -> bool:
    card_type = build.card_type
    return isinstance(card_type, dict) and "Spacecraft" in items(
        cast(Json, card_type).get("subtypes", [])
    )


def source_has(build: Build, kind: str, minimum: int) -> str:
    """How the ability words "the source has `minimum` `kind` counters": "one" for "a
    counter", "many" for a printed count. Raises when it says neither."""
    text = build.description.casefold()
    name = build.card_name.casefold()
    if name:
        for part in (name, name.split(",")[0]):
            text = text.replace(part, "~")
    counts = [rf"(?P<many>(?:{minimum}|at least {minimum}) or more|at least {minimum})"]
    if minimum < len(WORDS):
        word = WORDS[minimum]
        counts.append(rf"(?P<words>{word} or more|at least {word})")
    if minimum == 1:
        counts.append(r"(?P<one>an?)")
    counter = f"{re.escape(kind.casefold())} " if kind else ""
    for count in counts:
        has = re.search(
            rf"(?<![\w~])(?P<subject>it|~|this [a-z]+) has {count} {counter}counters? on "
            r"(?:it|him|her|them)\b",
            text,
        )
        there = re.search(
            rf"\bthere (?:are|is) {count} {counter}counters? on (?P<subject>it|~|this [a-z]+)\b",
            text,
        )
        found = has or there
        if found is None:
            continue
        if found["subject"] == "it":
            own_trigger = build.trigger_card in (None, {"type": "SelfRef"})
            if OTHERS.search(text[: found.start()]) or not own_trigger:
                raise Unsupported("HasCounters: unclear subject", f"{KIND}.subject")
        return "one" if found.groupdict().get("one") else "many"
    # A station line the engine's `LayerSpec::stationed` does not say.
    shape = "station" if re.match(r"\d+\+ \|", text) else "wording"
    raise Unsupported(f"HasCounters: unmatched {shape}", f"{KIND}.{shape}")


def has_counters(node: Node, build: Build) -> str:
    counters = Node(node.take("counters"), f"{KIND}.counters")
    form = counters.take("type")
    value: object = None
    if form == "OfType":
        value = counters.take("data")
        if not isinstance(value, str) or value not in counter_variants():
            raise Unsupported(f"HasCounters: counter {value!r}", f"{KIND}.counters")
    elif form != "Any":
        raise Unsupported(f"HasCounters: counters {form!r}", f"{KIND}.counters")
    counters.finish()
    if node.fields.get("maximum") is not None:
        raise Unsupported("HasCounters: a maximum", f"{KIND}.maximum")
    minimum = number(node.take("minimum"), 1)
    printed = str(value or "")
    printed = {"P1P1": "+1/+1", "M1M1": "-1/-1"}.get(printed, printed)
    wording = source_has(build, printed, minimum)
    variant = f"CounterKind::{counter_variants()[str(value)]}" if value else ""
    if wording == "one":
        matching = f"with_counter({variant})" if variant else "with_any_counter()"
        return f"Condition::Is(Objects::This, {matching})"
    if not variant:
        # `Amount::Counters` counts one kind.
        raise Unsupported("HasCounters: several of any kind", f"{KIND}.counters.Any")
    return (
        f"Condition::Compare(Amount::Counters(Objects::This, {variant}), "
        f"Comparison::AtLeast, Amount::Fixed({minimum}))"
    )


def station(value: object, build: Build) -> Ability:
    if value is not None or keyword_line("Station", build) != "Station":
        raise Unsupported("Station: unsupported shape", "keyword:Station")
    return Ability("Ability::station()")


def threshold(node: Node) -> int | None:
    """N of a static ability of the source that Phase gates on N or more charge counters."""
    condition = node.fields.get("condition")
    if tag(condition) != "HasCounters":
        return None
    fields = cast(Json, condition)
    minimum = fields.get("minimum")
    if (
        set(fields) != {"type", "counters", "minimum"}
        or fields["counters"] != {"type": "OfType", "data": "charge"}
        or type(minimum) is not int
        or not 0 < minimum <= 255
        or node.fields.get("mode") != "Continuous"
        or node.fields.get("affected") != {"type": "SelfRef"}
    ):
        return None
    return minimum


def modification_types(node: Node) -> list[object]:
    return [tag(entry) for entry in items(node.fields.get("modifications", []))]


def modifications(node: Node, build: Build) -> str:
    """The `Modification` list of a station symbol's static, read without its condition."""
    fields = {**node.fields, "condition": None}
    match = LAYER.search(statics.static(fields, build).builder)
    if match is None:
        raise Unsupported("station: not a layer", f"{KIND}.station")
    return match[1]


def station_symbols(
    nodes: list[Node], build: Build
) -> tuple[set[int], list[Ability]] | None:
    """Phase splits "N+ | [keywords]" with a P/T into the keywords and the creature it
    becomes (CR 721.2). Vellum says both in one `LayerSpec::stationed`."""
    if not station_symbol(build):
        return None
    keywords: dict[int, list[int]] = {}
    creatures: dict[int, list[int]] = {}
    for index, node in enumerate(nodes):
        minimum = threshold(node)
        if minimum is None:
            continue
        types = modification_types(node)
        if types and set(types) == {"AddKeyword"}:
            keywords.setdefault(minimum, []).append(index)
        elif types == ["AddType", "SetPower", "SetToughness"]:
            creatures.setdefault(minimum, []).append(index)
    if not keywords:
        return None
    # A Spacecraft with no creature symbol is rare enough that its absence reads as Phase
    # dropping it, which the rendered text would not show.
    if not creatures:
        raise Unsupported("station: no creature symbol", f"{KIND}.station.creature")
    consumed: set[int] = set()
    drafted: list[Ability] = []
    for minimum, lines in sorted(keywords.items()):
        creature = creatures.get(minimum, [])
        if len(lines) != 1 or len(creature) > 1:
            raise Unsupported("station: repeated symbol", f"{KIND}.station")
        description = str(nodes[lines[0]].fields.get("description") or "")
        if not description.startswith(f"{minimum}+ | "):
            raise Unsupported("station: unprinted symbol", f"{KIND}.station.wording")
        parts = [modifications(nodes[index], build) for index in [*creature, *lines]]
        drafted.append(
            Ability(
                f"Ability::static_ability(&LayerSpec::stationed::<{minimum}>"
                f"(&[{', '.join(parts)}]))"
            )
        )
        consumed.update([*creature, *lines])
    return consumed, drafted


CONDITIONS.register("HasCounters", has_counters)
KEYWORDS.register("Station", station)
STATIC_LISTS.add(station_symbols)

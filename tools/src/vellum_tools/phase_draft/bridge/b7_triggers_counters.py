"""Read Saga chapters, counter placement, Siege defeat, and Class level triggers."""

from __future__ import annotations

import re
from dataclasses import replace
from functools import cache

from ... import catalogs
from ..build import Ability, Build
from ..compose import ability
from ..node import Node, Unsupported, items, node_kind, number
from ..registry import CONSTRAINTS, TRIGGER_LISTS, TRIGGERS
from ..targets import filter_of
from ..triggers import triggered

CHAPTER_LINE: re.Pattern[str] = re.compile(r"([IVX]+(?:, [IVX]+)*) — .+")
ROMAN = {"I": 1, "V": 5, "X": 10}
PLACEMENT: re.Pattern[str] = re.compile(
    r"(?:When|Whenever) (?:one or more (?:(?P<plural>[a-z]+|[+-]1/[+-]1) )?"
    r"counters are|an? (?P<singular>[a-z]+|[+-]1/[+-]1) counter is)"
    r" put on (?P<subject>[^,]+), "
)
PLACEMENT_QUALIFIER: re.Pattern[str] = re.compile(
    r"\b(?:and|or|if|while|during|for the first time|one or more)\b"
)
# The pinned Phase release labels the intrinsic Siege trigger with an older rule number.
PHASE_SIEGE_RULE_NUMBER = "310.11b"
SIEGE_DESCRIPTION = (
    f"CR {PHASE_SIEGE_RULE_NUMBER}: When the last defense counter is removed from this Siege, "
    "exile it, then you may cast it transformed without paying its mana cost."
)
SPELL_DEFAULTS: dict[str, object] = {
    "kind": "Spell",
    "cost": None,
    "duration": None,
    "description": None,
    "target_prompt": None,
    "sorcery_speed": False,
    "condition": None,
    "optional_targeting": False,
    "forward_result": False,
}
SIEGE_EXECUTE: dict[str, object] = {
    **SPELL_DEFAULTS,
    "effect": {
        "type": "ChangeZone",
        "origin": "Battlefield",
        "destination": "Exile",
        "target": {"type": "SelfRef"},
        "owner_library": False,
        "enter_transformed": False,
        "under_your_control": False,
        "enter_tapped": False,
        "enters_attacking": False,
    },
    "sub_ability": {
        **SPELL_DEFAULTS,
        "effect": {
            "type": "CastFromZone",
            "target": {"type": "SelfRef"},
            "without_paying_mana_cost": True,
            "mode": "Cast",
            "cast_transformed": True,
        },
        "sub_ability": None,
        "optional": True,
    },
    "optional": False,
}


def defaults(node: Node, zones: list[str], *, optional: bool = False) -> None:
    node.expect("trigger_zones", zones, required=True)
    node.expect("origin", None)
    node.expect("destination", None)
    node.expect("phase", None)
    node.expect("optional", optional)
    node.expect("damage_kind", "Any")
    node.expect("secondary", False)
    node.expect("valid_target", None)
    node.expect("valid_source", None)


def intrinsic(node: Node) -> None:
    node.expect("constraint", None)
    node.expect("condition", None)


def chapter_number(counter_filter: object) -> int:
    counter = Node(counter_filter, "triggers:CounterAdded.counter_filter")
    counter.expect("counter_type", "lore", required=True)
    threshold = counter.take("threshold")
    try:
        chapter = number(threshold, least=1)
    except Unsupported as error:
        raise Unsupported(str(error), counter.field_kind("threshold")) from error
    counter.finish()
    return chapter


def chapter_body(node: Node) -> object:
    defaults(node, ["Battlefield"])
    node.expect("valid_card", {"type": "SelfRef"}, required=True)
    node.expect("batched", False)
    execute = node.take("execute")
    node.finish()
    return execute


def chapter_line(line: str) -> list[int]:
    match = CHAPTER_LINE.fullmatch(line)
    if not match:
        return []
    return [
        sum(
            (
                -value
                if index + 1 < len(symbol) and value < ROMAN[symbol[index + 1]]
                else value
            )
            for index, value in enumerate(map(ROMAN.__getitem__, symbol))
        )
        for symbol in match[1].split(", ")
    ]


def chapter_error(detail: str) -> Unsupported:
    return Unsupported(detail, "triggers:CounterAdded.chapters")


def saga_chapters(
    nodes: list[Node], build: Build
) -> tuple[set[int], list[Ability]] | None:
    """Match Phase's chapter numbers to their Oracle paragraphs and merge shared bodies."""
    chapters: dict[int, tuple[int, object]] = {}
    for index, source in enumerate(nodes):
        if source.fields.get("mode") != "CounterAdded" or not str(
            source.fields.get("description")
        ).startswith("Chapter "):
            continue
        node = Node(source.fields, "triggers:CounterAdded")
        node.take("mode")
        chapter = chapter_number(node.take("counter_filter"))
        node.expect("description", f"Chapter {chapter}", required=True)
        intrinsic(node)
        if chapter in chapters:
            raise chapter_error(f"Saga repeats chapter {chapter}")
        chapters[chapter] = (index, chapter_body(node))
    if not chapters:
        return None

    matched: set[int] = set()
    paragraphs: list[tuple[int, str, set[int], object, str]] = []
    for line_index, raw_line in enumerate(build.oracle_lines):
        line = raw_line.strip()
        numbers = chapter_line(line)
        if not numbers:
            continue
        first, last = numbers[0], numbers[-1]
        if numbers != list(range(first, last + 1)) or any(
            chapter not in chapters for chapter in numbers
        ):
            raise chapter_error(f"Unsupported Saga chapter paragraph {line!r}")
        indexes = {chapters[chapter][0] for chapter in numbers}
        execute = chapters[first][1]
        if indexes & matched or any(
            chapters[chapter][1] != execute for chapter in numbers
        ):
            raise chapter_error(f"Unmatched Saga chapter bodies for {line!r}")
        matched.update(indexes)
        builder = (
            f"Ability::chapter({first})"
            if first == last
            else f"Ability::chapters::<{first}, {last}>()"
        )
        paragraphs.append((line_index, line, indexes, execute, builder))
    if len(matched) != len(chapters):
        raise chapter_error("Phase's Saga chapters do not match the Oracle paragraphs")

    # The dispatcher emits one candidate per list reader. Keep a contiguous run of
    # readable paragraphs so an unsupported chapter cannot hide the clauses around it.
    consumed: set[int] = set()
    drafted: list[Ability] = []
    descriptions: list[str] = []
    rejection: Unsupported | None = None
    previous_line = -1
    for line_index, line, indexes, execute, builder in paragraphs:
        if descriptions and line_index != previous_line + 1:
            break
        mark, uses = build.mark(), set(build.uses)
        try:
            build.description = line
            expression = ability(execute, build, builder)
            if build.following:
                raise chapter_error("A chapter requires additional trigger wiring")
        except Unsupported as error:
            build.rollback(mark, uses)
            rejection = rejection or error
            if drafted:
                break
            continue
        consumed.update(indexes)
        previous_line = line_index
        descriptions.append(line)
        drafted.append(expression)
    if not drafted and rejection:
        raise rejection

    # The dispatcher joins these descriptions to match the candidate to Oracle text.
    for index in consumed:
        nodes[index].fields["description"] = ""
    for index, line in zip(sorted(consumed), descriptions):
        nodes[index].fields["description"] = line
    return consumed, drafted


@cache
def counter_names() -> set[str]:
    return {str(name) for name in items(catalogs.load()["counter_kinds"])}


def counter_kind(name: str | None) -> str:
    if name is None:
        return "None"
    if name not in counter_names():
        raise Unsupported(
            f"Unknown counter name {name!r}", "triggers:CounterAdded.description"
        )
    variant = {"+1/+1": "PlusOne", "-1/-1": "MinusOne"}.get(
        name, name[0].upper() + name[1:]
    )
    return f"Some(CounterKind::{variant})"


def subject(value: object, build: Build) -> str:
    node = Node(value, "valid_card")
    kind = node.take("type")
    if kind == "SelfRef":
        node.finish()
        return "vellum_card::Subject::This"
    if kind != "Typed":
        raise Unsupported(
            f"Unsupported counter subject {kind!r}", node_kind("valid_card", kind)
        )
    properties = items(node.take("properties", []))
    another = {"type": "Another"}
    node.fields["properties"] = [prop for prop in properties if prop != another]
    filter_expression = filter_of(node, build)
    node.finish()
    variant = "Another" if another in properties else "A"
    return f"vellum_card::Subject::{variant}({filter_expression})"


def validate_added(node: Node) -> None:
    node.path = "triggers:CounterAdded"
    counter_filter = node.fields.get("counter_filter")
    from .b13_events import is_named_counter, validate_counters

    if is_named_counter(counter_filter):
        validate_counters(node)
        return
    if counter_filter is not None:
        intrinsic(node)
        return
    # Phase can omit the intervening if for each permanent's first counter placement.
    match = PLACEMENT.match(str(node.fields.get("description")))
    if (
        match
        and match.string[match.end() :].startswith("if ")
        and node.fields.get("condition") is None
    ):
        raise Unsupported(
            "The counter placement trigger's intervening if is missing",
            node.field_kind("description"),
        )


def counter_added(node: Node, build: Build) -> list[Ability]:
    counter_filter = node.take("counter_filter")
    from .b13_events import counters_put, is_named_counter

    if is_named_counter(counter_filter):
        return counters_put(node, build, counter_filter)
    if counter_filter is not None:
        chapter = chapter_number(counter_filter)
        if build.description != f"Chapter {chapter}":
            raise Unsupported(
                "Unsupported chapter wording", node.field_kind("description")
            )
        if any(
            len(numbers) > 1 and chapter in numbers
            for line in build.oracle_lines
            if (numbers := chapter_line(line.strip()))
        ):
            raise chapter_error("A shared Saga paragraph needs the whole trigger list")
        return [ability(chapter_body(node), build, f"Ability::chapter({chapter})")]

    match = PLACEMENT.match(build.description)
    if not match or PLACEMENT_QUALIFIER.search(match["subject"]):
        raise Unsupported(
            "Unsupported counter placement wording", node.field_kind("description")
        )
    kind = counter_kind(match["plural"] or match["singular"])
    batched = match["singular"] is None
    optional = build.description[match.end() :].startswith("you may ")
    defaults(node, ["Battlefield"], optional=optional)
    node.expect("batched", batched)
    on = subject(node.take("valid_card"), build)
    batch = ".batched()" if batched else ""
    builder = (
        f"Ability::triggered(&const {{ Trigger::counters_put({kind}, {on}){batch} }})"
    )
    execute = node.take("execute")
    if not optional:
        return [ability(execute, build, builder)]
    # Phase repeats the same "you may" on the trigger and its effect.
    body = Node(execute, "ability")
    body.expect("optional", True, required=True)
    drafted = ability(body.fields, build, builder)
    return [replace(drafted, effects=(f"may(you(), &{drafted.effect_expression()})",))]


def validate_siege(node: Node) -> None:
    node.path = "triggers:CounterRemoved"
    intrinsic(node)


def counter_removed(node: Node, build: Build) -> list[Ability]:
    if build.description != SIEGE_DESCRIPTION:
        raise Unsupported(
            "Unsupported counter removal wording", node.field_kind("description")
        )
    defaults(node, [])
    node.expect("valid_card", {"type": "SelfRef"}, required=True)
    node.expect(
        "counter_filter", {"counter_type": "defense", "threshold": 0}, required=True
    )
    node.expect("batched", False)
    node.expect("execute", SIEGE_EXECUTE, required=True)
    return [Ability("Ability::siege()")]


def only_once(node: Node, build: Build, expression: str) -> str:
    node.expect("type", "OncePerTurn")
    node.finish()
    if not build.description.endswith(" This ability triggers only once each turn."):
        raise Unsupported(
            "The once-per-turn limit must end the trigger's description",
            "constraint:OncePerTurn:only-once",
        )
    return f"{expression}.triggers_once_each_turn()"


def class_level(node: Node) -> int:
    node.expect("type", "AtClassLevel", required=True)
    level = node.take("level")
    node.finish()
    try:
        return number(level, least=2)
    except Unsupported as error:
        raise Unsupported(str(error), node.field_kind("level")) from error


def level_builder(level: int) -> str:
    return f"Ability::becomes_class_level::<{level}>()"


def validate_class_level(node: Node) -> None:
    node.path = "triggers:ClassLevelGained"
    heading = node.fields.get("description")
    level = class_level(Node(node.fields.get("constraint"), "constraint:AtClassLevel"))
    if heading != f"When this Class becomes level {level}":
        raise Unsupported(
            "Unsupported Class trigger wording", node.field_kind("description")
        )
    node.expect("condition", None)


def class_level_gained(node: Node, build: Build) -> list[Ability]:
    defaults(node, ["Battlefield"])
    node.expect("valid_card", {"type": "SelfRef"}, required=True)
    node.expect("batched", False)
    # The validator checked that the title ends in the level in the constraint.
    level = int(build.description.rsplit(" ", 1)[1])
    return [ability(node.take("execute"), build, level_builder(level))]


def at_class_level(node: Node, build: Build, expression: str) -> str:
    level = class_level(node)
    if expression == level_builder(level):
        return expression
    return f"{expression}.at_class_level({level})"


def class_level_paragraph(
    nodes: list[Node], build: Build
) -> tuple[set[int], list[Ability]] | None:
    """Match the level-gained trigger to its paragraph. Phase keeps only the heading."""
    for index, node in enumerate(nodes):
        if node.fields.get("mode") != "ClassLevelGained":
            continue
        heading = node.fields.get("description")
        lines = [line for line in build.oracle_lines if line.startswith(f"{heading}, ")]
        if len(lines) != 1:
            raise Unsupported(
                "Could not match the Class level trigger to one Oracle paragraph",
                "triggers:ClassLevelGained.description",
            )
        drafted = triggered(node.fields, build)
        node.fields["description"] = lines[0]
        return {index}, [drafted]
    return None


TRIGGERS.register("CounterAdded", counter_added, validate=validate_added)
TRIGGERS.register("CounterRemoved", counter_removed, validate=validate_siege)
TRIGGERS.register("ClassLevelGained", class_level_gained, validate=validate_class_level)
CONSTRAINTS.register("OncePerTurn:only-once", only_once)
CONSTRAINTS.register("AtClassLevel", at_class_level)
TRIGGER_LISTS.add(saga_chapters)
TRIGGER_LISTS.add(class_level_paragraph)

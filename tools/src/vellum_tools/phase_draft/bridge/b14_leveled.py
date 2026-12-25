"""Levelers, Classes and Cases: the parts of a card whose words stand under a level
symbol, a level bar or a Case keyword.

`read` takes a face's level bands, level bars and solved abilities out of its entry, before
the rest of it is read, and reads each against its own Oracle lines. It also registers the
level up keyword, a Case's "To solve" and the activation limit "Solved —" puts on an
activated ability. A part whose lines are not each matched by one Phase node is refused:
no line is dropped or guessed.
"""

from __future__ import annotations

import copy
import re
from collections.abc import Callable
from dataclasses import replace
from typing import TYPE_CHECKING, cast

from ... import clause_text, render_diff
from ..amounts import condition
from ..build import Ability, Build
from ..compose import ability, replacement
from ..costs import mana_cost
from ..node import Json, Node, Unsupported, items, number, tag
from ..registry import CARD_FIELDS, KEYWORDS, MODIFICATIONS, RESTRICTIONS
from ..statics import hoisted, static, union
from ..triggers import abilities as triggered
from .b13_protection import PREFIX, quality

if TYPE_CHECKING:
    from ...draft_reading import Reading

BAND: re.Pattern[str] = re.compile(r"LEVEL (?P<low>\d+)(?:-(?P<high>\d+)|\+)")
POWER_TOUGHNESS: re.Pattern[str] = re.compile(r"(?P<power>\d+)/(?P<toughness>\d+)")
BAR: re.Pattern[str] = re.compile(r"(?P<cost>(?:\{[^}]+\})+): Level (?P<level>\d)")
ADD_KEYWORDS: re.Pattern[str] = re.compile(r"Modification::AddKeywords\((.+)\)")
SOLVED: str = "Solved — "
TO_SOLVE: str = "To solve — "
# The end step trigger Phase adds to every Case, which `Ability::to_solve` says.
SOLVE: Json = {"type": "SolveCase"}
LISTS: tuple[str, ...] = ("abilities", "triggers", "static_abilities", "replacements")


def refuse(error: Unsupported) -> list[Ability]:
    raise error


def reject(reading: Reading, text: str, detail: str, kind: str) -> None:
    error = Unsupported(detail, kind)
    reading.attempt(text, lambda: refuse(error))


def said(line: str, node: object, build: Build, field: str = "") -> bool:
    """Whether a node's description is this Oracle line."""
    if not isinstance(node, dict):
        return False
    description = cast(Json, node).get("description")
    if not isinstance(description, str):
        return False
    name = build.card_name
    context = render_diff.context_of(name, [name], False)
    return clause_text.same(
        render_diff.normalize(line, context),
        render_diff.normalize(
            render_diff.strip_reminder_text(description, context), context
        ),
        name,
        clause_text.excludes_self(field, node),
    )


def without(node: Json, *fields: str) -> Json:
    return {key: value for key, value in node.items() if key not in fields}


def listed(entry: Json, field: str) -> list[object]:
    value = entry.get(field)
    return list(cast(list[object], value)) if isinstance(value, list) else []


def one(field: str, node: Json, line: str, build: Build) -> list[Ability]:
    """The abilities of one node of the list `field`, whose words are `line`."""
    node = copy.deepcopy(node)
    build.description = line
    if field == "triggers":
        return triggered(node, build)
    if field == "static_abilities":
        return [static(node, build)]
    if field == "replacements":
        return [replacement(node, build)]
    node.pop("description", None)
    return [ability(node, build)]


# Level up and level symbols.


def level_up(value: object, build: Build) -> Ability:
    """ "Level up [cost]" (CR 702.87a)."""
    cost: str = mana_cost(value)
    lines = [line for line in build.oracle_lines if line.startswith("Level up ")]
    if len(lines) != 1:
        raise Unsupported("LevelUp: not one Oracle line", "keyword:LevelUp.line")
    build.description = lines[0]

    def spelled_out(field: str, node: Json) -> bool:
        effect = node.get("effect")
        paid = node.get("cost")
        return (
            field == "abilities"
            and node.get("activation_restrictions") == [{"type": "AsSorcery"}]
            and isinstance(effect, dict)
            and cast(Json, effect).get("type") == "PutCounter"
            and cast(Json, effect).get("counter_type") == "level"
            and cast(Json, effect).get("target") == {"type": "SelfRef"}
            and cast(Json, effect).get("count") == {"type": "Fixed", "value": 1}
            and isinstance(paid, dict)
            and cast(Json, paid).get("type") == "Mana"
            and mana_cost(cast(Json, paid).get("cost")) == cost
        )

    build.drops.append(spelled_out)
    return Ability(f"Ability::level_up(Cost::mana({cost}))")


def bands(lines: list[str]) -> list[tuple[int, int | None, list[str]]]:
    """Each level symbol's range and its Oracle lines, the symbol's own first."""
    found: list[tuple[int, int | None, list[str]]] = []
    for line in lines:
        if symbol := BAND.fullmatch(line):
            high = symbol["high"]
            found.append((int(symbol["low"]), int(high) if high else None, [line]))
        elif found and line:
            found[-1][2].append(line)
    return found


def level_condition(low: int, high: int | None) -> Json:
    value: Json = {
        "type": "HasCounters",
        "counters": {"type": "OfType", "data": "level"},
        "minimum": low,
    }
    if high is not None:
        value["maximum"] = high
    return value


def level_range(low: int, high: int | None) -> Json:
    data: Json = {"minimum": low}
    if high is not None:
        data["maximum"] = high
    return {"type": "LevelCounterRange", "data": data}


def own_symbol(node: Json) -> bool:
    """Whether a static ability is the symbol's own power, toughness and keywords."""
    return node.get("affected") == {"type": "SelfRef"} and node.get("mode") == (
        "Continuous"
    )


def band_nodes(
    entry: Json, low: int, high: int | None
) -> tuple[list[Json], list[tuple[str, int, Json]]]:
    """The band's own static abilities, and its other nodes by list and index with the
    mark of the band taken off."""
    symbols: list[Json] = []
    others: list[tuple[str, int, Json]] = []
    for field in LISTS:
        for index, raw in enumerate(listed(entry, field)):
            if not isinstance(raw, dict):
                continue
            node = cast(Json, raw)
            if field == "abilities":
                if node.get("activation_restrictions") == [level_range(low, high)]:
                    others.append(
                        (field, index, without(node, "activation_restrictions"))
                    )
            elif node.get("condition") == level_condition(low, high):
                if field == "static_abilities" and own_symbol(node):
                    symbols.append(node)
                    others.append((field, index, {}))
                else:
                    others.append((field, index, {**node, "condition": None}))
            elif split := beside(node, level_condition(low, high)):
                others.append((field, index, split))
    return symbols, others


def beside(node: Json, mark: Json) -> Json | None:
    """A node whose condition is `mark` and one more, with the other condition alone."""
    test = node.get("condition")
    if not isinstance(test, dict) or tag(cast(Json, test)) != "And":
        return None
    parts = cast(Json, test).get("conditions")
    if not isinstance(parts, list):
        return None
    rest = [part for part in cast(list[object], parts) if part != mark]
    if len(cast(list[object], parts)) != 2 or len(rest) != 1:
        return None
    return {**node, "condition": rest[0]}


def symbol_parts(
    symbols: list[Json], power: int, toughness: int, build: Build
) -> list[tuple[str, str]]:
    """The keywords a band's own static ability adds, each with its modification."""
    if len(symbols) != 1:
        raise Unsupported("level symbol: not one static", "leveler:band.statics")
    modifications = items(symbols[0].get("modifications"))
    if modifications[:2] != [
        {"type": "SetPower", "value": power},
        {"type": "SetToughness", "value": toughness},
    ]:
        raise Unsupported(
            "level symbol: power and toughness differ", "leveler:band.modifications"
        )
    found: list[tuple[str, str]] = []
    for raw in modifications[2:]:
        node = Node(raw, "modifications")
        kind = node.take("type")
        if kind != "AddKeyword":
            raise Unsupported(
                f"level symbol: {kind!r}", "leveler:band.modifications." + str(kind)
            )
        keyword = node.fields.get("keyword")
        text = MODIFICATIONS.reader(kind)(node, build)
        node.finish()
        if isinstance(keyword, dict) and set(keyword) == {"Protection"}:
            spelled = PREFIX + quality(keyword["Protection"])
        else:
            spelled = re.sub(r"(?<!^)(?=[A-Z])", " ", str(keyword)).lower()
        found.append((spelled, text))
    return found


def band(
    entry: Json,
    low: int,
    high: int | None,
    lines: list[str],
    build: Build,
) -> str:
    """The `LayerSpec` static ability of one level symbol."""
    printed = POWER_TOUGHNESS.fullmatch(lines[1]) if len(lines) > 1 else None
    if printed is None:
        raise Unsupported("level symbol: no power and toughness", "leveler:band.pt")
    power, toughness = int(printed["power"]), int(printed["toughness"])
    symbols, others = band_nodes(entry, low, high)
    keywords = symbol_parts(symbols, power, toughness, build)
    others = [found for found in others if found[2]]
    modifications = [
        f"Modification::SetBasePt(&Amount::Fixed({power}), &Amount::Fixed({toughness}))"
    ]
    for line in lines[2:]:
        words = line.lower().split(", ")
        spelled = [keyword for keyword, _ in keywords[: len(words)]]
        if keywords and words == spelled:
            flags: list[str] = []
            protections: list[str] = []
            for _, text in keywords[: len(words)]:
                if text.startswith("Modification::AddProtection("):
                    protections.append(text)
                    continue
                match = ADD_KEYWORDS.fullmatch(text)
                if match is None:
                    raise Unsupported(
                        "level symbol: a keyword that is no flag",
                        "leveler:band.keyword",
                    )
                flags.append(match[1])
            if flags:
                modifications.append(f"Modification::AddKeywords({union(flags)})")
            modifications.extend(protections)
            del keywords[: len(words)]
            continue
        matches = [found for found in others if said(line, found[2], build, found[0])]
        if len(matches) != 1:
            raise Unsupported(
                f"level symbol: {len(matches)} nodes say {line!r}", "leveler:band.line"
            )
        field, _, node = matches[0]
        others.remove(matches[0])

        def granted(field: str = field, node: Json = node, line: str = line) -> Ability:
            found = one(field, node, line, build)
            if len(found) != 1 or build.following:
                raise Unsupported(
                    "level symbol: a line of several abilities", "leveler:band.several"
                )
            return found[0]

        modifications.append(hoisted(build, granted))
    if keywords or others:
        raise Unsupported("level symbol: a node no line says", "leveler:band.unsaid")
    spec = f"leveled::<{low}, {high}>" if high is not None else f"leveled_from::<{low}>"
    listed_modifications = ", ".join(modifications)
    return f"Ability::static_ability(&LayerSpec::{spec}(&[{listed_modifications}]))"


def leveler(entry: Json, reading: Reading) -> Json:
    build = reading.build
    found = bands(build.oracle_lines)
    taken: set[tuple[str, int]] = set()
    for low, high, lines in found:
        _, others = band_nodes(entry, low, high)
        taken.update((field, index) for field, index, _ in others)
        reading.attempt(
            "\n".join(lines),
            lambda low=low, high=high, lines=lines: [
                Ability(band(entry, low, high, lines, build))
            ],
        )
    result = dict(entry)
    for field in LISTS:
        if field in entry:
            result[field] = [
                raw
                for index, raw in enumerate(listed(entry, field))
                if (field, index) not in taken
            ]
    return result


# Class level bars.


def bar(node: object, lines: list[str]) -> tuple[str, str] | None:
    """The line and builder of the ability of a Class level bar."""
    if not isinstance(node, dict):
        return None
    fields = cast(Json, node)
    effect = fields.get("effect")
    if not isinstance(effect, dict) or tag(cast(Json, effect)) != "SetClassLevel":
        return None
    body = Node(copy.deepcopy(fields), "ability")
    body.expect("kind", "Activated", required=True)
    code = Node(body.take("effect"), "effect:SetClassLevel")
    code.expect("type", "SetClassLevel", required=True)
    level = number(code.take("level"), 2)
    code.finish()
    body.expect(
        "activation_restrictions",
        [{"type": "AsSorcery"}, {"type": "ClassLevelIs", "data": {"level": level - 1}}],
        required=True,
    )
    paid = Node(body.take("cost"), "cost")
    paid.expect("type", "Mana", required=True)
    cost = mana_cost(paid.take("cost"))
    paid.finish()
    description = body.take("description")
    for key in ("duration", "sub_ability", "target_prompt", "condition"):
        body.expect(key, None)
    for key in ("optional_targeting", "optional", "forward_result"):
        body.expect(key, False)
    body.expect("sorcery_speed", False)
    body.finish()
    for line in lines:
        printed = BAR.fullmatch(line)
        if line == description and printed and int(printed["level"]) == level:
            return line, f"Ability::level({level}, Cost::mana({cost}))"
    raise Unsupported("level bar: no Oracle line", "effect:SetClassLevel.line")


def gated_and_more(node: Json) -> tuple[int, Json] | None:
    """A node whose condition is a Class level and one more, as the level and the node
    with the other condition alone."""
    test = node.get("condition")
    if not isinstance(test, dict) or tag(cast(Json, test)) != "And":
        return None
    for part in listed(cast(Json, test), "conditions"):
        if not isinstance(part, dict):
            continue
        level = cast(Json, part).get("level")
        if part != {"type": "ClassLevelGE", "level": level}:
            continue
        rest = beside(node, cast(Json, part))
        if rest is not None and type(level) is int and level >= 2:
            return level, rest
    return None


def named(entry: Json, word: str) -> Json:
    """The entry with each description calling its own object "this Class" or "this
    Case", as the Oracle text does, where Phase writes "~"."""
    result = dict(entry)
    for field in LISTS:
        if field not in entry:
            continue
        nodes: list[object] = []
        for raw in listed(entry, field):
            node = cast(Json, raw) if isinstance(raw, dict) else None
            text = node.get("description") if node is not None else None
            if node is not None and isinstance(text, str):
                nodes.append({**node, "description": text.replace("~", f"this {word}")})
            else:
                nodes.append(raw)
        result[field] = nodes
    return result


def marked_level(node: Json) -> object:
    """The Class level a node says it needs, or 1 when it says none."""
    test = node.get("condition")
    if isinstance(test, dict):
        fields = cast(Json, test)
        parts = listed(fields, "conditions") if tag(fields) == "And" else [fields]
        for part in parts:
            if isinstance(part, dict) and tag(cast(Json, part)) == "ClassLevelGE":
                return cast(Json, part).get("level")
    limit = node.get("constraint")
    if isinstance(limit, dict) and tag(cast(Json, limit)) == "AtClassLevel":
        return cast(Json, limit).get("level")
    return 1


def misplaced(node: object, build: Build) -> str | None:
    """The line of a node whose level is not that of the bar it is printed under: Phase
    dropped the level, and the ability would be drafted as one of another level."""
    if not isinstance(node, dict) or bar(cast(Json, node), build.oracle_lines):
        return None
    level = 1
    levels: list[tuple[str, int]] = []
    for line in build.oracle_lines:
        if printed := BAR.fullmatch(line):
            level = int(printed["level"])
        elif said(line, cast(Json, node), build):
            levels.append((line, level))
    if not levels or marked_level(cast(Json, node)) in [n for _, n in levels]:
        return None
    return levels[0][0]


def class_card(entry: Json, reading: Reading) -> Json:
    build = reading.build
    result = named(entry, "Class")
    kept: list[object] = []
    for raw in listed(result, "abilities"):
        try:
            found = bar(raw, build.oracle_lines)
        except Unsupported as error:
            reading.attempt("", lambda error=error: refuse(error))
            continue
        if found is None:
            kept.append(raw)
        else:
            line, builder = found
            reading.attempt(line, lambda builder=builder: [Ability(builder)])
    result["abilities"] = kept
    for field in LISTS:
        placed: list[object] = []
        for raw in listed(result, field):
            line = misplaced(raw, build)
            if line is None:
                placed.append(raw)
            else:
                reject(
                    reading,
                    line,
                    "level bar: the ability does not say its level",
                    "effect:SetClassLevel.level",
                )
        if field in result:
            result[field] = placed
    triggers: list[object] = []
    for raw in listed(result, "triggers"):
        split = gated_and_more(cast(Json, raw)) if isinstance(raw, dict) else None
        if split is None:
            triggers.append(raw)
            continue
        level, rest = split
        description = str(rest.get("description"))
        reading.attempt(
            description,
            lambda level=level, rest=rest, description=description: [
                replace(drafted, builder=f"{drafted.builder}.at_class_level({level})")
                for drafted in one("triggers", rest, description, build)
            ],
        )
    result["triggers"] = triggers
    return result


# Cases.


def to_solve(value: object, build: Build) -> list[tuple[str, Ability]]:
    """ "To solve — [condition]" (CR 702.169b)."""
    node = Node(value, "card.solve_condition")
    node.expect("type", "Condition", required=True)
    test = node.take("condition")
    node.finish()
    lines = [line for line in build.oracle_lines if line.startswith(TO_SOLVE)]
    if len(lines) != 1:
        raise Unsupported("To solve: not one Oracle line", "card.solve_condition.line")
    return [(lines[0], Ability(f"Ability::to_solve(&{condition(test, build)})"))]


def solved(node: Node, expression: str) -> str:
    """ "Solved — [activated ability]", which Phase writes as an activation limit."""
    node.take("type")
    return f"{expression}.solved()"


def solving(raw: object) -> bool:
    """Whether a node is the trigger that solves a Case."""
    if not isinstance(raw, dict):
        return False
    node = cast(Json, raw)
    execute = node.get("execute")
    return (
        node.get("mode") == "Phase"
        and node.get("phase") == "End"
        and node.get("condition") == {"type": "SolveConditionMet"}
        and isinstance(execute, dict)
        and cast(Json, execute).get("effect") == SOLVE
    )


def case_card(entry: Json, reading: Reading) -> Json:
    build = reading.build
    result = named(entry, "Case")
    if isinstance(entry.get("solve_condition"), dict):
        result["triggers"] = [
            raw for raw in listed(result, "triggers") if not solving(raw)
        ]
    for line in build.oracle_lines:
        if not line.startswith(SOLVED):
            continue
        words = line.removeprefix(SOLVED)
        matches: list[tuple[str, Json]] = []
        for field in LISTS:
            for raw in listed(result, field):
                if not isinstance(raw, dict):
                    continue
                node = cast(Json, raw)
                text = str(node.get("description") or "").removeprefix(SOLVED)
                plain = {**node, "description": text}
                if said(words, plain, build, field):
                    matches.append((field, node))
        # An activated ability carries its own mark (`solved`), so it is read with the
        # others. An ability with no node of its own stays for the rejection of its line.
        if len(matches) != 1 or matches[0][0] == "abilities":
            continue
        field, node = matches[0]
        result[field] = [raw for raw in listed(result, field) if raw is not node]
        plain = {**node, "description": words}
        reading.attempt(
            line,
            lambda field=field, plain=plain, words=words: [
                replace(drafted, builder=f"{drafted.builder}.solved()")
                for drafted in one(field, plain, words, build)
            ],
        )
    return result


def subtypes(entry: Json) -> list[object]:
    card_type = entry.get("card_type")
    if not isinstance(card_type, dict):
        return []
    return listed(cast(Json, card_type), "subtypes")


def read(entry: Json, reading: Reading) -> Json:
    """Reads a face's leveled parts into `reading` and returns the entry without them.
    A face that has none is returned as is."""
    cards: tuple[tuple[bool, Callable[[Json, Reading], Json]], ...] = (
        (any(map(BAND.fullmatch, reading.build.oracle_lines)), leveler),
        ("Class" in subtypes(entry), class_card),
        ("Case" in subtypes(entry), case_card),
    )
    for applies, reader in cards:
        if applies:
            entry = reader(entry, reading)
    return entry


KEYWORDS.register("LevelUp", level_up)
CARD_FIELDS.register("solve_condition", to_solve)
RESTRICTIONS.register("IsSolved", solved)

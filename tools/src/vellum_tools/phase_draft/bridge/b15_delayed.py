"""Delayed triggered abilities about an object the ability used (CR 603.7c), beyond the ones
`b13_delayed` and `b14_delayed` read.

- "Destroy that creature at end of combat" of a block trigger that names the other
  creature: `delay_with` carries `Objects::TriggeredOn`.
- "Sacrifice it at the beginning of the next end step" after an instruction that only
  changed the object ("It gains haste", "Untap it"): `delay_with` carries what the
  instruction before that one acted on.
- A delayed instruction after a sentence with a duration, whose own sentence says none.
- "You may exile it. When you do, ...": "it" is the trigger's object, when the sentences
  after the first never name it again.
- A timing inside an ability that the text grants in quotes is not a delayed one.
"""

from __future__ import annotations

import dataclasses
import json
import re
from typing import cast

from ..build import Build
from ..delayed import CARRIED, TIMINGS, later_timings
from ..node import Json, Node, tag
from ..registry import EFFECTS, Reader
from . import b13_delayed, b14_delayed
from .b13_later import CHAIN as LATER_LINKS

KIND = "CreateDelayedTrigger"
# The trigger modes whose "that creature" may be the other creature of a block.
BLOCK_MODES = ("Blocks", "BecomesBlocked", "BlocksOrBecomesBlocked")
OTHER_CREATURE: re.Pattern[str] = re.compile(
    r"^(?:When|Whenever) [^,]*?\b(?:blocks|becomes blocked by) an? (?P<what>[^,]+), "
    r"(?P<effect>.+)$"
)
# Instructions that change an object and leave it where it is.
CHANGES = ("GenericEffect", "Pump", "SetTapState", "Tap", "Untap")
# Whom the last `GenericEffect` with no target of its own affects.
AFFECTED = "generic_affected"
LASTING: re.Pattern[str] = re.compile(r"\buntil\b|\bfor as long as\b|\bthis turn\b")
QUOTED: re.Pattern[str] = re.compile(r'"[^"]*"')
NAMES_IT: re.Pattern[str] = re.compile(
    r"\bit\b|\bthat (?:creature|card|permanent|artifact|enchantment|land)\b",
    re.IGNORECASE,
)
SENTENCE: re.Pattern[str] = re.compile(r"(?<=\.)\s+")


def unquoted(description: str, raw: object) -> str:
    """`description` without the abilities it grants in quotes, when Phase has a
    `GrantTrigger` for each of them that says a timing."""
    timed = [text for text in QUOTED.findall(description) if later_timings(text)]
    if not timed or json.dumps(raw).count('"GrantTrigger"') < len(timed):
        return description
    return QUOTED.sub('""', description)


def before_later(effect: str, build: Build) -> str | None:
    """The first sentence of a trigger's effect, when the trigger's object is named there
    and nowhere after it, so that an "it" read before any instruction is that sentence's.
    """
    first, *rest = SENTENCE.split(effect)
    later = re.compile(r"\bat the (?:beginning|end) of\b|\bwhen(?:ever)?\b", re.I)
    if (
        build.links
        or not rest
        or later.search(first)
        or not NAMES_IT.search(first)
        or NAMES_IT.search(" ".join(rest))
    ):
        return None
    return first


def the_other_creature(effect: Json, build: Build) -> bool:
    found = OTHER_CREATURE.match(build.description)
    if (
        build.trigger_mode not in BLOCK_MODES
        or build.links
        or build.targets
        or found is None
        or tag(effect.get("target")) not in ("ParentTarget", "TriggeringSource")
    ):
        return False
    nouns = ["creature"]
    if re.fullmatch(r"[A-Z][a-z]+", found["what"]):
        nouns.append(found["what"])
    said = [rf"\bthat {noun}\b(?!'s)" for noun in nouns]
    said.append(r"\bthe other creature\b(?!'s)")
    return any(re.search(words, found["effect"]) for words in said)


def affected_of(entries: object) -> str:
    """The one tag that every entry of `static_abilities` affects, or ""."""
    if not isinstance(entries, list):
        return ""
    found = {tag(cast(Json, e).get("affected")) for e in cast(list[object], entries)}
    return str(found.pop() or "") if len(found) == 1 else ""


def affected_in(links: object) -> str:
    """`affected_of` the last `GenericEffect` among the raw links `b13_later` keeps."""
    found = ""
    for link in cast(list[object], links) if isinstance(links, list) else []:
        effect = cast(Json, link).get("effect") if isinstance(link, dict) else None
        if isinstance(effect, dict) and tag(effect) == "GenericEffect":
            found = affected_of(cast(Json, effect).get("static_abilities"))
    return found


def changed_object(effect: Json, build: Build) -> str | None:
    """What "it" names after instructions that only changed it."""
    if tag(effect.get("target")) != "ParentTarget" or not build.links:
        return None
    links = list(build.links)
    # A grant with no target says whom it affects in its static abilities.
    kind, acted_on, _ = links[-1]
    if (kind, acted_on) == ("GenericEffect", ""):
        noted = build.noted.get(AFFECTED) or affected_in(build.noted.get(LATER_LINKS))
        links[-1] = (kind, str(noted or ""), "")
    if links == [("GenericEffect", "SelfRef", "")]:
        return "this()"
    changes = 0
    while links and links[-1][0] in CHANGES and links[-1][1] == "ParentTarget":
        links.pop()
        changes += 1
    if not changes or not links:
        return None
    kind, _, destination = links[-1]
    if kind == "GainControl" and len(build.targets) == 1 and not build.moved:
        return "target()"
    if kind == "ChangeZone" and destination == "Battlefield":
        return "those()"
    return None


def replaced(value: object, names: tuple[str, ...]) -> object:
    if isinstance(value, dict):
        node = cast(Json, value)
        if tag(node) in names and set(node) == {"type"}:
            return {"type": b14_delayed.CARRIED_TARGET}
        return {key: replaced(item, names) for key, item in node.items()}
    if isinstance(value, list):
        return [replaced(item, names) for item in cast(list[object], value)]
    return value


def carrying(node: Node, build: Build) -> str | None:
    """A delayed ability at a step about the other creature of a block, or about an object
    that the instructions before only changed."""
    raw, nested = node.fields.get("condition"), node.fields.get("effect")
    if not isinstance(raw, dict) or not isinstance(nested, dict):
        return None
    condition = cast(Json, raw)
    kind, phase = condition.get("type"), condition.get("phase")
    worded = {
        TIMINGS[phrase][2]
        for phrase in later_timings(build.description)
        if TIMINGS.get(phrase, ("", "", ""))[:2] == (kind, phase)
    }
    effect = cast(Json, nested).get("effect")
    if (
        condition != {"type": "AtNextPhase", "phase": phase}
        or len(worded) != 1
        or not isinstance(effect, dict)
    ):
        return None
    effect = cast(Json, effect)
    if the_other_creature(effect, build):
        # A player sacrifices only what they control, and this creature is another's.
        if effect.get("type") == "Sacrifice":
            return None
        carried, names = "Objects::TriggeredOn", ("ParentTarget", "TriggeringSource")
    else:
        found = changed_object(effect, build)
        if found is None:
            return None
        carried, names = found, ("ParentTarget",)
    instruction = b13_delayed.one_instruction(nested)
    changed = replaced(nested, names)
    if CARRIED.search(json.dumps(changed)):
        return None
    plain = instruction is not None and b13_delayed.acts_on_it(instruction)
    node.take("condition")
    node.take("effect")
    node.take("uses_tracked_set")
    if plain:
        assert instruction is not None
        drafted = b13_delayed.Ability("", (b13_delayed.on_it(instruction, build),), ())
    else:
        drafted = b13_delayed.read_later(changed, build)
        if drafted.targets or not any("carried_object()" in e for e in drafted.effects):
            raise b14_delayed.reject(
                f"{KIND}.effect@carried", "the object is not acted on"
            )
    return b13_delayed.listed(
        worded.pop(), drafted, build, f"delay_with({{}}, {carried})"
    )


def own_sentence_lasts(build: Build) -> bool:
    """Whether the sentence that says the delayed timing also says a duration."""
    return any(
        later_timings(sentence) and LASTING.search(sentence.lower())
        for sentence in SENTENCE.split(build.description)
    )


_generic: Reader = EFFECTS.reader("GenericEffect")


def generic_effect(code: Node, build: Build) -> str:
    build.noted[AFFECTED] = affected_of(code.fields.get("static_abilities"))
    return _generic(code, build)


before: Reader = EFFECTS.reader(KIND)


def create_delayed(node: Node, build: Build) -> str:
    scope = build.scope
    # An earlier sentence's duration says nothing of when the delayed ability acts.
    if scope.duration is not None and later_timings(build.description):
        if not own_sentence_lasts(build):
            build.scope = dataclasses.replace(scope, duration=None)
    try:
        drafted = carrying(node, build)
        return before(node, build) if drafted is None else drafted
    finally:
        build.scope = scope


EFFECTS.readers[KIND] = create_delayed
EFFECTS.readers["GenericEffect"] = generic_effect

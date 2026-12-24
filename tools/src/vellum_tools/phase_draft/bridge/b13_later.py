"""What a later instruction calls "it", "that creature" or "those creatures".

Phase writes the word as `ParentTarget` or `TrackedSet` and `b1_damage_trigger` and
`amounts` read it only where the words cannot mean anything else by their own tests. This
module reads three more shapes, and leaves every other one rejected:

- One target, and the text's "if" sentences are about that target or about "you" and the
  spell ("Target creature gets +2/+2. If it's an artifact creature, it gains
  indestructible."), or its "its controller" only says whose untap step is skipped ("That
  creature doesn't untap during its controller's next untap step."). It is `target()`.
- After an instruction on every permanent of a filter, "them" is that filter again. It is
  not `Objects::Those`: untapping reports only the permanents that were tapped, so
  "They gain hexproof" would miss the others.
- After an instruction on this permanent, "it" is this permanent ("This creature gains
  indestructible until end of turn. Tap it.").

The earlier instructions are read from the raw chain, which a `FOLDS` reader that folds
nothing notes on the `Build`.
"""

from __future__ import annotations

import re
from typing import cast

from ..build import Build, Target
from ..node import Json, Node, Unsupported, items, tag
from ..registry import FOLDS, TARGETS, TargetReader
from ..statics import effect_objects
from ..target_counts import TargetCounts
from . import b1_damage_trigger as _damage_trigger

# The imports above register the readers that this module wraps.
_REGISTERED: tuple[object, ...] = (_damage_trigger,)

CHAIN = "later.chain"
TEXT = "later.text"
# Instructions that act on every permanent of their `target` filter and move none.
ON_ALL: frozenset[str] = frozenset(
    {"PumpAll", "PutCounterAll", "DamageAll", "TapAll", "UntapAll"}
)
TAPPING: frozenset[str] = frozenset(
    {"SetTapState", "Tap", "Untap", "TapAll", "UntapAll"}
)
# Filter properties that no instruction between the two can change. `Tapped` is checked
# against the instructions that tap or untap.
STEADY: frozenset[str] = frozenset({"Another", "WithKeyword", "Tapped"})
# Words that change what "it" can be: a replaced event, or a second object to name.
CHANGES_IT: re.Pattern[str] = re.compile(r"\b(?:would|instead)\b", re.I)
UNTAP_OWNER: re.Pattern[str] = re.compile(
    r"\bdoes(?:n't| not) untap during its controller's (?:next )?untap step\b", re.I
)
PLAYER_OF_IT: re.Pattern[str] = re.compile(
    r"\b(?:its|their|that [\w -]+?['\u2019]s) (?:controller|owner)\b", re.I
)
REFERENCE: re.Pattern[str] = re.compile(r"\b(?:it|it's|them|that \w+)\b", re.I)
# "If" clauses that bring in no object that "it" could mean: they are about the target
# itself, about "you", about how the spell was paid, or about the "may" before them.
SAFE_IF: re.Pattern[str] = re.compile(
    r"\bif (?:"
    r"(?:it|it's|that creature|that creature's \w+|that permanent) (?!would)"
    r"|this spell was kicked\b"
    r"|mana from a Treasure was spent\b"
    r"|you (?:control|gained life)\b"
    r"|you do\b"
    r"|creatures you control have\b"
    r")",
    re.I,
)
IF: re.Pattern[str] = re.compile(r"\bif\b(?! able\b)", re.I)


def note_chain(nodes: list[Node], build: Build) -> str | None:
    """Notes the whole chain and its Oracle text, and folds nothing."""
    build.noted[CHAIN] = [dict(node.fields) for node in nodes]
    build.noted[TEXT] = build.description
    return None


def reject(gap: str) -> Unsupported:
    return Unsupported(
        f"target: ParentTarget the reader cannot say ({gap})",
        f"target:ParentTarget@{gap}",
    )


def parts(value: object) -> tuple[str, Json, object]:
    """A link's effect type, the effect, and what it acts on: its `target`, or what the
    one static ability it grants affects."""
    effect = cast(Json, cast(Json, value).get("effect"))
    acted = effect.get("target")
    statics = items(effect.get("static_abilities") or [])
    if acted is None and len(statics) == 1 and isinstance(statics[0], dict):
        acted = cast(Json, statics[0]).get("affected")
    return str(effect.get("type")), effect, acted


def acts_on_all(kind: str, effect: Json, acted: object) -> bool:
    if tag(acted) not in ("Typed", "Or"):
        return False
    if kind in ON_ALL:
        return True
    return kind == "GenericEffect" and effect.get("target") is None


def steady(acted: object, between: list[str]) -> bool:
    """Whether the filter names the same permanents after the instructions of `between`."""
    node = cast(Json, acted)
    members = items(node.get("filters")) if tag(node) == "Or" else [node]
    for member in members:
        if "GainControl" in between and cast(Json, member).get("controller"):
            return False
        for prop in items(cast(Json, member).get("properties") or []):
            kind = tag(prop)
            if kind not in STEADY or (kind == "Tapped" and TAPPING & set(between)):
                return False
    return True


def antecedent(build: Build) -> tuple[str, object, list[str]] | None:
    """What the instruction before the one being read acted on: `("this", ..)`,
    `("all", filter)`, `("moved", ..)` or `("trigger", ..)`, and the effect types from
    the one that named it on."""
    chain = build.noted.get(CHAIN)
    if not isinstance(chain, list):
        return None
    links = cast(list[object], chain)
    index = len(build.links)
    if not 0 < index < len(links):
        return None
    # The noted chain must be the one being read.
    if any(parts(links[i])[0] != build.links[i][0] for i in range(index)):
        return None
    between: list[str] = []
    for position in range(index - 1, -1, -1):
        kind, effect, acted = parts(links[position])
        between.insert(0, kind)
        named = tag(acted)
        if named == "SelfRef":
            return "this", None, between
        if acts_on_all(kind, effect, acted):
            return "all", acted, between
        if kind == "ChangeZoneAll" and position == index - 1:
            return "moved", None, between
        if named not in ("ParentTarget", "TrackedSet", "TriggeringSource"):
            return None
        if position == 0:
            return "trigger", None, between
    return None


def named_before(build: Build) -> Target | None:
    """The object an instruction before named, in an ability with no target."""
    if build.targets:
        return None
    found = antecedent(build)
    if found is None:
        return None
    what, acted, between = found
    text = str(build.noted.get(TEXT, ""))
    if CHANGES_IT.search(text) or PLAYER_OF_IT.search(UNTAP_OWNER.sub("", text)):
        return None
    if what == "this":
        card = build.trigger_card
        if build.trigger_mode and tag(card) != "SelfRef":
            return None
        return Target(objects="this()", kind="Parent")
    if what == "moved":
        return Target(objects="those()", kind="Parent")
    if what == "trigger":
        card = build.trigger_card
        if (
            not build.trigger_mode
            or not isinstance(card, dict)
            or tag(card) == "SelfRef"
        ):
            return None
        return Target(objects="that_card()", kind="Parent")
    if not steady(acted, between):
        return None
    code = Node({}, "effect")
    grant = Node({"affected": acted}, "generic static")
    return Target(objects=effect_objects(code, grant, build), kind="Parent")


def safe_conditions(text: str) -> bool:
    """Whether every "if" of the text leaves "it" meaning what it meant."""
    for sentence in re.split(r"(?<=\.) |\n", text):
        for found in IF.finditer(sentence):
            clause = sentence[found.start() :]
            if "this way" in sentence and REFERENCE.search(sentence):
                return False
            # A clause with no reference in its sentence names nothing by "it".
            if not SAFE_IF.match(clause) and REFERENCE.search(sentence):
                return False
    return True


def one_target(build: Build) -> Target | None:
    """`target()`, where the ability's one target is the only thing "it" can mean."""
    text = str(build.noted.get(TEXT, "")) or build.description
    if (
        len(build.targets) != 1
        or build.moved
        or build.targets[0] in ("TargetSpec::player()", "TargetSpec::opponent()")
        or len(re.findall(r"\btarget\b", text, re.I)) != 1
        or CHANGES_IT.search(text)
        or PLAYER_OF_IT.search(UNTAP_OWNER.sub("", text))
        or not safe_conditions(text)
    ):
        return None
    card = build.trigger_card
    other_object = build.trigger_mode and tag(card) not in (None, "SelfRef")
    # "Whenever a creature enters, target land ... it": two objects fit "it".
    if other_object and re.search(
        r"\b(?:it|it's|them)\b", text.split(",", 1)[-1], re.I
    ):
        return None
    return Target(objects="target()", kind="Parent")


_older_parent: TargetReader = TARGETS.reader("ParentTarget")
_older_tracked: TargetReader = TARGETS.reader("TrackedSet")


def parent_target(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    try:
        return _older_parent(node, build, up_to)
    except Unsupported as error:
        gap = (error.node_kind or "").partition("@")[2]
        if gap not in ("NoTarget", "Conditional", "Controller"):
            raise
        found = named_before(build) if gap == "NoTarget" else one_target(build)
        if found is None or build.consumer in ("LoseLife", "GainLife"):
            raise
        return found


def tracked_set(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    found = antecedent(build)
    # A mass instruction's set is its filter; anything else keeps the older reader.
    if found is not None and found[0] == "all":
        named = named_before(build)
        if named is None:
            raise reject("TrackedSet")
        node.take("id")
        return named
    return _older_tracked(node, build, up_to)


FOLDS.add(note_chain)
TARGETS.readers["ParentTarget"] = parent_target
TARGETS.readers["TrackedSet"] = tracked_set

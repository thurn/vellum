"""A creature that fights, or deals damage, after an earlier instruction.

- "Target creature you control gets +2/+2. It fights target creature you don't control.":
  "it" is the one target named so far, so the reader writes `nth_target(n)` for it and
  Vellum's `fight` of the two targets (CR 701.14a).
- "Tap target land. That land doesn't untap ...": "it", "that land" or "them" after two or
  more "target" words is the target that the last targeting instruction added.
- "That creature deals damage equal to its power to ...": Phase's `damage_source`. It is
  `damage_from` of the triggering object or of the ability's earlier target. CR 120.2b:
  "The spell or ability will specify which object deals that damage."

A creature that died is left rejected, because `Objects::TriggeredOn` names the object as
the event left it and not the creature as it last existed on the battlefield.
"""

from __future__ import annotations

import re
from typing import cast

from ..amounts import amount
from ..build import Build, Target
from ..compose import ability
from ..node import Json, Node, Unsupported, fixed, tag
from ..registry import EFFECTS, TARGET_HEADS, TARGETS, Reader, TargetReader
from ..target_counts import TargetCounts
from ..target_numbers import NUMBERED, PARENT_REFERENCE, TARGET_WORD
from ..targets import filter_of, target
from . import b9_leading_target, b13_origin, b13_refs, b14_damagetrig, b14_parent
from .b1_distinct_targets import is_spell, marks_another, without_another
from .b8_fight_transform import CONTROLLER_AFTER, bare_typed
from .b8_fight_transform import fight as _fight

# The imports above register the readers that this module wraps.
_REGISTERED: tuple[object, ...] = (
    b13_origin,
    b13_refs,
    b14_damagetrig,
    b14_parent,
    _fight,
)

QUOTED: re.Pattern[str] = re.compile(r'"[^"]*"|\([^()]*\)')
PRONOUN: re.Pattern[str] = re.compile(
    r"\b(?P<word>it|them|those creatures|that (?P<noun>creature|land|permanent|artifact"
    r"|enchantment))\b",
    re.I,
)
# "If it's legendary": the only conditions that bring in no second object.
OTHER_IF: re.Pattern[str] = re.compile(
    r"\bif\b(?! (?:it|its|it's|that|this is the \w+ time)\b)", re.I
)
# Links after which "it" can be an object that no target chose.
NAMES_ANOTHER: frozenset[str] = frozenset(
    {"Token", "CopySpell", "RevealTop", "RevealUntil", "SearchLibrary", "ChangeZone"}
)
SAYS_IT_DEALS: re.Pattern[str] = re.compile(
    r"\b(?:it|that (?:creature|artifact|permanent|token|land)) deals?\b", re.I
)
LEFT: re.Pattern[str] = re.compile(r"\b(?:dies|leaves the battlefield|is put into)\b")
BITES: re.Pattern[str] = re.compile(
    rf"{b9_leading_target.START}(?:another )?target (?P<source>[\w' -]+?) deals damage "
    r"equal to its power to (?:target |any target|each )",
    re.I,
)


def reject(why: str) -> Unsupported:
    kind = f"effect.damage_source@{why}"
    return Unsupported(f"{kind}: a source the reader cannot say", kind)


def referent(build: Build) -> int | None:
    """The number of the target that a pronoun names, when two or more "target" words
    make `ParentTarget` alone too little to say it."""
    links = build.links
    if build.moved or not build.targets or not links:
        return None
    if links[-1][1] not in ("Typed", "Or", "ParentTarget", ""):
        return None
    if any(link[0] in NAMES_ANOTHER for link in links):
        return None
    text = QUOTED.sub("", build.description)
    if re.search(r"\b(?:would|instead)\b", text) or OTHER_IF.search(text):
        return None
    index = len(build.targets) - 1
    spec = build.targets[index]
    words = list(TARGET_WORD.finditer(text))
    if "Permanent" not in spec and not spec.startswith("TargetSpec::creature"):
        return None
    if len(words) <= index:
        return None
    named = re.split(r"[.,]", text[words[index].end() :])[0]
    found = PRONOUN.search(text, words[index].end())
    if found is None:
        return None
    noun = found["noun"]
    if noun and noun.lower() not in ("permanent", named_type(named, noun)):
        return None
    many = re.search(r"up_to\([^)]*?, ([2-9])\)|TargetSpec::up_to\([2-9]", spec)
    plural = found["word"].lower() in ("them", "those creatures")
    return index if bool(many) == plural else None


def named_type(phrase: str, noun: str) -> str:
    """`noun` when the words after "target" hold it, and "" otherwise."""
    return noun.lower() if noun.lower() in phrase.lower() else ""


def later_parent(older: TargetReader) -> TargetReader:
    def read(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
        try:
            return older(node, build, up_to)
        except Unsupported as error:
            if error.node_kind != "target:ParentTarget@SecondTarget":
                raise
            index = referent(build)
            if index is None:
                raise
        if build.consumer == "Fight":
            build.noted[NUMBERED] = True
        return Target(objects=f"nth_target({index})", kind="Parent")

    return read


def other_than_it(older: Reader) -> Reader:
    """ "That creature fights up to one other target creature": the other one is not that
    creature (`.distinct()`), whatever permanent has the ability."""

    def read(code: Node, build: Build) -> str:
        other = code.fields.get("target")
        # Phase can lose "you don't control" from the creature written as the subject
        # when the target is "it".
        if (
            other == {"type": "ParentTarget"}
            and bare_typed(code.fields.get("subject"))
            and CONTROLLER_AFTER.search(build.description)
        ):
            kind = "effect:Fight.subject"
            raise Unsupported(f"{kind}: the text says who controls it", kind)
        if (
            code.fields.get("subject") != {"type": "ParentTarget"}
            or not marks_another(other)
            or (is_spell(build) and not build.trigger_mode)
            or not build.targets
        ):
            return older(code, build)
        code.fields["target"] = without_another(cast(Json, other))
        expression = older(code, build)
        build.targets[-1] += ".distinct()"
        return expression

    return read


def source_of(code: Node, build: Build) -> str:
    """The `Objects` that deals the damage."""
    raw = code.take("damage_source")
    text = QUOTED.sub("", build.description)
    if SAYS_IT_DEALS.search(text) is None:
        raise reject("wording")
    if raw == "TriggeringSource":
        if not build.trigger_mode or tag(build.trigger_card) in (None, "SelfRef"):
            raise reject("trigger")
        if LEFT.search(text):
            raise reject("left")
        return "that_card()"
    if raw != "Target":
        raise reject("kind")
    if build.moved or len(build.targets) != 1 or not build.links:
        raise reject("target")
    if any(link[0] in NAMES_ANOTHER for link in build.links):
        raise reject("target")
    return "nth_target(0)"


def size_of(value: object, source: str, build: Build) -> str:
    if tag(value) == "Fixed":
        return f"Amount::Fixed({fixed(value)})"
    quantity = cast(Json, value).get("qty") if tag(value) == "Ref" else None
    if tag(quantity) == "Power":
        scope = tag(cast(Json, quantity).get("scope"))
        wanted = (
            ("EventSource",)
            if source == "that_card()"
            else ("Anaphoric", "Demonstrative", "Target")
        )
        if scope not in wanted:
            raise reject("power")
        return f"Amount::Power({source})"
    if tag(quantity) != "ObjectCount":
        raise reject("amount")
    before = len(build.targets)
    size = amount(value, build)
    if len(build.targets) != before:
        raise reject("amount")
    return size


def recipient(raw: object, build: Build) -> str:
    """The `Recipients` of a `DealDamage`, adding its target."""
    before = len(build.targets)
    read = target(raw, build)
    if not read.spec:
        if read.players:
            return f"Recipients::Players({read.players})"
        raise reject("recipient")
    build.add_target(read.spec)
    if before:
        build.noted[NUMBERED] = True
    if read.kind in ("Any", "PermanentOrPlayer"):
        build.uses.add("use vellum_card::SpecIx;")
        return f"Recipients::target(SpecIx::new({before}))"
    if read.players:
        player = f"nth_target_player({before})" if before else read.players
        return f"Recipients::Players({player})"
    if read.kind != "Permanent":
        raise reject("recipient")
    objects = f"nth_target({before})" if before else read.objects
    return f"Recipients::Permanents({objects})"


def every(code: Node, source: str, build: Build) -> str:
    """The permanents of "each other creature", which leaves out the source."""
    raw = code.take("target")
    if tag(raw) != "Typed":
        raise reject("recipient")
    other = marks_another(raw)
    if other:
        if not re.search(r"\beach other\b", build.description, re.I):
            raise reject("recipient")
        raw = without_another(cast(Json, raw))
    node = Node(raw, "effect.target")
    node.take("type")
    filters = filter_of(node, build)
    node.finish()
    if other:
        filters = f"Filter::All(&[{filters}, Filter::Not(&Filter::OneOf(&{source}))])"
    return f"permanents({filters})"


def dealt_by(code: Node, build: Build, kind: str, source: str) -> str:
    """`damage_from` for the `damage_source` of an effect of the type `kind`."""
    scope = build.scope
    if scope.duration is not None or scope.distribute is not None or scope.all_players:
        raise reject("scope")
    build.subject = None
    size = size_of(code.take("amount"), source, build)
    if kind == "DealDamage":
        to = recipient(code.take("target"), build)
    else:
        from ..effects_players import player_filter

        players = player_filter(code.take("player_filter"), kind)
        if kind == "DamageAll":
            objects = every(code, source, build)
            to = (
                f"Recipients::Both({players}, {objects})"
                if players
                else f"Recipients::Permanents({objects})"
            )
        elif players:
            to = f"Recipients::Players({players})"
        else:
            raise reject("recipient")
    return f"damage_from({source}, &{to}, {size})"


def sourced(kind: str, older: Reader) -> Reader:
    """Reads what `older` refuses of an effect with a `damage_source`."""

    def read(code: Node, build: Build) -> str:
        if "damage_source" not in code.fields:
            return older(code, build)
        fields = dict(code.fields)
        targets, uses = list(build.targets), set(build.uses)
        subject, noted = build.subject, dict(build.noted)
        first: Unsupported | None = None
        try:
            expression = older(code, build)
        except Unsupported as error:
            first = error
        else:
            # A family reader that leaves the source unread has not said who deals it.
            if "damage_source" not in code.fields:
                return expression
        code.fields.clear()
        code.fields.update(fields)
        build.targets, build.uses = list(targets), set(uses)
        build.subject, build.noted = subject, dict(noted)
        try:
            return dealt_by(code, build, kind, source_of(code, build))
        except Unsupported:
            # A refusal of the older reader's own says more about the shape.
            if first is not None:
                raise first from None
            raise

    return read


def bites_others(
    body: Node,
    build: Build,
    child: object,
    duration: object,
    up_to: TargetCounts | None,
    optional: bool,
    test: str,
) -> tuple[str, ...] | None:
    """ "Target creature you control deals damage equal to its power to" a player, to any
    target, or to each of several. The one creature recipient is `b9_leading_target`'s.
    """
    if not isinstance(child, dict) or duration is not None or up_to or test or optional:
        return None
    effect = child.get("effect")
    kind = tag(effect)
    if kind not in ("DealDamage", "DamageAll", "DamageEachPlayer"):
        return None
    words = cast(Json, effect)
    if words.get("damage_source") != "Target":
        return None
    if kind == "DealDamage" and tag(words.get("target")) not in ("Player", "Any"):
        return None
    found = BITES.search(build.description)
    if found is None:
        return None
    body.take("type")
    _, code, following = b9_leading_target.link(child)
    code.take("type")
    code.expect("damage_source", "Target", required=True)
    code.expect("amount", b9_leading_target.ITS_POWER, required=True)
    chosen = b9_leading_target.source_of(body, build)
    b9_leading_target.controlled(found["source"], chosen.spec)
    build.subject = None
    if kind == "DealDamage":
        read_to = recipient(code.take("target"), build)
        to = read_to
        # The head is not a later link, so nothing renumbers what was added here.
        build.noted.pop(NUMBERED, None)
    else:
        from ..effects_players import player_filter

        players = player_filter(code.take("player_filter"), kind)
        if kind == "DamageAll":
            objects = every(code, "target()", build)
            to = (
                f"Recipients::Both({players}, {objects})"
                if players
                else f"Recipients::Permanents({objects})"
            )
        elif players:
            to = f"Recipients::Players({players})"
        else:
            raise reject("recipient")
    code.finish()
    effects = (f"damage_from(target(), &{to}, Amount::Power(target()))",)
    if following is None:
        return effects
    if PARENT_REFERENCE.search(repr(following).replace("'", '"')):
        raise reject("later-reference")
    before = len(build.targets)
    after = ability(following, build, parent=True)
    if len(build.targets) != before:
        raise reject("later-target")
    return effects + after.effects


TARGETS.readers["ParentTarget"] = later_parent(TARGETS.reader("ParentTarget"))
EFFECTS.readers["Fight"] = other_than_it(EFFECTS.reader("Fight"))
for _kind in ("DealDamage", "DamageAll", "DamageEachPlayer"):
    EFFECTS.readers[_kind] = sourced(_kind, EFFECTS.reader(_kind))
# Before `b9_leading_target`, which refuses every recipient that is not one creature.
TARGET_HEADS.readers.insert(0, bites_others)

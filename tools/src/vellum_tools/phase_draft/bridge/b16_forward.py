"""`TargetOnly` chains that forward a target to a choice or to a later instruction.

Each shape is checked against the sentence that says it, because Phase drops clauses from
these chains:

- "Put your choice of a +1/+1, first strike, or trample counter on that creature":
  `add_counter_of_choice`, whose controller chooses as it resolves (CR 608.2d).
- "Target creature loses your choice of flying, first strike, or trample until end of
  turn" and "gets +2/-2 or -2/+2 until end of turn": `modify_by_choice`.
- "You may tap or untap that creature", after another instruction.
- "Exile any number of target creatures and all Auras attached to them."
- "It and up to one target creature you control phase out."
- "Choose target opponent. ... the number of artifacts that player controls": the player
  behind a count of permanents is the target.

Phase writes a `TargetOnly` link in the middle of a chain to declare the object that the
choice after it names. A link whose target is `ParentTarget` adds no target.
"""

from __future__ import annotations

import json
import re
from typing import cast

from ..build import Build, Link
from ..compose import ability
from ..effects_players import counter_name
from ..node import Json, Node, Unsupported, items, tag
from ..registry import (
    ABILITY_FIELDS,
    EFFECTS,
    TARGET_HEADS,
    AbilityFieldReader,
    OnAbility,
    Wrapper,
)
from . import b13_origin as _  # noqa: F401  (registers `forward_result` first)
from ..target_counts import TargetCounts
from ..targets import subtype_filter, target

PARENT = {"type": "ParentTarget"}
KEYWORDS: dict[str, str] = {
    "Deathtouch": "DEATHTOUCH",
    "DoubleStrike": "DOUBLE_STRIKE",
    "FirstStrike": "FIRST_STRIKE",
    "Flying": "FLYING",
    "Haste": "HASTE",
    "Lifelink": "LIFELINK",
    "Menace": "MENACE",
    "Trample": "TRAMPLE",
    "Vigilance": "VIGILANCE",
}
COUNTERS: re.Pattern[str] = re.compile(
    r"\bput your choice of (?:a|an) (?P<list>[\w+/, -]+?) counter on\b", re.I
)
LOSES: re.Pattern[str] = re.compile(
    r"\btarget [\w ]+? loses your choice of (?P<list>[\w ,]+?) until end of turn\.", re.I
)
GAINS: re.Pattern[str] = re.compile(
    r"\btarget [\w ]+? gains your choice of (?P<list>[\w ,]+?) until end of turn\.", re.I
)
EITHER_PT: re.Pattern[str] = re.compile(
    r"\bgets (?P<first>[+-]\d+/[+-]\d+) or (?P<second>[+-]\d+/[+-]\d+) until end of turn\.",
    re.I,
)
MAY_TAP: re.Pattern[str] = re.compile(
    r"\byou may (?:tap or untap) (?:that creature|target \w+)\b", re.I
)
AURAS: re.Pattern[str] = re.compile(
    r"^exile any number of target creatures and all auras attached to them\.$", re.I
)
PHASES: re.Pattern[str] = re.compile(
    r"\bit and up to one (?:other )?target creature you control phase out\b", re.I
)
OTHER_ZONE: re.Pattern[str] = re.compile(r'"zone": "(?!Battlefield")')
PLAYER_COUNT: re.Pattern[str] = re.compile(
    r"\bchoose target (?:player|opponent)\b.*\bthat player(?:['\u2019]s)?\b",
    re.I | re.S,
)


# The target, and the Auras attached to it.
AND_AURAS: Json = {
    "type": "Or",
    "filters": [
        PARENT,
        {
            "type": "Typed",
            "type_filters": [{"Subtype": "Aura"}],
            "properties": [
                {"type": "AttachedTo", "to": {"type": "Host", "filter": PARENT}}
            ],
        },
    ],
}


def reject(why: str) -> Unsupported:
    kind = f"effect:TargetOnly@{why}"
    return Unsupported(f"{kind}: a shape the reader cannot say", kind)


def words(listed: str) -> list[str]:
    """The items of "flying, first strike, or trample"."""
    return [w.strip().lower() for w in re.split(r",\s*(?:or )?| or ", listed) if w]


def link(value: object) -> tuple[Node, Json]:
    """A branch of a choice: its effect, with no terms and no links after it."""
    node = Node(value, "sub_ability")
    node.expect("kind", "Spell", required=True)
    for key in ("cost", "condition", "target_prompt", "sub_ability", "multi_target"):
        node.expect(key, None)
    for key in ("optional", "optional_targeting", "forward_result", "sorcery_speed"):
        node.expect(key, False)
    duration = node.take("duration")
    node.take("description")
    raw = node.take("effect")
    node.finish()
    if not isinstance(raw, dict):
        raise reject("branch")
    return Node(raw, "effect"), {"duration": duration}


def counter_choice(branches: list[object], subject: str, build: Build) -> str:
    kinds: list[str] = []
    for branch in branches:
        effect, _ = link(branch)
        effect.expect("type", "PutCounter", required=True)
        effect.expect("target", PARENT, required=True)
        effect.expect("count", {"type": "Fixed", "value": 1}, required=True)
        kinds.append(effect.take("counter_type"))  # type: ignore[arg-type]
        effect.finish()
    found = COUNTERS.search(build.description)
    said = [re.sub(r"^an? ", "", w) for w in words(found["list"])] if found else []
    named = [{"P1P1": "+1/+1"}.get(str(k), str(k)).lower() for k in kinds]
    if said != named:
        raise reject("choice-wording")
    listed = ", ".join(counter_name(k) for k in kinds)
    build.uses.add("use vellum_card::CounterKind;")
    return f"add_counter_of_choice({subject}, &[{listed}])"


def keyword_change(effect: Node, duration: object, kind: str) -> str:
    effect.expect("target", None)
    effect.expect("duration", "UntilEndOfTurn", required=True)
    statics = items(effect.take("static_abilities"))
    effect.finish()
    if duration != "UntilEndOfTurn" or len(statics) != 1:
        raise reject("choice-branch")
    static = Node(statics[0], "static")
    static.expect("mode", "Continuous", required=True)
    static.expect("affected", PARENT, required=True)
    for key in ("condition", "affected_zone", "effect_zone"):
        static.expect(key, None)
    static.expect("active_zones", [])
    static.expect("characteristic_defining", False)
    static.take("description")
    changes = items(static.take("modifications"))
    static.finish()
    if len(changes) != 1:
        raise reject("choice-branch")
    change = Node(changes[0], "modification")
    change.expect("type", kind, required=True)
    keyword = change.take("keyword")
    change.finish()
    if not isinstance(keyword, str) or keyword not in KEYWORDS:
        raise reject("choice-keyword")
    return keyword


def keyword_choice(
    branches: list[object], subject: str, build: Build, loses: bool
) -> str:
    kind, verb, pattern = (
        ("RemoveKeyword", "LoseKeywords", LOSES)
        if loses
        else ("AddKeyword", "AddKeywords", GAINS)
    )
    keywords: list[str] = []
    for branch in branches:
        effect, terms = link(branch)
        effect.expect("type", "GenericEffect", required=True)
        keywords.append(keyword_change(effect, terms["duration"], kind))
    found = pattern.search(build.description)
    spaced = [re.sub(r"(?<=[a-z])(?=[A-Z])", " ", k).lower() for k in keywords]
    if found is None or words(found["list"]) != spaced:
        raise reject("choice-wording")
    listed = ", ".join(
        f"Modification::{verb}(Keywords::{KEYWORDS[k]})" for k in keywords
    )
    return f"modify_by_choice({subject}, &[{listed}], Duration::EndOfTurn)"


def pt_choice(branches: list[object], subject: str, build: Build) -> str:
    pairs: list[tuple[int, int]] = []
    for branch in branches:
        effect, terms = link(branch)
        effect.expect("type", "Pump", required=True)
        effect.expect("target", PARENT, required=True)
        values: list[int] = []
        for key in ("power", "toughness"):
            amount = Node(effect.take(key), f"effect.{key}")
            amount.expect("type", "Fixed", required=True)
            value = amount.take("value")
            amount.finish()
            if type(value) is not int or not -9 <= value <= 9:
                raise reject("choice-amount")
            values.append(value)
        effect.finish()
        if terms["duration"] != "UntilEndOfTurn":
            raise reject("choice-duration")
        pairs.append((values[0], values[1]))
    found = EITHER_PT.search(build.description)
    named = [f"{p:+}/{t:+}" for p, t in pairs]
    if found is None or [found["first"], found["second"]] != named:
        raise reject("choice-wording")
    listed = ", ".join(f"Modification::ModifyPt({p}, {t})" for p, t in pairs)
    return f"modify_by_choice({subject}, &[{listed}], Duration::EndOfTurn)"


def tap_or_untap(branches: list[object], subject: str, build: Build, may: bool) -> str:
    """`shapes` writes the two `SetTapState`s of this choice as `Tap` and `Untap`."""
    states: list[object] = []
    for branch in branches:
        effect, _ = link(branch)
        states.append(effect.take("type"))
        effect.expect("target", PARENT, required=True)
        effect.finish()
    text = build.description
    if states != ["Tap", "Untap"] or not may or not MAY_TAP.search(text):
        raise reject("tap-or-untap")
    either = (
        f"if_else(Condition::Is({subject}, Filter::Tapped), "
        f"&Effect::Untap({subject}), &Effect::Tap({subject}))"
    )
    # An optional link is wrapped in its own "may" by `compose.ability`.
    return either if build.optional else f"may(you(), &{either})"


def choice(child: object, subject: str, build: Build, may: bool) -> tuple[str, object]:
    """The expression of the choice link `child`, and the links after it."""
    node = Node(child, "sub_ability")
    node.expect("kind", "Spell", required=True)
    for key in ("cost", "target_prompt", "multi_target", "else_ability"):
        node.expect(key, None)
    for key in ("optional_targeting", "forward_result", "sorcery_speed"):
        node.expect(key, False)
    # The condition repeats the one on the link that declared the object.
    node.take("condition")
    own_may = node.take("optional", False) is True
    node.take("duration")
    node.take("description")
    node.take("sub_link")
    effect = Node(node.take("effect"), "effect")
    after = node.take("sub_ability")
    node.finish()
    effect.expect("type", "ChooseOneOf", required=True)
    effect.expect("chooser", {"type": "Controller"}, required=True)
    branches = items(effect.take("branches"))
    effect.finish()
    kinds: set[str] = set()
    changes: set[str] = set()
    for branch in branches:
        inner = branch.get("effect") if isinstance(branch, dict) else None
        if not isinstance(inner, dict):
            raise reject("branch")
        kinds.add(str(inner.get("type")))
        changes.update(
            re.findall(r'"type": "(AddKeyword|RemoveKeyword)"', json.dumps(inner))
        )
    if kinds == {"Tap", "Untap"}:
        return tap_or_untap(branches, subject, build, may or own_may), after
    if len(branches) < 2 or len(kinds) != 1:
        raise reject("choice-branches")
    kind = kinds.pop()
    if kind == "PutCounter" and not own_may:
        return counter_choice(branches, subject, build), after
    if kind == "Pump" and not own_may:
        return pt_choice(branches, subject, build), after
    if kind == "GenericEffect" and not own_may and len(changes) == 1:
        loses = changes == {"RemoveKeyword"}
        return keyword_choice(branches, subject, build, loses), after
    raise reject("choice-kind")


def is_choice(child: object) -> bool:
    return isinstance(child, dict) and tag(child.get("effect")) == "ChooseOneOf"


def declared_choice(code: Node, build: Build) -> str:
    """A `TargetOnly` link in the middle of a chain, and the choice after it."""
    child = build.chain_after
    if not is_choice(child):
        raise Unsupported("effect: unsupported TargetOnly", "effect:TargetOnly")
    value = code.take("target")
    chosen = target(value, build)
    if value != PARENT and chosen.spec:
        build.add_target(chosen.spec)
    subject = chosen.objects
    if not subject:
        raise reject("choice-target")
    expression, after = choice(child, subject, build, build.optional)
    if after is not None:
        raise reject("choice-chain")
    build.chain_after = None
    return expression


def rest(value: object, build: Build) -> tuple[str, ...]:
    """The effects of the links after a shape, which must not name a target."""
    if value is None:
        return ()
    if "ParentTarget" in json.dumps(value):
        raise reject("later-reference")
    before = len(build.targets)
    drafted = ability(value, build, parent=True)
    if len(build.targets) != before:
        raise reject("later-target")
    return drafted.effects


def with_target_player(value: object) -> object:
    """The chain with the players a count names rewritten to the targeted player."""
    if isinstance(value, dict):
        if set(value) == {"DeclaredPlayer"}:
            return "TargetPlayer"
        return {k: with_target_player(v) for k, v in cast(Json, value).items()}
    if isinstance(value, list):
        return [with_target_player(v) for v in cast(list[object], value)]
    return "TargetPlayer" if value == "ScopedPlayer" else value


def stated(value: object) -> object:
    """A node without its null and empty fields."""
    if isinstance(value, dict):
        return {
            k: stated(v) for k, v in cast(Json, value).items() if v not in (None, [])
        }
    if isinstance(value, list):
        return [stated(v) for v in cast(list[object], value)]
    return value


def auras(body: Node, build: Build, child: object) -> tuple[str, ...]:
    node = Node(child, "sub_ability")
    node.expect("kind", "Spell", required=True)
    node.take("sub_link")
    effect = Node(node.take("effect"), "effect")
    after = node.take("sub_ability")
    for key in ("cost", "duration", "condition", "target_prompt"):
        node.expect(key, None)
    for key in ("optional", "optional_targeting", "forward_result", "sorcery_speed"):
        node.expect(key, False)
    node.take("description")
    node.finish()
    effect.expect("type", "ChangeZoneAll", required=True)
    effect.expect("destination", "Exile", required=True)
    effect.expect("origin", None)
    if stated(effect.take("target")) != AND_AURAS:
        raise reject("aura-filter")
    effect.finish()
    chosen = target(body.take("target"), build)
    body.finish()
    if not chosen.spec or chosen.kind != "Permanent":
        raise reject("aura-target")
    build.add_target(chosen.spec + ".range(0, u8::MAX)")
    filter_ = (
        f"Filter::All(&[{subtype_filter('Aura')}, Filter::AttachedTo(&target())])"
    )
    return (
        f"exile(Objects::And(&target(), &permanents({filter_})))",
        *rest(after, build),
    )


def phases(body: Node, build: Build, child: object, up_to: TargetCounts) -> str:
    node = Node(child, "sub_ability")
    node.expect("kind", "Spell", required=True)
    node.take("sub_link")
    node.take("description")
    effect = Node(node.take("effect"), "effect")
    for key in ("cost", "duration", "condition", "target_prompt", "sub_ability"):
        node.expect(key, None)
    for key in ("optional", "optional_targeting", "forward_result", "sorcery_speed"):
        node.expect(key, False)
    node.finish()
    effect.expect("type", "PhaseOut", required=True)
    effect.expect(
        "target",
        {"type": "Or", "filters": [{"type": "SelfRef"}, PARENT]},
        required=True,
    )
    effect.finish()
    chosen = target(body.take("target"), build, up_to)
    body.finish()
    if not chosen.spec or chosen.kind != "Permanent":
        raise reject("phase-target")
    build.add_target(chosen.spec)
    return "phase_out(Objects::And(&this(), &target()))"


def forwarding_head(
    body: Node,
    build: Build,
    child: object,
    duration: object,
    up_to: TargetCounts | None,
    optional: bool,
    test: str,
) -> tuple[str, ...] | None:
    """The effects of a head and its chain, or None to leave it to the other readers."""
    if not isinstance(child, dict) or optional or test:
        return None
    effect = child.get("effect")
    if not isinstance(effect, dict):
        return None
    kind = tag(effect)
    text = build.description
    raw = body.fields.get("target")
    if kind == "ChooseOneOf" and (
        COUNTERS.search(text)
        or LOSES.search(text)
        or EITHER_PT.search(text)
        or MAY_TAP.search(text)
    ):
        if duration not in (None, "UntilEndOfTurn") or up_to:
            return None
        body.take("type")
        value = body.take("target")
        body.finish()
        chosen = target(value, build)
        if chosen.spec:
            build.add_target(chosen.spec)
        if not chosen.objects:
            raise reject("choice-target")
        expression, after = choice(child, chosen.objects, build, False)
        return (expression, *rest(after, build))
    if duration is not None:
        return None
    if kind == "ChangeZoneAll" and AURAS.match(text) and up_to is not None:
        body.take("type")
        return auras(body, build, child)
    if kind == "PhaseOut" and PHASES.search(text) and up_to is not None:
        body.take("type")
        return (phases(body, build, child, up_to),)
    if up_to or not PLAYER_COUNT.search(text) or tag(raw) not in ("Player", "Typed"):
        return None
    # The count is of permanents, so one of cards in another zone would count nothing.
    if OTHER_ZONE.search(json.dumps(child)):
        return None
    rewritten = with_target_player(child)
    if rewritten == child:
        return None
    body.take("type")
    chosen = target(body.take("target"), build)
    body.finish()
    if chosen.players != "target_player()":
        raise reject("count-player")
    build.add_target(chosen.spec)
    effects = ability(rewritten, build, parent=True).effects
    if len(build.targets) != 1 or not any(
        "target_player()" in effect for effect in effects
    ):
        raise reject("count-unused")
    return effects


TARGET_HEADS.readers.insert(0, forwarding_head)
EFFECTS.register("TargetOnly", declared_choice)


_older_forward: AbilityFieldReader = ABILITY_FIELDS.reader("forward_result")
# The other moves whose moved objects the next instructions name.
FORWARDING = ("ChangeZoneAll", "Dig", "ReturnThisFromGraveyard")


def forward_result(
    value: object, build: Build, link_: Link
) -> Wrapper | OnAbility | None:
    """A mass return onto the battlefield moves its cards as a targeted one does: "They're
    black Zombies" names them."""
    if value is True and link_.effect in FORWARDING:
        build.forwarded = len(build.links) + 1
        return None
    return _older_forward(value, build, link_)


ABILITY_FIELDS.readers["forward_result"] = forward_result

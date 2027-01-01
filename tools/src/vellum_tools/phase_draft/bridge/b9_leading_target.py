"""Readers of a `TargetOnly` head whose next link says what happens to the target.

Three shapes are read. Every other head is left to `heads.read_head`.

- "Target creature you control deals damage equal to its power to another target creature":
  the next link is `DealDamage` whose `damage_source` is that first target and whose amount
  is its power. It is `DamageInstruction::DealDamageFrom`, which deals damage only to permanents, so a
  recipient that can be a player ("any target") is rejected. CR 120.1: "Objects can deal
  damage to battles, creatures, planeswalkers, and players."
- "You may tap or untap target permanent": the next link is `ChooseOneOf` of the two
  `SetTapState`s, which `shapes` writes as `Tap` and `Untap`. Vellum has no instruction that chooses between two instructions, so it
  says `may(..)` over `if_else`: the permanent changes state, or the player declines. The
  choice this leaves out, tapping a tapped permanent, does nothing (CR 701.26a: "To tap a
  permanent, turn it sideways from an upright position. Only untapped permanents can be
  tapped."). A mandatory "Tap or untap target permanent" is rejected, because there the
  player could not decline.
- "Choose target ..." in the openings `heads.read_head` does not take (a triggered ability,
  a list with commas, an `Or` target), when every later link acts on that target.
"""

from __future__ import annotations

import json
import re
from typing import cast

from ..build import Build, Target
from ..compose import ability, says_you_may
from ..node import Json, Node, Unsupported, items, tag
from ..registry import TARGET_HEADS
from ..target_counts import TargetCounts
from ..target_numbers import PARENT_REFERENCE
from ..targets import ANOTHER, target

PARENT = {"type": "ParentTarget"}
ITS_POWER = {
    "type": "Ref",
    "qty": {"type": "Power", "scope": {"type": "Target"}},
}
# Where a sentence that names the source of the damage can start: the ability's start, after
# a cost or a trigger condition, or after another sentence.
START = r"(?:^|[.:,—•] )"
BITES: re.Pattern[str] = re.compile(
    rf"{START}(?:another )?target (?P<source>[\w' -]+?) deals damage equal to its power to "
    r"(?:(?P<another>another |other )?target (?P<rest>[^.]*)|any (?:other )?target\b)",
    re.IGNORECASE,
)
BITES_ITSELF: re.Pattern[str] = re.compile(
    rf"{START}target (?P<source>[\w' -]+?) deals damage to itself equal to its power\b",
    re.IGNORECASE,
)
MAY_TAP: re.Pattern[str] = re.compile(
    r"\byou may tap or untap (?:another )?target\b", re.IGNORECASE
)
# The filter of "you don't control" (`targets.typed_filters`).
NOT_YOURS = "Filter::Not(&Filter::Whose(&Players::You))"
# Who controls a target, and the words one of which its filter must then hold.
CONTROLLERS: tuple[tuple[re.Pattern[str], tuple[str, ...]], ...] = (
    (re.compile(r"\byou control\b", re.I), ("Players::You",)),
    (
        re.compile(r"\b(?:you don't|an opponent) controls?\b", re.I),
        ("EachOpponent", NOT_YOURS),
    ),
)
CHOOSE: re.Pattern[str] = re.compile(
    r"^(?:[^:.]*: |(?:[^—.]*— )?(?:When|Whenever|At) [^.]*?, )?"
    r"choose (?:another )?target [^.;:]+\.\s",
    re.IGNORECASE,
)
CHOSEN_TYPES = ("Typed", "Player", "Opponent", "Or")


def reject(kind: str, why: str) -> Unsupported:
    return Unsupported(f"{kind}: {why}", kind)


def link(value: object) -> tuple[Node, Node, object]:
    """A plain link of the chain, its effect and the links after it."""
    node = Node(value, "sub_ability")
    node.expect("kind", "Spell", required=True)
    for key in ("cost", "duration", "condition", "target_prompt"):
        node.expect(key, None)
    for key in ("optional", "optional_targeting", "forward_result", "sorcery_speed"):
        node.expect(key, False)
    node.take("description")
    effect = Node(node.take("effect"), "effect")
    child = node.take("sub_ability")
    node.finish()
    return node, effect, child


def source_of(body: Node, build: Build) -> Target:
    """The head's own target, added to the ability."""
    chosen = target(body.take("target"), build)
    body.finish()
    if not chosen.spec or chosen.kind != "Permanent":
        raise reject("effect:DealDamage.damage_source", "expected a target permanent")
    build.add_target(chosen.spec)
    return chosen


def controlled(words: str, spec: str) -> None:
    """Rejects a target whose words say who controls it where its filter does not."""
    for pattern, said in CONTROLLERS:
        # "You control" is not what `NOT_YOURS` names.
        read = spec if NOT_YOURS in said else spec.replace(NOT_YOURS, "")
        if pattern.search(words) and not any(word in read for word in said):
            raise reject("effect:DealDamage.target", "Phase dropped the controller")


def take_distinct(value: object) -> tuple[object, bool]:
    """The recipient without its `Another` property, which every member of an `Or` must
    then have, and whether it had it."""
    if not isinstance(value, dict):
        return value, False
    copied = cast(Json, json.loads(json.dumps(value)))
    members = items(copied.get("filters")) if tag(copied) == "Or" else [copied]
    found: list[bool] = []
    for member in members:
        properties = member.get("properties") if isinstance(member, dict) else None
        has = isinstance(properties, list) and ANOTHER in properties
        found.append(has)
        if has:
            cast(Json, member)["properties"] = [
                p for p in cast(list[object], properties) if p != ANOTHER
            ]
    if any(found) and not all(found):
        raise reject("effect:DealDamage.target", "`Another` on some members")
    return copied, any(found)


def bite(head: Node, child: object, build: Build) -> tuple[str, ...]:
    _, effect, following = link(child)
    effect.expect("type", "DealDamage", required=True)
    effect.expect("damage_source", "Target", required=True)
    effect.expect("amount", ITS_POWER, required=True)
    recipient = effect.take("target")
    effect.finish()
    text = build.description
    if recipient == PARENT:
        words = BITES_ITSELF.search(text)
        if words is None:
            raise reject("effect:DealDamage.damage_source@wording", "not to itself")
        controlled(words["source"], source_of(head, build).spec)
        to = "target()"
    else:
        words = BITES.search(text)
        if words is None:
            raise reject(
                "effect:DealDamage.damage_source@wording",
                "the text does not say a target deals damage equal to its power",
            )
        controlled(words["source"], source_of(head, build).spec)
        recipient, distinct = take_distinct(recipient)
        if distinct != bool(words["another"]):
            raise reject("effect:DealDamage.target", '"another" differs from the text')
        read = target(recipient, build)
        if not read.spec or read.kind != "Permanent":
            raise reject(
                "effect:DealDamage.damage_source@player",
                "a recipient that is not a permanent",
            )
        controlled(words["rest"] or "", read.spec)
        build.add_target(read.spec + (".distinct()" if distinct else ""))
        to = "nth_target(1)"
    effects = (
        f"damage_from(target(), &Recipients::Permanents({to}), "
        "Amount::Power(target()))",
    )
    if following is None:
        return effects
    # A later link that names "it" could mean either creature.
    if PARENT_REFERENCE.search(json.dumps(following)):
        raise reject("sub_ability.target@second", "a reference after two targets")
    before = len(build.targets)
    after = ability(following, build, parent=True)
    if len(build.targets) != before:
        raise reject("sub_ability.target@second", "a later target")
    return effects + after.effects


def tap_or_untap(head: Node, child: object, build: Build) -> tuple[str, ...]:
    _, effect, following = link(child)
    effect.expect("type", "ChooseOneOf", required=True)
    effect.expect("chooser", {"type": "Controller"}, required=True)
    branches = items(effect.take("branches"))
    effect.finish()
    if following is not None:
        raise reject("effect:ChooseOneOf.SetTapState@chain", "a link after the choice")
    states: list[object] = []
    for branch in branches:
        _, state, after = link(branch)
        states.append(state.take("type"))
        state.expect("target", PARENT, required=True)
        state.finish()
        if after is not None:
            raise reject("effect:ChooseOneOf.SetTapState@chain", "a longer branch")
    if states != ["Tap", "Untap"]:
        raise reject("effect:ChooseOneOf.SetTapState", "expected tap or untap")
    chosen = target(head.take("target"), build)
    head.finish()
    if not chosen.spec or chosen.kind != "Permanent":
        raise reject("effect:ChooseOneOf.SetTapState", "expected a target permanent")
    build.add_target(chosen.spec)
    says_you_may(build)
    return (
        "may(you(), &if_else(Condition::Is(target(), Filter::Tapped), "
        "&Effect::Untap(target()), &Effect::Tap(target())))",
    )


def chooses(raw: object, child: object) -> bool:
    """Whether the head's target is one `heads.read_head` may not take, and every later
    link acts on it."""
    if tag(raw) not in CHOSEN_TYPES or '"Tracked' in json.dumps(child):
        return False
    current = child
    while current is not None:
        if not isinstance(current, dict):
            return False
        effect = current.get("effect")
        if not isinstance(effect, dict) or effect.get("target") != PARENT:
            return False
        current = current.get("sub_ability")
    return True


def leading_target(
    body: Node,
    build: Build,
    child: object,
    duration: object,
    up_to: TargetCounts | None,
    optional: bool,
    test: str,
) -> tuple[str, ...] | None:
    """The effects of a head and its chain, or None to leave it to `heads.read_head`."""
    if not isinstance(child, dict) or duration is not None or up_to or test:
        return None
    effect = child.get("effect")
    kind = tag(effect)
    if kind == "DealDamage" and cast(Json, effect).get("damage_source") == "Target":
        if optional:
            return None
        body.take("type")
        return bite(body, child, build)
    if kind == "ChooseOneOf":
        branches = items(cast(Json, effect).get("branches"))
        if not branches or any(
            not isinstance(b, dict) or tag(b.get("effect")) not in ("Tap", "Untap")
            for b in branches
        ):
            return None
        if not optional or not MAY_TAP.search(build.description):
            raise reject(
                "effect:ChooseOneOf.SetTapState@mandatory", 'not a "you may" choice'
            )
        body.take("type")
        return tap_or_untap(body, child, build)
    raw = body.fields.get("target")
    if optional or not CHOOSE.match(build.description) or not chooses(raw, child):
        return None
    body.take("type")
    chosen = target(body.take("target"), build)
    body.finish()
    if not chosen.spec:
        raise reject("effect:TargetOnly", "a target head that nothing targets")
    build.add_target(chosen.spec)
    return ability(child, build, parent=True).effects


TARGET_HEADS.add(leading_target)

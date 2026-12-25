"""A target that is chosen first and used by the instructions after it.

Phase writes such a target as a `TargetOnly` head. Three shapes are read, each checked
against the sentence that says it, because Phase drops clauses from these chains:

- "You and target opponent each draw a card": the instruction for "you", then for the
  target player. CR 121.2c has the active player draw first, so Vellum's order differs
  only when both libraries matter to each other, which no draw here does.
- "Target creature gains your choice of flying or trample until end of turn":
  `modify_by_choice`, whose controller chooses as the ability resolves (CR 608.2d). It
  chooses among keywords only, so a protection or a counter to choose is left rejected.
- "Choose [any number of / up to two] target creatures. ..." where every later link acts
  on the chosen targets.

`heads.read_head` and `b9_leading_target` take the other heads.
"""

from __future__ import annotations

import json
import re
from typing import cast

from ..build import Build
from ..compose import ability
from ..node import Json, Node, Unsupported, fixed, items, tag
from ..registry import TARGET_HEADS
from ..target_counts import TargetCounts
from ..targets import target

PARENT = {"type": "ParentTarget"}
BOTH = {
    "type": "AnyOf",
    "filters": [{"type": "Controller"}, {"type": "TargetPlayer"}],
}
EACH_DRAW: re.Pattern[str] = re.compile(
    r"(?:^|[:,—] )you and target opponent each draw (?:a|one|two|three|four) cards?\.",
    re.I,
)
# The keywords a choice can grant, by Phase's name.
KEYWORDS: dict[str, str] = {
    "Deathtouch": "DEATHTOUCH",
    "DoubleStrike": "DOUBLE_STRIKE",
    "FirstStrike": "FIRST_STRIKE",
    "Flying": "FLYING",
    "Haste": "HASTE",
    "Indestructible": "INDESTRUCTIBLE",
    "Lifelink": "LIFELINK",
    "Menace": "MENACE",
    "Reach": "REACH",
    "Trample": "TRAMPLE",
    "Vigilance": "VIGILANCE",
}
GAINS_CHOICE: re.Pattern[str] = re.compile(
    r"\btarget [\w ]+? gains your choice of (?P<list>[\w ,]+?) until end of turn\.",
    re.I,
)
# The whole of a "Choose ... target ..." sentence. A word it does not know could be a
# restriction that Phase dropped.
CHOOSE: re.Pattern[str] = re.compile(
    r"^(?:[^:.]*: |(?:When|Whenever|At) [^.]*?, )?"
    r"choose (?:any number of |up to (?:one|two|three|four) (?:other )?"
    r"|two |three |another )?target (?:other )?(?:nonland )?"
    r"(?:(?:artifact |enchantment )?creature|permanent|planeswalker)(?: card)?s?"
    r"(?: you control| you own| you don't control| an opponent controls"
    r"| in your graveyard| in graveyards)?"
    r"(?: that (?:was|were) put there from the battlefield this turn)?\.\s",
    re.I,
)


def reject(why: str) -> Unsupported:
    kind = f"effect:TargetOnly@{why}"
    return Unsupported(f"{kind}: a shape the reader cannot say", kind)


def plain(value: object) -> tuple[Node, object]:
    """The effect of a link with no terms of its own, and the links after it."""
    node = Node(value, "sub_ability")
    node.expect("kind", "Spell", required=True)
    for key in ("cost", "condition", "target_prompt", "multi_target"):
        node.expect(key, None)
    for key in ("optional", "optional_targeting", "forward_result", "sorcery_speed"):
        node.expect(key, False)
    node.take("duration")
    node.take("description")
    node.take("sub_link")
    effect = Node(node.take("effect"), "effect")
    child = node.take("sub_ability")
    node.take("player_scope")
    node.finish()
    return effect, child


def each_draws(body: Node, build: Build, child: object) -> tuple[str, ...]:
    effect, following = plain(child)
    effect.expect("type", "Draw", required=True)
    effect.expect("target", {"type": "ScopedPlayer"}, required=True)
    count = fixed(effect.take("count"), 1, 4)
    effect.finish()
    if following is not None:
        raise reject("each-chain")
    chosen = target(body.take("target"), build)
    body.finish()
    if chosen.players != "target_player()":
        raise reject("each-player")
    build.add_target(chosen.spec)
    return (f"draw(you(), {count})", f"draw(target_player(), {count})")


def granted(branch: object) -> str:
    """The keyword one branch of the choice grants the target."""
    effect, child = plain(branch)
    effect.expect("type", "GenericEffect", required=True)
    effect.expect("target", None)
    effect.expect("duration", "UntilEndOfTurn", required=True)
    statics = items(effect.take("static_abilities"))
    effect.finish()
    if child is not None or len(statics) != 1:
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
    change.expect("type", "AddKeyword", required=True)
    keyword = change.take("keyword")
    change.finish()
    if not isinstance(keyword, str) or keyword not in KEYWORDS:
        raise reject("choice-keyword")
    return keyword


def keyword_choice(body: Node, build: Build, child: object) -> tuple[str, ...]:
    effect, following = plain(child)
    effect.expect("type", "ChooseOneOf", required=True)
    effect.expect("chooser", {"type": "Controller"}, required=True)
    keywords = [granted(branch) for branch in items(effect.take("branches"))]
    effect.finish()
    found = GAINS_CHOICE.search(build.description)
    if found is None:
        raise reject("choice-wording")
    said = [
        word.replace(" ", "").lower()
        for word in re.split(r",\s*(?:or )?| or ", found["list"])
        if word
    ]
    if said != [keyword.lower() for keyword in keywords]:
        raise reject("choice-wording")
    chosen = target(body.take("target"), build)
    body.finish()
    if not chosen.spec or chosen.kind != "Permanent":
        raise reject("choice-target")
    build.add_target(chosen.spec)
    listed = ", ".join(
        f"Modification::AddKeywords(Keywords::{KEYWORDS[k]})" for k in keywords
    )
    effects = (f"modify_by_choice(target(), &[{listed}], Duration::EndOfTurn)",)
    if following is None:
        return effects
    if "ParentTarget" in json.dumps(following):
        raise reject("choice-chain")
    before = len(build.targets)
    after = ability(following, build, parent=True)
    if len(build.targets) != before:
        raise reject("choice-chain")
    return effects + after.effects


def acts_on_chosen(child: object) -> bool:
    """Whether every later link acts on the head's targets."""
    while child is not None:
        if not isinstance(child, dict):
            return False
        link = cast(Json, child)
        effect = link.get("effect")
        if not isinstance(effect, dict) or link.get("player_scope") is not None:
            return False
        acted = cast(Json, effect).get("target")
        statics = items(cast(Json, effect).get("static_abilities") or [])
        on_statics = bool(statics) and all(
            isinstance(s, dict) and s.get("affected") == PARENT for s in statics
        )
        if not on_statics and acted != PARENT:
            return False
        child = link.get("sub_ability")
    return True


def chosen_targets(
    body: Node, build: Build, child: object, up_to: TargetCounts | None
) -> tuple[str, ...]:
    # "Any number of" is a range with no upper limit, which `target` does not write.
    unbounded = up_to is not None and up_to.most is None
    said = "any number of target" in build.description.lower()
    if up_to is not None and unbounded and (up_to.least != 0 or not said):
        raise reject("choose-count")
    chosen = target(body.take("target"), build, None if unbounded else up_to)
    body.finish()
    if not chosen.spec or chosen.kind != "Permanent":
        raise reject("choose-target")
    build.add_target(chosen.spec + (".range(0, u8::MAX)" if unbounded else ""))
    effects = ability(child, build, parent=True).effects
    if len(build.targets) != 1:
        raise reject("choose-later-target")
    return effects


def chosen_first(
    body: Node,
    build: Build,
    child: object,
    duration: object,
    up_to: TargetCounts | None,
    optional: bool,
    test: str,
) -> tuple[str, ...] | None:
    """The effects of the chain, or None to leave the head to the other readers."""
    if not isinstance(child, dict) or optional or test:
        return None
    link = cast(Json, child)
    effect = tag(link.get("effect"))
    if link.get("player_scope") == BOTH and effect == "Draw":
        if up_to or duration or not EACH_DRAW.search(build.description):
            return None
        body.take("type")
        return each_draws(body, build, child)
    if effect == "ChooseOneOf" and "gains your choice of" in build.description:
        if duration not in (None, "UntilEndOfTurn"):
            return None
        branches = items(cast(Json, link["effect"]).get("branches"))
        if up_to or any(
            not isinstance(b, dict) or tag(b.get("effect")) != "GenericEffect"
            for b in branches
        ):
            return None
        body.take("type")
        return keyword_choice(body, build, child)
    if (
        duration is None
        and tag(body.fields.get("target")) in ("Typed", "Or")
        and CHOOSE.match(build.description)
        and acts_on_chosen(child)
    ):
        body.take("type")
        return chosen_targets(body, build, child, up_to)
    return None


# Before `b9_leading_target`, which takes a "Choose target ..." of one target only and
# refuses every other `ChooseOneOf`.
TARGET_HEADS.readers.insert(0, chosen_first)

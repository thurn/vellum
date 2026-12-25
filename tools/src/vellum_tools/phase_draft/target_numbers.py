"""The targets of an ability: how the expressions of a chain name each one by its number, and
whether an ability has as many as its Oracle text says."""

from __future__ import annotations

import json
import re
from typing import cast

from .build import Ability, Build
from .node import Json, Unsupported

# "Target" naming one of an ability's targets, and not "the target of" or "can't be the
# target" about targets in general.
TARGET_WORD: re.Pattern[str] = re.compile(
    r"(?<!\bthe )(?<!\ba )(?<!\bsingle )(?<!\bnew )(?<!\bits )\btarget\b(?! of\b)",
    re.IGNORECASE,
)
PLURAL_TARGETS: re.Pattern[str] = re.compile(r"\btargets\b", re.IGNORECASE)
# A quoted ability that an effect grants, whose targets are its own and none of this
# ability's.
QUOTED: re.Pattern[str] = re.compile(r'"[^"]*"')
# The keyword action whose targets only its reminder text says (CR 701.41a).
SUPPORT: re.Pattern[str] = re.compile(r"\bsupport \d+\b", re.IGNORECASE)
# The references to a target that the effect readers write. The first five name the first
# target without a number; `nth_target(n)`, `nth_target_player(n)` and `SpecIx::new(n)`
# name the target `n`.
TARGET_REFERENCE: re.Pattern[str] = re.compile(
    r"(?<![\w:])(?P<name>target|target_player|its_controller|its_owner"
    r"|deal_damage_to_any_target|nth_target|nth_target_player|SpecIx::new)"
    r"\((?P<number>\d*)\)"
)
UNNUMBERED = ("target", "target_player", "its_controller", "its_owner")
# Builders that name the first target with no form that names another.
FIXED_FIRST: re.Pattern[str] = re.compile(
    r"(?<![\w:])(?:deal_divided|deal_x_divided|distribute_counters"
    r"|prevent_next_damage_to_any_target)\("
)
# A Phase reference to an object or player of an earlier link of the chain.
PARENT_REFERENCE: re.Pattern[str] = re.compile(r'"(?:ParentTarget\w*|Tracked\w*)"')
# A note that a reader of the link numbered its targets itself.
NUMBERED = "targets.numbered"


def named_targets(drafted: Ability, text: object) -> None:
    """Rejects an ability whose targets and Oracle text disagree. Phase sometimes parses
    "Target player draws two cards" as a Draw with no target, which would draft as "draw
    two cards", and "from among them" as a target. Its sentence still says what it
    targets, so a draft with fewer or more targets than the sentence's "target" words
    stops instead. A trigger's sentence is its trigger node's, which other readers also
    draft from, so only an ability's own text is compared."""
    if isinstance(text, str):
        text = QUOTED.sub("", text)
    # "Any number of targets" names a number of targets with one word.
    if not isinstance(text, str) or not text or PLURAL_TARGETS.search(text):
        return
    # "Equip—[cost]" says its target only in the keyword (CR 702.6a).
    if text.startswith("Equip\N{EM DASH}"):
        return
    words = len(TARGET_WORD.findall(text))
    if not words and len(drafted.targets) == 1 and SUPPORT.search(text):
        return
    if words and not drafted.targets:
        raise Unsupported(
            "ability.effect: the sentence names a target the parse dropped",
            "ability.target@dropped",
        )
    if drafted.targets and words != len(drafted.targets):
        raise Unsupported(
            "ability.effect: the targets differ from the sentence's",
            "ability.target@count",
        )


def later_target(raw: object, expression: str, before: int, build: Build) -> str:
    """A link's effect that added a target after the chain's earlier ones, naming its own
    target by its index. Readers write the target an effect adds as the first one
    (`target()`), so it is renumbered to `before`."""
    added = len(build.targets) - before
    if build.noted.pop(NUMBERED, False) and added == 1:
        return expression
    link = cast(Json, raw).get("effect") if isinstance(raw, dict) else raw
    if added != 1 or PARENT_REFERENCE.search(json.dumps(link)):
        raise Unsupported(
            "sub_ability adds a second target", "sub_ability.target@second"
        )
    shifted = shift_targets(expression, before, build, absolute=False)
    if shifted is None or shifted == expression:
        raise Unsupported(
            "sub_ability adds a second target", "sub_ability.target@second"
        )
    return shifted


def shift_targets(
    expression: str, offset: int, build: Build, *, absolute: bool
) -> str | None:
    """`expression` with each reference to a target moved `offset` places later, or None
    when it uses a builder that names the first target implicitly and has no form that
    names another. With `absolute`, numbered references (`nth_target(1)`) move too, as
    when two abilities' targets are joined; without it only the first-target forms the
    effect readers write (`target()`) do."""
    if FIXED_FIRST.search(expression) or (
        not absolute and "SpecIx::new(" in expression
    ):
        return None

    def moved(found: re.Match[str]) -> str:
        name, number = found["name"], found["number"]
        if (name in UNNUMBERED) == bool(number):
            return found[0]
        if name == "target":
            return f"nth_target({offset})"
        if name == "target_player":
            return f"nth_target_player({offset})"
        if name == "its_controller":
            return f"Players::ControllerOf(nth_target({offset}))"
        if name == "its_owner":
            return f"Players::OwnerOf(nth_target({offset}))"
        if name == "deal_damage_to_any_target":
            build.uses.add("use vellum_card::SpecIx;")
            return (
                f"Effect::DealDamage {{ to: Recipients::target(SpecIx::new({offset})), "
                f"amount: Amount::Fixed({number}) }}"
            )
        if not absolute:
            return found[0]
        return f"{name}({int(number) + offset})"

    return TARGET_REFERENCE.sub(moved, expression)

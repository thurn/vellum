"""The `BlocksOrBecomesBlocked` and `AttackerUnblocked` trigger modes.

`BlocksOrBecomesBlocked` is "Whenever [this creature] blocks or becomes blocked [by a
creature]", of the permanent with the ability or of the creature it is attached to. With no
`valid_target` the trigger names no other creature (`by: None`). With one it goes off once
for each opposing creature that the filter accepts (CR 509.3d), which `b13_trigsubj.blocking`
reads for the permanent itself and this module for an attached creature. "Destroy that
creature at end of combat" is a delayed ability that carries that creature, which this module
reads when it is the whole effect.

`AttackerUnblocked` is "Whenever this creature attacks and isn't blocked",
`Trigger::ATTACKS_AND_ISNT_BLOCKED`, read for the permanent with the ability only.
"""

from __future__ import annotations

import re

from ..build import Ability, Build
from ..delayed import PLACEHOLDER
from ..node import Node, Unsupported, node_kind
from ..registry import TRIGGERS
from ..trigger_events import ATTACHED, BATTLEFIELD, SELF, expect_plain, finish
from .b13_trigsubj import (
    BLOCK_WORDING,
    MORE_THAN_A_FILTER,
    NEEDS_PROPERTY,
    blocking,
    lasting,
    object_filter,
    triggered,
)

EVENT: str = "BlocksOrBecomesBlocked"
NO_OTHER: re.Pattern[str] = re.compile(
    r"^(?:Whenever|When) (?P<subject>[^,]+?) blocks or becomes blocked(?:, |$)"
)
UNBLOCKED: re.Pattern[str] = re.compile(
    r"^(?:Whenever|When) (?:~|this creature) attacks and isn't blocked(?:, |$)"
)
# The fields of an ability node that say nothing when null or false.
SILENT: tuple[str, ...] = (
    "cost",
    "sub_ability",
    "duration",
    "description",
    "target_prompt",
    "condition",
    "optional_targeting",
    "optional",
    "forward_result",
    "sorcery_speed",
)
DESTROY_WORDS: str = ", destroy that creature at end of combat."
# The words for each subject that Phase's `valid_card` names.
SUBJECT_WORDS: dict[str, re.Pattern[str]] = {
    "SelfRef": re.compile(r"~|this creature"),
    "AttachedTo": re.compile(r"(?:equipped|enchanted) creature"),
}


def refuse(event: str, why: str) -> Unsupported:
    return Unsupported(
        f"trigger.{event}: {why}", node_kind("trigger", f"{event}.{why}")
    )


def agrees(valid_card: object, words: str) -> bool:
    """Whether the words before the event name the subject that `valid_card` is."""
    for subject, pattern in (("SelfRef", SELF), ("AttachedTo", ATTACHED)):
        if valid_card == pattern:
            return SUBJECT_WORDS[subject].fullmatch(words) is not None
    return False


def attached_by(node: Node, build: Build) -> list[Ability]:
    """ "Whenever equipped creature blocks or becomes blocked by a [filter] creature"."""
    found = BLOCK_WORDING.match(build.description)
    if found is None or found["verb"] != "blocks or becomes blocked by":
        raise refuse(EVENT, "wording")
    node.expect("valid_card", ATTACHED, required=True)
    other = node.take("valid_target")
    what = found["what"]
    properties = other.get("properties") if isinstance(other, dict) else None
    if MORE_THAN_A_FILTER.search(what) or (
        NEEDS_PROPERTY.search(what) and not properties
    ):
        raise refuse(EVENT, "wording")
    code = lasting(object_filter(other, EVENT, build))
    node.expect("batched", False)
    node.expect("destination", None)
    expect_plain(node, zones=BATTLEFIELD)
    head = (
        f"Trigger::of(vellum_card::TriggerEvent::{EVENT} {{ by: Some(&{code}) }}, "
        "vellum_card::Subject::AttachedTo)"
    )
    return finish(node, build, triggered(head))


def silent(value: object, said: str) -> object:
    """An ability node's `said` field when its other fields say nothing, else None."""
    if not isinstance(value, dict) or value.get("kind") != "Spell":
        return None
    if any(value.get(key) not in (None, False) for key in SILENT if key != said):
        return None
    if set(value) - {"kind", "effect", *SILENT}:
        return None
    return value.get(said)


def destroys_later(execute: object) -> bool:
    later = silent(execute, "effect")
    if not isinstance(later, dict):
        return False
    nested = later.get("effect")
    return {**later, "effect": None} == {
        "type": "CreateDelayedTrigger",
        "condition": {"type": "AtNextPhase", "phase": "EndCombat"},
        "uses_tracked_set": False,
        "effect": None,
    } and silent(nested, "effect") == {
        "type": "Destroy",
        "target": {"type": "ParentTarget"},
        "cant_regenerate": False,
    }


def destroy_later(node: Node, build: Build) -> list[Ability]:
    """ "Whenever [this creature] blocks or becomes blocked by a [filter] creature, destroy
    that creature at end of combat." """
    found = BLOCK_WORDING.match(build.description)
    if (
        found is None
        or found["verb"] != "blocks or becomes blocked by"
        or build.description[found.end() - 2 :] != DESTROY_WORDS
        or MORE_THAN_A_FILTER.search(found["what"])
    ):
        raise refuse(EVENT, "wording")
    node.expect("valid_card", SELF, required=True)
    other = node.take("valid_target")
    properties = other.get("properties") if isinstance(other, dict) else None
    if NEEDS_PROPERTY.search(found["what"]) and not properties:
        raise refuse(EVENT, "wording")
    code = lasting(object_filter(other, EVENT, build))
    node.expect("batched", False)
    node.expect("destination", None)
    node.expect("optional", False)
    node.expect("unless_pay", None)
    expect_plain(node, zones=BATTLEFIELD)
    node.take("execute")
    build.delayed.append(
        "Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, "
        "Players::EachPlayer).next()).effect(&destroy(Objects::Carried))"
    )
    effect = f"delay_with({PLACEHOLDER}{len(build.delayed) - 1}, Objects::TriggeredOn)"
    head = triggered(f"Trigger::blocks_or_becomes_blocked_by(&{code})")
    return [Ability(head, (effect,))]


def blocks_or_blocked(node: Node, build: Build) -> list[Ability]:
    valid_card = node.fields.get("valid_card")
    if node.fields.get("valid_target") is not None:
        if valid_card == ATTACHED:
            return attached_by(node, build)
        if destroys_later(node.fields.get("execute")):
            return destroy_later(node, build)
        return blocking(node, build)
    found = NO_OTHER.match(build.description)
    if found is None or not agrees(valid_card, found["subject"]):
        raise refuse(EVENT, "wording")
    node.take("valid_card")
    node.expect("batched", False)
    node.expect("destination", None)
    expect_plain(node, zones=BATTLEFIELD)
    if valid_card == SELF:
        head = "Ability::triggered(&Trigger::BLOCKS_OR_BECOMES_BLOCKED)"
    else:
        head = triggered(
            f"Trigger::of(vellum_card::TriggerEvent::{EVENT} {{ by: None }}, "
            "vellum_card::Subject::AttachedTo)"
        )
    return finish(node, build, head)


def unblocked(node: Node, build: Build) -> list[Ability]:
    if UNBLOCKED.match(build.description) is None:
        raise refuse("AttackerUnblocked", "wording")
    node.expect("valid_card", SELF, required=True)
    node.expect("batched", False)
    node.expect("destination", None)
    expect_plain(node, zones=BATTLEFIELD)
    return finish(node, build, "Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED)")


TRIGGERS.register(EVENT, blocks_or_blocked)
TRIGGERS.register("AttackerUnblocked", unblocked)

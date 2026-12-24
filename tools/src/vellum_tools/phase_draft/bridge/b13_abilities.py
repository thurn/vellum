"""Lost abilities, lists of subtypes and a choice of keywords.

Vellum's only either-or instruction is `modify_by_choice`, which gives one of several
keywords. A `ChooseOneOf` is read only when every branch is such a grant of one keyword
to the same objects for the same time, and every other either-or is left unsupported.
"""

from __future__ import annotations

import re

from ..build import Build
from ..compose import ability
from ..node import TYPES, Node, Unsupported, node_kind
from ..registry import EFFECTS, MODIFICATIONS
from ..statics import ADDITION, BECOMES, union
from ..targets import type_filter

LOSES_AND_IS: re.Pattern[str] = re.compile(
    r"\bloses? all (?:other )?abilities and (?:is|are) an? |"
    r"\b(?:is|are) an? [^.]*\band loses? all (?:other )?abilities",
    re.IGNORECASE,
)
# One branch as `compose.ability` drafts it: a grant of one keyword.
KEYWORD_GRANT: re.Pattern[str] = re.compile(
    r"modify\((?P<objects>.+), "
    r"&\[(?P<choice>Modification::AddKeywords\(Keywords::[A-Z_]+\))\], "
    r"(?P<until>Duration::\w+)\)"
)


def lose_all_abilities(node: Node, build: Build) -> str:
    return "Modification::LoseAllAbilities"


def becomes_without_abilities(text: str) -> bool:
    """Whether "is a [type]" replaces the old colors and types because the same sentence
    takes the abilities away, as "loses all abilities and is a blue Frog" does (CR
    205.1a). "In addition to" is for the caller to rule out first."""
    return bool(LOSES_AND_IS.search(text))


def set_card_types(node: Node, build: Build) -> str:
    """`SetCardTypes`: "is a [types]" and loses every other card type."""
    cores = node.take("core_types")
    if (
        not isinstance(cores, list)
        or not cores
        or any(not isinstance(core, str) or core not in TYPES for core in cores)
    ):
        raise Unsupported(
            f"SetCardTypes: unsupported {cores!r}", "SetCardTypes.core_types"
        )
    if ADDITION.search(build.description) or not (
        BECOMES.search(build.description)
        or becomes_without_abilities(build.description)
    ):
        raise Unsupported(
            "SetCardTypes: the text does not say it replaces the card types",
            "SetCardTypes@text",
        )
    flags = union([TYPES[core] for core in cores])
    return f"Modification::SetTypes({flags})"


def any_subtype(value: object, kind: str, zoned: bool, targeted: bool) -> str:
    """A `type_filters` entry `{"AnyOf": [..]}`, as "Assassins, Mercenaries, ..."."""
    if not isinstance(value, list) or len(value) < 2:
        raise Unsupported(
            f"target.type_filters: unsupported AnyOf {value!r}", "type_filters:AnyOf"
        )
    options = [type_filter(entry, kind, zoned, targeted) for entry in value]
    if not all(options):
        raise Unsupported(
            "target.type_filters: an AnyOf member that names no filter",
            "type_filters:AnyOf",
        )
    return f"Filter::AnyOf(&[{', '.join(options)}])"


def choose_one_of(code: Node, build: Build) -> str:
    scope = build.scope
    if scope.all_players or scope.up_to is not None:
        raise Unsupported(
            "effect.ChooseOneOf: unsupported scope", "effect:ChooseOneOf.scope"
        )
    chooser = Node(code.take("chooser"), "chooser")
    chooser.expect("type", "Controller", required=True)
    chooser.finish()
    branches = code.take("branches")
    if not isinstance(branches, list) or len(branches) < 2:
        raise Unsupported("effect.branches: unsupported value", "effect.branches")
    # Each branch is read with this effect's own "may" and text put back after.
    saved = (build.description, build.optional, build.chose_itself)
    grants: list[re.Match[str]] = []
    for branch in branches:
        # A branch's `description` is only its words of the sentence ("gain Flying"), so
        # its readers are given the whole sentence, which names what gains.
        if isinstance(branch, dict):
            branch = {k: v for k, v in branch.items() if k != "description"}
        effects = ability(branch, build, parent=True).effects
        build.description, build.optional, build.chose_itself = saved
        grant = KEYWORD_GRANT.fullmatch(effects[0]) if len(effects) == 1 else None
        if grant is None:
            raise Unsupported(
                "effect.branches: a branch that does not give one keyword",
                node_kind("effect:ChooseOneOf.branch", branch_type(branch)),
            )
        grants.append(grant)
    if len({(grant["objects"], grant["until"]) for grant in grants}) != 1:
        raise Unsupported(
            "effect.branches: branches with different objects or durations",
            "effect:ChooseOneOf.branches",
        )
    choices = ", ".join(grant["choice"] for grant in grants)
    first = grants[0]
    # The ability's own `duration` repeats the one each branch states.
    if scope.duration not in (None, "UntilEndOfTurn") or (
        scope.duration and first["until"] != "Duration::EndOfTurn"
    ):
        raise Unsupported(
            "effect.ChooseOneOf: a duration the branches do not state",
            "effect:ChooseOneOf.duration",
        )
    return f"modify_by_choice({first['objects']}, &[{choices}], {first['until']})"


def branch_type(branch: object) -> object:
    effect = Node(branch, "branch").take("effect")
    return Node(effect, "effect").take("type")


MODIFICATIONS.register("RemoveAllAbilities", lose_all_abilities)
MODIFICATIONS.register("SetCardTypes", set_card_types)
EFFECTS.register("ChooseOneOf", choose_one_of)

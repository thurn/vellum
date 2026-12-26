"""Combat rules Phase writes as static abilities and grants.

- "Can't attack or block alone" is Phase's `CombatAlone` mode, one static for each verb:
  Vellum says one `Governed::Alone` of this creature.
- "Assigns combat damage equal to its toughness rather than its power" is an
  `AssignDamageFrom` modification. Vellum says it as `Governed::AssignsCombatDamage`, a rule
  change, so the other modifications of its sentence stay a continuous effect and the rule
  joins their paragraph. A grant of it to a target or this creature is a `change_rule`.
- "Creatures can't attack you or planeswalkers you control." is
  `Governed::AttackYouOrYourPlaneswalkers` of a filter's creatures. A ban on attacking the
  player alone, and one of an enchanted creature, are refused: the engine has neither.
- "Gains haste until end of turn and can't be blocked this turn" is a `Continuous` grant
  with an `AddStaticMode`: a `modify` for the keywords and a `change_rule` for the ban.
"""

from __future__ import annotations

import copy
import re

from ..build import Ability, Build
from ..node import Node, Unsupported, items, tag
from ..registry import GENERIC_EFFECT_HEADS, STATIC_LISTS
from ..statics import effect_objects, effect_until, generic_effect, static
from ..statics_rules import quiet, rule
from ..targets import filter_of
from .b13_attached import host_condition, is_attached
from .b13_blocks import quality

CREATURE = "Filter::Types(Types::CREATURE)"
SUBJECT = r"(?:~|This creature)"
ALONE: dict[frozenset[str], str] = {
    frozenset({"Attack"}): "attack",
    frozenset({"Block"}): "block",
    frozenset({"Attack", "Block"}): "attack or block",
}
TOUGHNESS_SAID = "combat damage equal to its toughness rather than its power"
BAN_SAID: re.Pattern[str] = re.compile(
    r"can't attack you or planeswalkers you control\.$"
)
WAIVER = "CanAttackWithDefender"


def refused(kind: str, why: str) -> Unsupported:
    return Unsupported(f"{kind}: {why}", kind)


def copied(node: Node, build: Build) -> Node:
    """A copy to read, so that the list reader still finds each node's description."""
    fields = copy.deepcopy(node.fields)
    description = fields.pop("description", None)
    build.description = description if isinstance(description, str) else ""
    return Node(fields, "static")


def alone_action(node: Node) -> str | None:
    mode = node.fields.get("mode")
    if not isinstance(mode, dict) or set(mode) != {"CombatAlone"}:
        return None
    fields = Node(mode["CombatAlone"], "static:CombatAlone")
    action = fields.take("action")
    fields.expect("requirement", "NeedsCompanion", required=True)
    fields.finish()
    if action not in ("Attack", "Block"):
        raise refused("static:CombatAlone.action", f"unsupported {action!r}")
    return str(action)


def alone(nodes: list[Node], build: Build) -> tuple[set[int], list[Ability]] | None:
    sentences: dict[str, list[tuple[int, str]]] = {}
    for index, node in enumerate(nodes):
        action = alone_action(node)
        if action is not None:
            text = str(node.fields.get("description") or "")
            sentences.setdefault(text, []).append((index, action))
    consumed: set[int] = set()
    drafted: list[Ability] = []
    for text, found in sentences.items():
        actions = frozenset(action for _, action in found)
        verbs = ALONE[actions]
        if not re.fullmatch(rf"{SUBJECT} can't {verbs} alone\.", text):
            raise refused("static:CombatAlone.wording", f"unsupported {text!r}")
        for index, _ in found:
            node = copied(nodes[index], build)
            node.take("mode")
            node.expect("condition", None)
            node.expect("affected", {"type": "SelfRef"}, required=True)
            quiet(node, "CombatAlone")
            node.finish()
            consumed.add(index)
        what = (
            f"Governed::Alone {{ attack: {str('Attack' in actions).lower()}, "
            f"block: {str('Block' in actions).lower()}, creatures: Objects::This }}"
        )
        drafted.append(Ability(f"Ability::rule_change(&{rule(what, 'AsUsual')})"))
    return (consumed, drafted) if consumed else None


def assigns_toughness(value: object) -> bool:
    """Whether a modification is the toughness assignment; another basis is refused."""
    if tag(value) != "AssignDamageFrom":
        return False
    fields = Node(value, "modification:AssignDamageFrom")
    fields.take("type")
    basis = fields.take("basis")
    fields.finish()
    if basis != "Toughness":
        raise refused("modification:AssignDamageFrom.basis", f"unsupported {basis!r}")
    return True


def damage_subject(value: object, build: Build) -> tuple[str, str | None]:
    """The `Objects` that assign by toughness, and the condition an enchanted or equipped
    creature must meet."""
    kind = "modification:AssignDamageFrom.affected"
    if value == {"type": "SelfRef"}:
        return "Objects::This", None
    if is_attached(value):
        return "Objects::AttachedTo", host_condition(value, build)
    node = Node(value, "static_affected")
    node.expect("type", "Typed", required=True)
    expression = filter_of(node, build)
    node.finish()
    if CREATURE not in expression:
        raise refused(kind, "affected other than creatures")
    return f"Objects::All {{ zone: Zone::Battlefield, filter: {expression} }}", None


def damage_static(
    nodes: list[Node], build: Build
) -> tuple[set[int], list[Ability]] | None:
    consumed: set[int] = set()
    drafted: list[Ability] = []
    for index, original in enumerate(nodes):
        parts = items(original.fields.get("modifications", []))
        if not any(tag(part) == "AssignDamageFrom" for part in parts):
            continue
        if original.fields.get("mode") != "Continuous":
            continue
        text = str(original.fields.get("description") or "")
        if TOUGHNESS_SAID not in text:
            raise refused(
                "modification:AssignDamageFrom.wording", "unsupported wording"
            )
        others = [part for part in parts if not assigns_toughness(part)]
        node = copied(original, build)
        node.take("mode")
        node.expect("condition", None)
        node.take("modifications")
        affected = node.take("affected")
        for key in ("affected_zone", "effect_zone"):
            node.expect(key, None)
        node.expect("active_zones", [])
        node.expect("characteristic_defining", False)
        node.finish()
        about, condition = damage_subject(affected, build)
        builder = (
            "Ability::rule_change(&assigns_combat_damage("
            f"{about}, Assigns::Toughness))"
        )
        if condition is not None:
            builder += f".only_if(&{condition})"
        if others:
            rest = copy.deepcopy(original.fields)
            rest["modifications"] = others
            drafted.append(static(rest, build))
            build.description = text
            builder += ".in_paragraph_before()"
        drafted.append(Ability(builder))
        consumed.add(index)
        for also, other in enumerate(nodes):
            if (
                other.fields.get("mode") == WAIVER
                and other.fields.get("description") == text
            ):
                waiver = static(copy.deepcopy(other.fields), build)
                drafted.append(
                    Ability(f"{waiver.builder}.in_paragraph_before()", waiver.effects)
                )
                consumed.add(also)
    return (consumed, drafted) if consumed else None


def attack_ban(
    nodes: list[Node], build: Build
) -> tuple[set[int], list[Ability]] | None:
    consumed: set[int] = set()
    drafted: list[Ability] = []
    for index, original in enumerate(nodes):
        if (
            original.fields.get("mode") != "CantAttack"
            or original.fields.get("attack_defended") != "PlayerOrPlaneswalker"
        ):
            continue
        node = copied(original, build)
        affected = node.fields.get("affected")
        if is_attached(affected) or not BAN_SAID.search(build.description):
            continue
        node.take("mode")
        node.take("attack_defended")
        node.take("affected")
        node.expect("condition", None)
        quiet(node, "CantAttack")
        node.finish()
        typed = Node(affected, "static_affected")
        typed.expect("type", "Typed", required=True)
        expression = filter_of(typed, build)
        typed.finish()
        if CREATURE not in expression:
            raise refused("static.attack_defended.affected", "other than creatures")
        what = (
            "Governed::AttackYouOrYourPlaneswalkers("
            f"Objects::All {{ zone: Zone::Battlefield, filter: {expression} }})"
        )
        drafted.append(Ability(f"Ability::rule_change(&{rule(what, 'Never')})"))
        consumed.add(index)
    return (consumed, drafted) if consumed else None


def only_static(code: Node) -> dict[str, object] | None:
    statics = code.fields.get("static_abilities")
    if (
        not isinstance(statics, list)
        or len(statics) != 1
        or not isinstance(statics[0], dict)
        or statics[0].get("mode") != "Continuous"
    ):
        return None
    return statics[0]


def granted_objects(code: Node, build: Build, kind: str) -> tuple[str, str]:
    """The creature a grant is about and how long it lasts."""
    if build.scope.all_players:
        raise refused(f"{kind}.player_scope", "for each player")
    grant = Node(items(code.take("static_abilities"))[0], "generic static")
    grant.expect("mode", "Continuous", required=True)
    objects = effect_objects(code, grant, build)
    if objects not in ("this()", "target()", "Objects::Those"):
        raise refused(f"{kind}.affected", f"unsupported subject {objects}")
    for key in ("condition", "affected_zone", "effect_zone"):
        grant.expect(key, None)
    grant.expect("active_zones", [])
    grant.expect("characteristic_defining", False)
    grant.take("description")
    grant.take("modifications")
    grant.finish()
    return objects, effect_until(code, build)


def granted_toughness(code: Node, build: Build) -> str | None:
    """ "Target creature assigns combat damage equal to its toughness ... this turn." """
    value = only_static(code)
    parts = items(value.get("modifications", [])) if value else []
    if len(parts) != 1 or not assigns_toughness(parts[0]):
        return None
    if "toughness rather than its power" not in build.description:
        raise refused("modification:AssignDamageFrom.wording", "unsupported wording")
    objects, until = granted_objects(code, build, "modification:AssignDamageFrom")
    return (
        f"change_rule(&assigns_combat_damage({objects}, Assigns::Toughness), {until})"
    )


def granted_evasion(code: Node, build: Build) -> str | None:
    """Keywords and "can't be blocked (by ...)" granted in one sentence."""
    value = only_static(code)
    parts = items(value.get("modifications", [])) if value else []
    bans = [part for part in parts if tag(part) == "AddStaticMode"]
    keywords = [part for part in parts if tag(part) == "AddKeyword"]
    if len(bans) != 1 or not keywords or len(bans) + len(keywords) != len(parts):
        return None
    ban = Node(bans[0], "modification:AddStaticMode")
    ban.take("type")
    mode = ban.take("mode")
    ban.finish()
    blockers = isinstance(mode, dict) and set(mode) == {"CantBeBlockedBy"}
    if mode != "CantBeBlocked" and not blockers:
        return None
    if "can't be blocked" not in build.description:
        raise refused("modification:AddStaticMode.wording", "unsupported wording")
    assert value is not None
    code.fields["static_abilities"] = [{**value, "modifications": keywords}]
    modified = generic_effect(code, build)
    found = re.fullmatch(
        r"modify\((this\(\)|target\(\)|Objects::Those), .*, (Duration::\w+)\)",
        modified,
    )
    if found is None:
        raise refused("modification:AddStaticMode.affected", "unsupported subject")
    objects, until = found[1], found[2]
    if blockers:
        assert isinstance(mode, dict)
        fields = Node(mode["CantBeBlockedBy"], "CantBeBlockedBy")
        by = quality(fields.take("filter"), build, "CantBeBlockedBy")
        fields.finish()
        ruled = f"blocked_by({objects}, BlockedBy::Matching(&{by}))"
        banned = f"change_rule(&{ruled}, {until})"
    else:
        what = f"Governed::BeBlocked({objects})"
        banned = f"change_rule(&{rule(what, 'AsUsual')}, {until})"
    return f"sequence(&[{modified}, {banned}])"


STATIC_LISTS.add(alone)
STATIC_LISTS.add(damage_static)
STATIC_LISTS.add(attack_ban)
GENERIC_EFFECT_HEADS.add(granted_toughness)
GENERIC_EFFECT_HEADS.add(granted_evasion)

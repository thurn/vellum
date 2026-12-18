"""Abilities, their sub-ability chains, mana abilities and replacements."""

from __future__ import annotations

import re

from .amounts import condition as read_condition
from .amounts import cost_facts
from .build import Ability, Build
from .costs import cost, restrictions
from .effects import effect
from .node import COLORS, Node, Unsupported, fixed, items, node_kind, tag
from .registry import FOLDS, GATES, PRODUCED, REPLACEMENTS

TARGET_WORD: re.Pattern[str] = re.compile(r"\btarget\b", re.IGNORECASE)
# Conditions of a sub-ability that make it follow the instruction before.
SUB_CONDITIONS = ("IfYouDo", "WhenYouDo")
PUMP_KEYWORDS = {"FirstStrike": "FIRST_STRIKE", "Haste": "HASTE", "Trample": "TRAMPLE"}


def optional_target_limit(value: object) -> int:
    node = Node(value, "ability.multi_target")
    minimum = node.take("min")
    maximum = node.take("max")
    if (
        type(minimum) is not int
        or minimum != 0
        or type(maximum) is not int
        or maximum not in (1, 2)
    ):
        raise Unsupported("ability.multi_target: expected a range of zero to two")
    node.finish()
    return maximum


def pump_keyword(value: object) -> str:
    """Read the keyword clause that shares the pump's targets and duration."""
    node = Node(value, "pump sub_ability")
    node.expect("kind", "Spell", required=True)
    node.expect("duration", "UntilEndOfTurn", required=True)
    body = Node(node.take("effect"), "pump sub_ability.effect")
    for key in ("cost", "sub_ability", "target_prompt", "condition"):
        node.expect(key, None)
    for key in ("sorcery_speed", "optional_targeting", "optional", "forward_result"):
        node.expect(key, False)
    node.take("description")
    node.finish()

    body.expect("type", "GenericEffect", required=True)
    body.expect("target", None)
    body.expect("duration", "UntilEndOfTurn", required=True)
    statics = items(body.take("static_abilities"))
    body.finish()
    if len(statics) != 1:
        raise Unsupported("pump sub_ability.effect: expected one keyword grant")

    grant = Node(statics[0], "pump keyword")
    grant.expect("mode", "Continuous", required=True)
    # Phase uses SelfRef for the subject of the joined "get ... and gain ..." clause.
    grant.expect("affected", {"type": "SelfRef"}, required=True)
    for key in ("condition", "affected_zone", "effect_zone"):
        grant.expect(key, None)
    grant.expect("active_zones", [])
    grant.expect("characteristic_defining", False)
    grant.take("description")
    modifications = items(grant.take("modifications"))
    grant.finish()
    if len(modifications) != 1:
        raise Unsupported("pump keyword: expected one modification")
    modification = Node(modifications[0], "pump keyword modification")
    modification.expect("type", "AddKeyword", required=True)
    keyword = modification.take("keyword")
    modification.finish()
    if not isinstance(keyword, str) or keyword not in PUMP_KEYWORDS:
        raise Unsupported(f"pump keyword: unsupported {keyword!r}")
    return PUMP_KEYWORDS[keyword]


def gate(condition: object, path: str) -> str:
    """The `GATES` key of a non-null condition, or a rejection of the field."""
    key = tag(condition)
    if key not in GATES:
        raise Unsupported(
            f"{path}.condition: unsupported value {condition!r}", f"{path}.condition"
        )
    return str(key)


def gated(condition: object, build: Build, expression: str) -> str:
    if condition is None:
        return expression
    reader = GATES.reader(tag(condition))
    return reader(Node(condition, "condition"), build, expression)


def ability(
    value: object, build: Build | None = None, trigger: str = "", parent: bool = False
) -> Ability:
    build = build if build is not None else Build()
    if not parent:
        build.new_ability()
    node = Node(value, "ability")
    kind = node.take("kind")
    activation = node.take("cost")
    duration = node.take("duration")
    child = node.take("sub_ability")
    multi_target = node.take("multi_target")
    distribute = node.take("distribute")
    up_to = 0
    optional_targeting = node.take("optional_targeting", False)
    if type(optional_targeting) is not bool:
        raise Unsupported("ability.optional_targeting: expected a boolean")
    if optional_targeting and distribute is not None:
        raise Unsupported("ability.optional_targeting beside distribute")
    if multi_target is not None and distribute is None:
        if kind != "Spell" or trigger or parent:
            raise Unsupported("ability.multi_target: expected a top-level spell")
        up_to = optional_target_limit(multi_target)
        # Phase writes "up to one target" as both flags, a range of zero to one.
        if optional_targeting and up_to != 1:
            raise Unsupported("ability.optional_targeting beside a wider range")
    elif optional_targeting:
        # "Up to one target": the effect reader reads its target with a limit of one.
        up_to = 1
    body = Node(node.take("effect"), "effect")
    player_scope = node.take("player_scope")
    # A Phase sub-ability can depend on the enclosing player scope.
    if player_scope is not None and (
        player_scope != {"type": "All"}
        or body.fields.get("type") != "LoseLife"
        or child is not None
    ):
        raise Unsupported(
            f"ability.player_scope: unsupported value {player_scope!r} for this ability"
        )
    description = node.take("description")
    if isinstance(description, str) and description:
        build.description = description
    elif not parent and not trigger:
        build.description = ""
    condition = original = node.take("condition")
    follows = tag(condition) if parent else None
    if follows in SUB_CONDITIONS:
        condition = None
    if not parent and kind == "Activated":
        build.cost_types, build.cost_has_x = cost_facts(activation)
    # A gate changes the ability's builder, which a sub-ability does not have.
    if condition is not None and (parent or not gate(condition, "ability")):
        raise Unsupported(
            f"ability.condition: unsupported value {condition!r}", "ability.condition"
        )
    node.expect("target_prompt", None)
    node.expect("optional", False)
    node.expect("forward_result", False)
    sorcery_speed = node.take("sorcery_speed", False)
    restricted = node.take("activation_restrictions")
    node.finish()
    if restricted is not None and (kind != "Activated" or parent or trigger):
        raise Unsupported(
            "ability.activation_restrictions: expected an activated ability",
            "ability.activation_restrictions",
        )
    if kind == "Activated" and not parent and not trigger:
        payment = cost(activation, build)
        if body.fields.get("type") == "Mana":
            if child is not None or duration is not None or sorcery_speed:
                raise Unsupported(
                    "mana ability has a sub_ability, duration or timing limit"
                )
            body.expect("type", "Mana")
            produced = Node(body.take("produced"), "mana produced")
            produced_kind = produced.take("type")
            if produced_kind not in PRODUCED:
                raise Unsupported(
                    f"mana produced.type: unsupported value {produced_kind!r}",
                    node_kind("mana_produced", produced_kind),
                )
            mana = PRODUCED.reader(produced_kind)(produced, build, payment)
            produced.finish()
            body.finish()
            if restricted is not None:
                mana = restrictions(restricted, mana, build)
            return Ability(gated(condition, build, mana))
        builder = f"Ability::activated({payment})"
        if sorcery_speed is True:
            builder += ".as_a_sorcery()"
        elif sorcery_speed is not False:
            raise Unsupported("ability.sorcery_speed: expected a boolean")
        if restricted is not None:
            builder = restrictions(restricted, builder, build)
    elif (
        (kind == "Spell" or (kind == "Activated" and parent))
        and activation is None
        and sorcery_speed is False
    ):
        builder = trigger or "Ability::spell()"
    else:
        raise Unsupported(
            f"ability.kind: unsupported {kind!r} with this cost or timing"
        )
    builder = gated(condition, build, builder)
    keyword = ""
    if (
        up_to
        and multi_target is not None
        and child is not None
        and duration is None
        and body.fields.get("type") == "Pump"
    ):
        keyword = pump_keyword(child)
        duration = "UntilEndOfTurn"
        child = None
    outer = build.targets
    if follows == "WhenYouDo":
        # The reflexive ability chooses its own targets after the instruction (CR 603.12).
        build.targets = []
    folded = fold(body, duration, child, build) if not parent else None
    if optional_targeting and folded is not None:
        raise Unsupported("ability.optional_targeting on a folded chain")
    targets_before = len(build.targets)
    if folded is not None:
        drafted = Ability(builder, (folded,), tuple(build.targets))
    else:
        expression = effect(
            body,
            build,
            duration,
            up_to,
            keyword,
            all_players=player_scope is not None,
            distribute=distribute,
            multi_target=multi_target if distribute is not None else None,
        )
        if optional_targeting and not any(
            spec.startswith("TargetSpec::up_to")
            for spec in build.targets[targets_before:]
        ):
            # The effect reader named no target that could be left out.
            raise Unsupported(
                "ability.optional_targeting: the effect has no optional target",
                "ability.optional_targeting",
            )
        effects: tuple[str, ...] = (expression,)
        if child is not None:
            following = ability(child, build, parent=True)
            if len(build.targets) > 1:
                raise Unsupported("sub_ability adds a second target")
            effects += following.effects
        drafted = Ability(builder, effects, tuple(build.targets))
    if follows is not None:
        drafted = follow(follows, original, drafted, build, outer)
    # Phase sometimes parses "Target player draws two cards" as a Draw with no target, which
    # would draft as "draw two cards". Its sentence still says "target", so stop instead.
    if (
        not parent
        and not drafted.targets
        and TARGET_WORD.search(str(description or ""))
    ):
        raise Unsupported(
            "ability.effect: the sentence names a target the parse dropped"
        )
    return drafted


def follow(
    kind: object,
    original: object,
    drafted: Ability,
    build: Build,
    outer: list[str],
) -> Ability:
    """A sub-ability that runs only when the instruction before did what it says: "if you
    do" is `if_then(if_you_do(), ..)`, and "when you do" is a reflexive triggered ability
    placed after the card's own (CR 603.12)."""
    if kind == "IfYouDo":
        result = f"if_then({read_condition(original, build)}, &{drafted.effect_expression()})"
        return Ability(drafted.builder, (result,), drafted.targets)
    reflexive = Ability(
        "Ability::triggered(&Trigger::REFLEXIVE)", drafted.effects, tuple(build.targets)
    )
    build.targets = outer
    build.following.append(reflexive.expression())
    index = build.next_index()
    return Ability(drafted.builder, (f"reflexive(Condition::Did, {index})",), ())


def fold(body: Node, duration: object, child: object, build: Build) -> str | None:
    """One effect for a whole sub-ability chain from the first fold in `FOLDS` that
    accepts it, or None. The chain's first node holds the top ability's `effect` and
    `duration`, whose other fields are already read; each later node is a whole
    sub-ability, `sub_ability` included."""
    if child is None or not FOLDS:
        return None
    chain: list[object] = [{"effect": dict(body.fields), "duration": duration}]
    while isinstance(child, dict):
        chain.append(child)
        child = child.get("sub_ability")
    for reader in FOLDS:
        targets = list(build.targets)
        result = reader([Node(link, "ability") for link in chain], build)
        if result is not None:
            return result
        build.targets = targets
    return None


def replacement(value: object, build: Build | None = None) -> Ability:
    build = build if build is not None else Build()
    node = Node(value, "replacement")
    event = node.take("event", "Moved")
    if event not in REPLACEMENTS:
        raise Unsupported(
            f"replacement.event: unsupported {event!r}", node_kind("replacement", event)
        )
    result = REPLACEMENTS.reader(event)(node, build)
    node.finish()
    return result


def enters_tapped(node: Node, build: Build) -> Ability:
    node.expect("mode", {"type": "Mandatory"})
    node.expect("valid_card", {"type": "SelfRef"})
    node.expect("condition", None)
    node.take("description")
    execute = Node(node.take("execute"), "replacement.execute")
    execute.expect("kind", "Spell")
    execute.expect("effect", {"type": "Tap", "target": {"type": "SelfRef"}})
    for key in (
        "cost",
        "sub_ability",
        "duration",
        "description",
        "target_prompt",
        "condition",
    ):
        execute.expect(key, None)
    for key in ("sorcery_speed", "optional_targeting", "optional", "forward_result"):
        execute.expect(key, False)
    execute.finish()
    return Ability("Ability::replacing(&Replacement::ENTERS_TAPPED)")


def mana_ability(payment: str, produced: str) -> str:
    if payment == "Cost::TAP":
        return f"Ability::tap_for_mana({produced})"
    return f"Ability::mana({payment}, {produced})"


def fixed_color(node: Node, build: Build, payment: str) -> str:
    colors = items(node.take("colors"))
    if len(colors) != 1 or not isinstance(colors[0], str) or colors[0] not in COLORS:
        raise Unsupported("mana produced.colors: expected one mana of one color")
    return mana_ability(payment, f"ManaSet::one(ManaColor::{colors[0]})")


def colorless(node: Node, build: Build, payment: str) -> str:
    if fixed(node.take("count")) != 1:
        raise Unsupported(
            "mana produced.type: unsupported value 'Colorless'",
            node_kind("mana_produced", "Colorless"),
        )
    return mana_ability(payment, "ManaSet::one(ManaColor::Colorless)")


def any_one_color(node: Node, build: Build, payment: str) -> str:
    count = fixed(node.take("count"))
    options = items(node.take("color_options"))
    if not options or any(not isinstance(c, str) or c not in COLORS for c in options):
        raise Unsupported("mana produced.color_options: unknown mana symbol")
    mask = sum(1 << bit for bit, color in enumerate(COLORS) if color in options)
    produced = (
        f"ManaSet::any_color({count})"
        if mask == 31
        else f"ManaSet {{ colors: {mask:#08b}, amount: {count} }}"
    )
    return mana_ability(payment, produced)


REPLACEMENTS.register("Moved", enters_tapped)
for _key, _reader in (
    ("Fixed", fixed_color),
    ("Colorless", colorless),
    ("AnyOneColor", any_one_color),
):
    PRODUCED.register(_key, _reader)

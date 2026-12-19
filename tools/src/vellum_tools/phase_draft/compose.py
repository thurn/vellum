"""Abilities, their sub-ability chains, mana abilities and replacements."""

from __future__ import annotations

import json
import re
from typing import cast

from . import delayed
from .amounts import condition as read_condition
from .amounts import cost_facts
from .build import Ability, Build
from .costs import cost, restrictions
from .effects import effect
from .node import COLORS, Json, Node, Unsupported, fixed, items, node_kind, tag
from .registry import EFFECTS, FOLDS, GATES, PRODUCED, REPLACEMENTS, Fold
from .heads import read_head
from .targets import filter_of

# "Target" naming one of an ability's targets, and not "the target of" or "can't be the
# target" about targets in general.
TARGET_WORD: re.Pattern[str] = re.compile(
    r"(?<!\bthe )(?<!\ba )(?<!\bsingle )(?<!\bnew )(?<!\bits )\btarget\b(?! of\b)",
    re.IGNORECASE,
)
PLURAL_TARGETS: re.Pattern[str] = re.compile(r"\btargets\b", re.IGNORECASE)
MAY: re.Pattern[str] = re.compile(r"\bmay\b", re.IGNORECASE)
YOU_MAY: re.Pattern[str] = re.compile(r"\byou may\b", re.IGNORECASE)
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


# "It's still a land": the sentence that keeps a permanent's own type through a change.
STILL_A: re.Pattern[str] = re.compile(r"\bit's still an? ", re.I)


def drops_rider(body: Node, child: object, text: str) -> bool:
    """Whether `child` is Phase's "It's still a land" rider after a `GenericEffect` that
    adds a type: a `Permanent` `AddType` of the permanent itself. `Modification::AddTypes`
    keeps the types the permanent has (CR 205.1b: "Some effects state that an object
    becomes another card type in addition to its other types."), so the rider says nothing
    more and is dropped."""
    if not isinstance(child, dict) or body.fields.get("type") != "GenericEffect":
        return False
    if not STILL_A.search(text):
        return False
    effect = child.get("effect")
    if (
        not isinstance(effect, dict)
        or effect.get("type") != "GenericEffect"
        or effect.get("target") is not None
        or child.get("sub_ability") is not None
        or child.get("cost") is not None
        or child.get("condition") is not None
    ):
        return False
    statics = effect.get("static_abilities")
    if not isinstance(statics, list) or len(statics) != 1:
        return False
    rider = statics[0]
    mods = rider.get("modifications") if isinstance(rider, dict) else None
    if not (
        isinstance(rider, dict)
        and rider.get("affected") == {"type": "SelfRef"}
        and isinstance(mods, list)
        and len(mods) == 1
        and isinstance(mods[0], dict)
        and mods[0].get("type") == "AddType"
    ):
        return False
    before = body.fields.get("static_abilities")
    return isinstance(before, list) and any(
        isinstance(m, dict) and m.get("type") == "AddType"
        for each in before
        if isinstance(each, dict)
        for m in each.get("modifications", [])
    )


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
    """One ability, or with `parent` one link of a sub-ability chain: its effect and the
    effects of the links after it."""
    build = build if build is not None else Build()
    if not parent:
        build.new_ability()
    raw = value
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
    if drops_rider(body, child, build.description):
        child = None
    condition = original = node.take("condition")
    otherwise = node.take("else_ability")
    optional = node.take("optional", False)
    if type(optional) is not bool:
        raise Unsupported("ability.optional: expected a boolean", "ability.optional")
    follows = tag(condition) if parent else None
    if follows in SUB_CONDITIONS:
        condition = None
    else:
        follows = None
    if not parent and kind == "Activated":
        build.cost_types, build.cost_has_x = cost_facts(activation)
    # A gate changes the ability's builder, which a sub-ability does not have; a link's
    # condition and an "Otherwise" become `if_then` and `if_else` around its effect.
    test = ""
    if (parent and condition is not None) or otherwise is not None:
        test = link_condition(condition, otherwise, child, build)
    elif condition is not None and not gate(condition, "ability"):
        raise Unsupported(
            f"ability.condition: unsupported value {condition!r}", "ability.condition"
        )
    node.expect("target_prompt", None)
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
            if (
                child is not None
                or duration is not None
                or sorcery_speed
                or optional
                or test
            ):
                raise Unsupported(
                    "mana ability has a sub_ability, duration, timing limit or condition"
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
    if not test:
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
    if not parent:
        timed = delayed.dropped(raw, body, duration, child, trigger, build, effect)
        if timed is not None:
            return Ability(builder, (timed,), tuple(build.targets))
    if body.fields.get("type") == "TargetOnly" and not parent:
        drafted = target_head(
            body, build, child, duration, up_to, optional or optional_targeting, test
        )
        drafted = Ability(builder, drafted.effects, drafted.targets)
        if follows is not None:
            drafted = follow(follows, original, drafted, build, outer)
        named_targets(drafted, description)
        return drafted
    folded = fold(body, duration, child, build) if not parent else None
    if optional_targeting and folded is not None:
        raise Unsupported("ability.optional_targeting on a folded chain")
    targets_before = len(build.targets)
    if folded is not None:
        reader, folded_expression = folded
        if optional:
            if reader not in MAY_FOLDS:
                raise Unsupported(
                    "ability.optional: unsupported value True", "ability.optional"
                )
            says_you_may(build)
            folded_expression = f"may(you(), &{folded_expression})"
        if test:
            raise Unsupported(
                "ability.else_ability: an Otherwise after a folded chain",
                "ability.else_ability",
            )
        drafted = Ability(builder, (folded_expression,), tuple(build.targets))
    else:
        build.optional, build.chose_itself = optional, False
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
        if parent and targets_before and len(build.targets) > targets_before:
            expression = later_target(raw, expression, targets_before, build)
        if optional and build.chose_itself:
            says_you_may(build)
        elif optional:
            says_you_may(build)
            if (
                child is not None
                and tag(cast(Json, child).get("condition")) not in SUB_CONDITIONS
            ):
                # Phase marks the first link optional however much of the chain the
                # "you may" covers, so only "You may X. If you do, Y." is certain.
                raise Unsupported(
                    "ability.optional: the chain after an optional effect",
                    "ability.optional@chain",
                )
            expression = f"may(you(), &{expression})"
        if test:
            expression = tested(test, expression, otherwise, build)
        effects: tuple[str, ...] = (expression,)
        if child is not None:
            following = ability(child, build, parent=True)
            effects += following.effects
        drafted = Ability(builder, effects, tuple(build.targets))
    if follows is not None:
        drafted = follow(follows, original, drafted, build, outer)
    if not parent:
        named_targets(drafted, description)
    return drafted


def target_head(
    body: Node,
    build: Build,
    child: object,
    duration: object,
    up_to: int,
    optional: bool,
    test: str,
) -> Ability:
    """A `TargetOnly` head and the chain after it: the head adds the ability's target (see
    `heads.read_head`) and has no effect, and the links after it act on that target."""
    read_head(body, build, child, duration, up_to, optional, test)
    following = ability(child, build, parent=True)
    return Ability("", following.effects, tuple(build.targets))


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


def named_targets(drafted: Ability, text: object) -> None:
    """Rejects an ability whose targets and Oracle text disagree. Phase sometimes parses
    "Target player draws two cards" as a Draw with no target, which would draft as "draw
    two cards", and "from among them" as a target. Its sentence still says what it
    targets, so a draft with fewer or more targets than the sentence's "target" words
    stops instead. A trigger's sentence is its trigger node's, which other readers also
    draft from, so only an ability's own text is compared."""
    # "Any number of targets" names a number of targets with one word.
    if not isinstance(text, str) or not text or PLURAL_TARGETS.search(text):
        return
    words = len(TARGET_WORD.findall(text))
    if words and not drafted.targets:
        raise Unsupported(
            "ability.effect: the sentence names a target the parse dropped"
        )
    if drafted.targets and words != len(drafted.targets):
        raise Unsupported(
            "ability.effect: the targets differ from the sentence's",
            "ability.target@count",
        )


def says_you_may(build: Build) -> None:
    """Rejects an optional effect whose sentence does not give the choice to "you": every
    "may" of the ability's Oracle text must be "you may", since `may(you(), ..)` is what an
    optional effect drafts."""
    text = build.description
    if not YOU_MAY.search(text) or len(MAY.findall(text)) != len(YOU_MAY.findall(text)):
        raise Unsupported(
            "ability.optional: the sentence does not say who may",
            "ability.optional@wording",
        )


def link_condition(
    condition: object,
    otherwise: object,
    child: object,
    build: Build,
) -> str:
    """The `Condition` expression of a link's `condition` or of an ability with an
    `else_ability`, or "" for none. A conditional link with more links after it is
    rejected, because Phase does not say whether the condition covers them."""
    if condition is None:
        if otherwise is not None:
            raise Unsupported(
                "ability.else_ability: an Otherwise without a condition",
                "ability.else_ability",
            )
        return ""
    if child is not None:
        raise Unsupported(
            "sub_ability.condition: a condition over a chain",
            "sub_ability.condition@chain",
        )
    return read_condition(condition, build)


def tested(test: str, expression: str, otherwise: object, build: Build) -> str:
    """`if_then` of a conditional link, or `if_else` with its `else_ability`."""
    if otherwise is None:
        return f"if_then({test}, &{expression})"
    alternative = ability(otherwise, build, parent=True)
    return f"if_else({test}, &{expression}, &{alternative.effect_expression()})"


def later_target(raw: object, expression: str, before: int, build: Build) -> str:
    """A link's effect that added a target after the chain's earlier ones, naming its own
    target by its index. Readers write the target an effect adds as the first one
    (`target()`), so it is renumbered to `before`."""
    added = len(build.targets) - before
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


def fold(
    body: Node, duration: object, child: object, build: Build
) -> tuple[Fold, str] | None:
    """The first fold in `FOLDS` that accepts a whole sub-ability chain, and the one effect
    it reads the chain as, or None. The chain's first node holds the top ability's `effect` and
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
            return reader, result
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


# Where a `SearchLibrary` chain puts what it finds: the destination of its `ChangeZone`
# and whether the search reveals, the Oracle words for one card and for several, and the
# `Found`. Each Oracle wording is matched with ", then shuffle" after it, as Vellum renders
# it, so that a found card's other words ("tapped", "under your control") are never lost.
FOUND: tuple[tuple[str | None, bool, bool, str, str], ...] = (
    ("Hand", True, False, "reveal it, put it into your hand", "RevealToHand"),
    ("Hand", True, True, "reveal them, put them into your hand", "RevealToHand"),
    ("Hand", False, False, "put it into your hand", "ItToHand"),
    ("Hand", False, False, "put that card into your hand", "ToHand"),
    ("Hand", False, True, "put them into your hand", "ItToHand"),
    ("Hand", False, True, "put those cards into your hand", "ToHand"),
    ("Battlefield", False, False, "put it onto the battlefield", "OntoBattlefield"),
    ("Battlefield", False, True, "put them onto the battlefield", "OntoBattlefield"),
    (
        "Battlefield",
        False,
        False,
        "put that card onto the battlefield",
        "ThatCardOntoBattlefield",
    ),
    (
        "Battlefield+tapped",
        False,
        False,
        "put it onto the battlefield tapped",
        "OntoBattlefieldTapped",
    ),
    (
        "Battlefield+tapped",
        False,
        True,
        "put them onto the battlefield tapped",
        "OntoBattlefieldTapped",
    ),
)
NUMBERS = ("", "a", "two", "three", "four", "five")


def link_effect(link: Node, kind: str) -> Node:
    """The effect of a later link of a fold's chain, which must have no other part."""
    if link.take("kind") not in ("Spell", "Activated"):
        raise Unsupported("sub_ability.kind: unsupported", "sub_ability.kind")
    for key in ("cost", "duration", "description", "target_prompt", "condition"):
        link.expect(key, None)
    link.expect("else_ability", None)
    for key in ("sorcery_speed", "optional_targeting", "optional", "forward_result"):
        link.expect(key, False)
    link.take("sub_ability")
    effect_node = Node(link.take("effect"), f"{kind} sub_ability.effect")
    link.finish()
    effect_node.expect("type", kind, required=True)
    return effect_node


def searched_filter(value: object, build: Build) -> str:
    """The `Filter` of a `SearchLibrary` node's `filter`."""
    node = Node(value, "SearchLibrary.filter")
    kind = node.take("type")
    if kind == "Any":
        node.finish()
        return "Filter::Any"
    if kind != "Typed":
        raise Unsupported(
            f"SearchLibrary.filter: unsupported {kind!r}",
            node_kind("SearchLibrary.filter", kind),
        )
    result = filter_of(node, build)
    node.finish()
    return result


def search_chain(chain: list[Node], build: Build) -> str | None:
    """ "Search your library for [a card], [put it somewhere], then shuffle": Phase's
    `SearchLibrary`, `ChangeZone` from the library and `Shuffle` of its controller, as one
    `search(..)`. "Reveal it, then shuffle and put that card on top" is the same search
    with a `Shuffle` and a `PutAtLibraryPosition` on top. The Oracle words for where the
    cards go are matched exactly, so a parse that left a word out is rejected."""
    head = chain[0]
    search = head.fields.get("effect")
    if (
        not isinstance(search, dict)
        or cast(Json, search).get("type") != "SearchLibrary"
    ):
        return None
    # Cultivate's "put one ... and the other ..." is a fold of its own.
    if "put one" in build.description and "the other" in build.description:
        return None
    if len(chain) != 3:
        raise Unsupported(
            "SearchLibrary: an unsupported chain", "SearchLibrary.sub_ability"
        )
    if head.take("duration") is not None:
        raise Unsupported("SearchLibrary: a duration", "SearchLibrary.duration")
    node = Node(head.take("effect"), "SearchLibrary")
    node.take("type")
    card = searched_filter(node.take("filter"), build)
    count = fixed(node.take("count"), 1, 5)
    reveal = node.take("reveal")
    node.finish()
    if type(reveal) is not bool:
        raise Unsupported(
            "SearchLibrary.reveal: expected a boolean", "SearchLibrary.reveal"
        )
    text = build.description.lower()
    cards = f"up to {NUMBERS[count]} " if count > 1 else ""
    if count > 1 and cards not in text:
        raise Unsupported('SearchLibrary: not "up to"', "SearchLibrary.count")
    second = chain[1].fields.get("effect")
    if tag(second) == "Shuffle":
        shuffle = link_effect(chain[1], "Shuffle")
        shuffle.expect("target", {"type": "Controller"}, required=True)
        shuffle.finish()
        top = link_effect(chain[2], "PutAtLibraryPosition")
        top.expect("target", {"type": "Any"}, required=True)
        top.expect("position", {"type": "Top"}, required=True)
        top.finish()
        words = "reveal it, then shuffle and put that card on top"
        found = "RevealOnTopAfterShuffle"
        if not reveal:
            words, found = "then shuffle and put that card on top", "OnTopAfterShuffle"
        if count != 1 or words not in text:
            raise Unsupported(
                "SearchLibrary: unsupported wording", "SearchLibrary.wording"
            )
    else:
        move = link_effect(chain[1], "ChangeZone")
        move.expect("origin", "Library", required=True)
        destination = move.take("destination")
        move.expect("target", {"type": "Any"}, required=True)
        tapped = move.take("enter_tapped", False)
        for key in (
            "owner_library",
            "enter_transformed",
            "under_your_control",
            "enters_attacking",
        ):
            move.expect(key, False)
        move.finish()
        shuffle = link_effect(chain[2], "Shuffle")
        shuffle.expect("target", {"type": "Controller"}, required=True)
        shuffle.finish()
        place = f"{destination}+tapped" if tapped is True else destination
        found = next(
            (
                name
                for to, revealed, several, words, name in FOUND
                if (to, revealed, several) == (place, reveal, count > 1)
                and f"{words}, then shuffle" in text
            ),
            "",
        )
        if not found:
            raise Unsupported(
                "SearchLibrary: unsupported wording", "SearchLibrary.wording"
            )
    if count == 1:
        return f"search(you(), {card}, Found::{found})"
    return (
        f"Effect::Search {{ player: Players::You, filter: {card}, "
        f"count: Amount::Fixed({count}), found: Found::{found} }}"
    )


# Folds whose one effect is the whole of an optional sentence, so that "you may" covers it.
MAY_FOLDS = (search_chain,)
FOLDS.add(search_chain)
EFFECTS.register(
    "CreateDelayedTrigger", lambda node, build: delayed.create(node, build, ability)
)

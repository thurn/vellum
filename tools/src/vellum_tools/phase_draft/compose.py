"""Abilities, their sub-ability chains and replacements."""

from __future__ import annotations

from collections.abc import Callable

import re
from typing import cast

from . import delayed
from .ability_conditions import (
    PAID_TEST,
    SUB_CONDITIONS,
    follow,
    gated,
    read_conditions,
    tested,
)
from .ability_fields import read_fields
from .amounts import cost_facts
from .build import Ability, Build, Link
from .chains import fold, prefix_fold, split, without_if_you_do, without_repeats
from .costs import cost, restrictions
from .effects import effect
from .heads import read_head
from .hoist import hoisted_trigger
from .library_search import search_chain
from .library_shuffle import merged_shuffle
from .mana_abilities import mana_ability, refuse
from .node import Json, Node, Unsupported, items, node_kind, tag
from .player_scopes import acting_players
from .registry import (
    CHAIN_SPANS,
    EFFECTS,
    INTERVENING_IFS,
    JOINS,
    LATE_CONDITIONS,
    MODAL_ABILITIES,
    REPLACEMENTS,
    TARGET_HEADS,
)
from .rider import drops_rider
from .target_counts import TargetCounts, target_counts
from .target_numbers import later_target, named_targets

MAY: re.Pattern[str] = re.compile(r"\bmay\b", re.IGNORECASE)
YOU_MAY: re.Pattern[str] = re.compile(r"\byou may\b", re.IGNORECASE)
PUMP_KEYWORDS = {"FirstStrike": "FIRST_STRIKE", "Haste": "HASTE", "Trample": "TRAMPLE"}
# Folds whose one effect is the whole of an optional sentence, so that "you may" covers it.
# A bridge module appends its own such fold.
MAY_FOLDS: list[Callable[[list[Node], Build], str | None]] = [search_chain]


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


def ability(
    value: object, build: Build | None = None, trigger: str = "", parent: bool = False
) -> Ability:
    """One ability, or with `parent` one link of a sub-ability chain: its effect and the
    effects of the links after it."""
    build = build if build is not None else Build()
    if not parent:
        build.new_ability()
    trigger = hoisted_trigger(trigger, build)
    if isinstance(value, dict) and cast(Json, value).get("modal") is not None:
        if parent:
            raise Unsupported("ability.modal: on a later link", "ability.modal@chain")
        return MODAL_ABILITIES.reader("modal")(cast(Json, value), build, trigger)
    node = Node(value, "ability")
    kind = node.take("kind")
    if not parent:
        build.of_spell = kind == "Spell" and not trigger
    activation = node.take("cost")
    duration = node.take("duration")
    child = node.take("sub_ability")
    several = node.take("multi_target")
    up_to_one = node.take("optional_targeting", False)
    divided = node.take("distribute")
    body = Node(node.take("effect"), "effect")
    effect_type = body.fields.get("type")
    # The bridge module is imported when a translation runs, as it imports this package.
    from .bridge.b14_unless import one_reflexive, own_optional_targeting

    up_to_one = own_optional_targeting(
        up_to_one,
        effect_type,
        child,
        node.fields.get("description") or build.description,
    )
    child = one_reflexive(child, build.description)
    counts = target_counts(several, up_to_one, divided)
    scope = node.take("player_scope")
    description = node.take("description")
    if isinstance(description, str) and description:
        build.description = description
    elif not parent and not trigger:
        build.description = ""
    players = acting_players(scope, effect_type, child, value, build)
    if drops_rider(body, child, build.description):
        child = None
    child = merged_shuffle(body, child)
    # The bridge module is imported when a translation runs, as it imports this package.
    from .bridge import b15_each_may
    from .bridge.b13_groups import merged_owner_shuffle

    child = b15_each_may.links(body, child, players, value)

    child = merged_owner_shuffle(body, child)
    optional = node.take("optional", False)
    if type(optional) is not bool:
        raise Unsupported("ability.optional: expected a boolean", "ability.optional")
    if not parent and kind == "Activated":
        build.cost_types, build.cost_has_x = cost_facts(activation)
    otherwise = node.take("else_ability")
    conditions = read_conditions(
        node.take("condition"), otherwise, child, parent, build
    )
    link = Link(value, kind, parent, trigger, effect_type, child)
    build.may_by_other = build.searched = False
    wrappers = read_fields(node, build, link)
    sorcery_speed = node.take("sorcery_speed", False)
    restricted = wrappers.uncovered(node.take("activation_restrictions"))
    node.finish()
    if restricted is not None and (kind != "Activated" or parent or trigger):
        raise Unsupported(
            "ability.activation_restrictions: expected an activated ability",
            "ability.activation_restrictions",
        )
    if kind == "Activated" and not parent and not trigger:
        payment = cost(activation, build)
        if effect_type == "Mana":
            refuse(
                {
                    "duration": duration is not None,
                    "sorcery_speed": bool(sorcery_speed),
                    "optional": optional,
                    "else_ability": otherwise is not None,
                    "player_scope": players is not None,
                    "multi_target": counts is not None,
                }
            )
            wrappers.refuse("Mana")
            mana = mana_ability(body, build, payment, child, restricted)
            if any(each.builder for each in wrappers.on_ability):
                raise Unsupported(
                    "ability: a keyword builder on a mana ability",
                    "ability.ability_tag@Mana",
                )
            mana += wrappers.suffix()
            if build.in_graveyard:
                mana = build.graveyard_zone(mana, kind, trigger)
            return Ability(gated(conditions.gate, build, mana))
        builder = wrappers.activated(payment)
        if sorcery_speed is True:
            builder += ".as_a_sorcery()"
        elif sorcery_speed is not False:
            raise Unsupported(
                "ability.sorcery_speed: expected a boolean", "ability.sorcery_speed"
            )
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
            f"ability.kind: unsupported {kind!r} with this cost or timing",
            node_kind("ability.kind", kind),
        )
    builder = gated(conditions.gate, build, builder)
    keyword = ""
    if (
        counts is not None
        and counts.stated
        and child is not None
        and duration is None
        and effect_type == "Pump"
    ):
        keyword = pump_keyword(child)
        duration = "UntilEndOfTurn"
        child = None
    outer = build.targets
    if conditions.follows == "WhenYouDo":
        # The reflexive ability chooses its own targets after the instruction (CR 603.12).
        build.targets = []
    if not parent:
        timed = delayed.dropped(value, body, duration, child, trigger, build, effect)
        if timed is not None:
            wrappers.refuse("delayed")
            if players is not None:
                raise Unsupported(
                    "ability.player_scope: with a delayed timing",
                    "ability.player_scope@delayed",
                )
            return Ability(
                build.graveyard_zone(builder, kind, trigger),
                (timed,),
                tuple(build.targets),
            )
    if effect_type == "TargetOnly" and not parent:
        wrappers.refuse("TargetOnly")
        if conditions.late is not None:
            raise Unsupported(
                "ability.condition: over a target and its chain",
                "ability.condition@TargetOnly",
            )
        drafted = target_head(
            body, build, child, duration, counts, optional, conditions.test
        )
        drafted = Ability(
            build.graveyard_zone(builder, kind, trigger),
            drafted.effects,
            drafted.targets,
        )
        named_targets(drafted, description)
        return drafted
    # A search is several Phase nodes, so it is folded after "If you do" too.
    searches = conditions.follows == "IfYouDo" and effect_type == "SearchLibrary"
    if searches:
        child = without_if_you_do(child)
    elif conditions.follows == "IfYouDo":
        child = without_repeats(child)
    elif conditions.follows == "WhenYouDo" and effect_type == "SearchLibrary":
        child = without_if_you_do(child, "WhenYouDo")
    # A fold reads the whole chain as the controller's, so it never takes a scoped one.
    read = folded = None
    if players is None:
        read = prefix_fold(body, duration, child, build, parent)
        if read is None and (not parent or searches):
            folded = fold(body, duration, child, build)
    if folded is not None:
        reader, expression = folded
        wrappers.refuse("chain")
        if counts is not None:
            raise Unsupported(
                "ability.multi_target on a folded chain", "ability.multi_target@chain"
            )
        # An optional payment is its own "may": `may_pay` asks.
        if optional and expression.startswith("sequence(&[may_pay"):
            optional = False
        if optional:
            if reader not in MAY_FOLDS:
                raise Unsupported(
                    "ability.optional: unsupported value True", "ability.optional"
                )
            says_you_may(build)
            expression = f"may(you(), &{expression})"
        if conditions.late is not None:
            raise Unsupported(
                "ability.condition: over a folded chain", "ability.condition@fold"
            )
        if conditions.test:
            raise Unsupported(
                "ability.else_ability: an Otherwise after a folded chain",
                "ability.else_ability",
            )
        effects: tuple[str, ...] = (expression,)
    else:
        targets_before = len(build.targets)
        earlier = list(build.chain)
        build.optional, build.chose_itself = optional, False
        build.chain_after = child
        if read is None:
            expression = effect(
                body, build, duration, counts, keyword, all_players=players
            )
        else:
            if counts is not None:
                raise Unsupported(
                    "ability.multi_target on a folded chain",
                    "ability.multi_target@chain",
                )
            # No effect reader runs, so nothing would read the link's own marks.
            if build.at_resolution or build.random_choice or build.repeat_for:
                wrappers.refuse("chain")
            expression, child = read
            build.chain_after = child
        if counts is not None and counts.distribute is None and counts.most == 1:
            takes_up_to(build.targets[targets_before:])
        if parent and targets_before and len(build.targets) > targets_before:
            expression = later_target(value, expression, targets_before, build)
        child, may_by_other = build.chain_after, build.may_by_other
        searched = build.searched
        expression = wrappers.around(expression)
        test = conditions.test
        if conditions.late is not None:
            test = LATE_CONDITIONS.reader("ability")(conditions.late, build, earlier)
            if INTERVENING_IFS.reader("ability")(trigger, build):
                if parent or ".only_if(" in builder or otherwise is not None:
                    raise Unsupported(
                        "ability.condition: two intervening ifs",
                        "ability.condition@intervening",
                    )
                builder, test = f"{builder}.only_if(&{test})", ""
        span = 0
        if optional and may_by_other:
            # The wrapper already says who may; a link after it must follow from it.
            if not searched and child is not None:
                if tag(cast(Json, child).get("condition")) not in SUB_CONDITIONS:
                    raise Unsupported(
                        "ability.optional: the chain after an optional effect",
                        "ability.optional@chain",
                    )
        elif optional:
            says_you_may(build)
        # Whether the "may" left to add is the controller's own.
        yours = optional and not build.chose_itself and not may_by_other
        if yours and child is not None:
            if tag(cast(Json, child).get("condition")) not in SUB_CONDITIONS:
                if test:
                    raise Unsupported(
                        "ability.optional: a condition and a chain",
                        "ability.optional@chain",
                    )
                span = CHAIN_SPANS.reader("optional")(build.description, child)
        elif test and child is not None and not conditions.follows:
            spans = CHAIN_SPANS.reader("condition")
            span = spans(build.description, conditions.raw, child)
        covered, child = split(child, span, conditions.raw)
        if covered is not None:
            parts = joined(expression, effect_type, covered, build)
            expression = sequence(parts)
        if yours:
            expression = f"may(you(), &{expression})"
        paid = PAID_TEST.fullmatch(test)
        if paid and otherwise is None and build.of_spell:
            build.pay_for_targets(targets_before, paid["kind"])
        if test:
            alternative = (
                ability(otherwise, build, parent=True)
                if otherwise is not None
                else None
            )
            expression = tested(test, expression, alternative)
        effects = (expression,)
        if child is not None:
            effects = joined(expression, effect_type, child, build)
    if not parent or folded is not None:
        builder = build.graveyard_zone(builder, kind, trigger)
    drafted = Ability(builder, effects, tuple(build.targets))
    if conditions.follows:
        drafted = follow(conditions, drafted, build, outer)
    if not parent:
        named_targets(drafted, description)
    return drafted


def joined(
    expression: str, effect_type: object, child: object, build: Build
) -> tuple[str, ...]:
    """The effects of a link drafted as `expression` and of the chain `child` after it."""
    following = ability(child, build, parent=True).effects
    join = cast(Json, child).get("instruction_join")
    if join is None:
        return (expression, *following)
    return JOINS.reader(join)(expression, effect_type, child, following)


def sequence(effects: tuple[str, ...]) -> str:
    return effects[0] if len(effects) == 1 else f"sequence(&[{', '.join(effects)}])"


def takes_up_to(added: list[str]) -> None:
    """Rejects an "up to" count when the effect reader added no target that could be left
    out."""
    if not any(spec.startswith("TargetSpec::up_to") for spec in added):
        raise Unsupported(
            "ability.optional_targeting: the effect has no optional target",
            "ability.optional_targeting",
        )


def target_head(
    body: Node,
    build: Build,
    child: object,
    duration: object,
    up_to: TargetCounts | None,
    optional: bool,
    test: str,
) -> Ability:
    """A `TargetOnly` head and the chain after it: the head adds the ability's target (see
    `heads.read_head`) and has no effect, and the links after it act on that target. A
    `TARGET_HEADS` reader may take the head and its chain first."""
    for head in TARGET_HEADS:
        effects = head(body, build, child, duration, up_to, optional, test)
        if effects is not None:
            return Ability("", effects, tuple(build.targets))
    read_head(body, build, child, duration, up_to, optional, test)
    following = ability(child, build, parent=True)
    return Ability("", following.effects, tuple(build.targets))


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


REPLACEMENTS.register("Moved", enters_tapped)

EFFECTS.register(
    "CreateDelayedTrigger", lambda node, build: delayed.create(node, build, ability)
)

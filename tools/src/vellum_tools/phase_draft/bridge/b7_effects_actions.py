"""Phase readers for keyword actions, retargeting, and temporary rule changes."""

from __future__ import annotations

import re

from ...render_diff import Context, strip_reminder_text
from ..build import Build
from ..compose import ability
from ..effects import effect
from ..node import TYPES, Node, Unsupported, fixed, items, node_kind, number, tag
from ..registry import EFFECTS, FOLDS
from ..targets import STACK, target
from .b7_keywords_costs import GIFT

CLASH: re.Pattern[str] = re.compile(
    r"(?:^|[.,] )(clash with an opponent|you may clash with an opponent)\.", re.I
)
CLASH_ONLY: re.Pattern[str] = re.compile(
    r"(?:(?:when(?:ever)?|at the beginning of) [^,.]+, )?(you may )?clash with an opponent\.",
    re.I,
)
CLASH_WIN: re.Pattern[str] = re.compile(r" If you win, (?!you may )[^.]+\.$", re.I)
MANIFEST: re.Pattern[str] = re.compile(
    r"(?:^|[.,] )manifest the top (card|two cards|three cards) of your library\.$", re.I
)
MANIFEST_FOR_CONTROLLER: re.Pattern[str] = re.compile(
    r"(?:^|\. )its controller manifests the top (card|two cards|three cards) of their library\.$",
    re.I,
)
CARD_COUNTS = {"card": 1, "two cards": 2, "three cards": 3}
LOSE: re.Pattern[str] = re.compile(
    r"(?:^|: |(?:when|whenever) [^,.]+, )(you lose|target player loses|enchanted player loses) the game\.$",
    re.I,
)
DAMAGE_LOSS: re.Pattern[str] = re.compile(
    r"whenever [^,.]+ deals (?:combat )?damage to (?:a player|an opponent), that player loses the game\.",
    re.I,
)
NO_PREVENTION: re.Pattern[str] = re.compile(
    r"(?:^|\. )Damage can't be prevented this turn\."
)
NO_CASTING: re.Pattern[str] = re.compile(
    r"Your opponents can't cast spells this turn\."
)
KEEP_TYPES: re.Pattern[str] = re.compile(
    r"(?:^|(?:when [^,.]+, )|(?:\[−\d+\]: ))"
    r"each (player|opponent) chooses (.*?)"
    r"from among the (nonland )?permanents they control(.*?), then sacrifices the rest\.$",
    re.I,
)
RETARGET: re.Pattern[str] = re.compile(
    r"(?:^|[.:] |when [^,.]+, )(?:you may )?change the target of target "
    r"(spell|spell or ability|activated ability|instant or sorcery spell) with a single target"
    r"( to this creature)?\.",
    re.I,
)
SINGLE = {"type": "HasSingleTarget"}
SELF = {"type": "SelfRef"}
CLASH_ACTION = "clash_with_an_opponent()"


def reject(kind: str, detail: str, message: str = "unsupported value") -> Unsupported:
    label = f"effect:{kind}.{detail}"
    return Unsupported(f"{label}: {message}", label)


def description(build: Build) -> str:
    return strip_reminder_text(build.description, Context(())).strip()


def unscoped(build: Build, kind: str) -> None:
    if build.scope.duration is not None or build.scope.all_players:
        raise reject(kind, "scope")


def ring_tempts(node: Node, build: Build) -> str:
    unscoped(build, "RingTemptsYou")
    node.finish()
    # The drafter emits one slice of card references, which can also include tokens.
    for index in range(4):
        level = f"crate::designations::RING_LEVELS[{index}]"
        if level not in build.creating:
            build.creating.append(level)
    return "ring_tempts(you())"


def adapt(node: Node, build: Build) -> str:
    unscoped(build, "Adapt")
    return f"Effect::Adapt({fixed(node.take('count'), 1, 4)})"


def learn(node: Node, build: Build) -> str:
    unscoped(build, "Learn")
    return "learn()"


def clash(node: Node, build: Build) -> str:
    unscoped(build, "Clash")
    text = description(build)
    clause = CLASH_ONLY.fullmatch(text)
    if clause is not None:
        return f"may(you(), &{CLASH_ACTION})" if clause[1] else CLASH_ACTION
    if text:
        raise reject("Clash", "sub_ability", "expected a single clash instruction")
    return CLASH_ACTION


def fold_clash(chain: list[Node], build: Build) -> str | None:
    for index, link in enumerate(chain):
        if tag(link.fields.get("effect")) != "Clash":
            continue
        text = description(build)
        clause = CLASH.search(text)
        if (
            index != len(chain) - 2
            or clause is None
            or not CLASH_WIN.fullmatch(text[clause.end() :])
        ):
            raise reject("Clash", "sub_ability", "expected one instruction on winning")
        # Compose consumes the top ability's metadata before FOLDS. Later links
        # still carry theirs and can be dispatched as individual abilities.
        optional = clause[1].lower().startswith("you may ")
        if index == 0 and optional:
            raise reject("Clash", "sub_ability", "optional top-level clash")
        link.expect("optional", optional)
        clash_body = Node(link.fields["effect"], "effect:Clash")
        clash_body.expect("type", "Clash", required=True)
        clash_body.finish()
        link.expect("duration", None)
        if index:
            # The full paragraph is used to check the chain. Let the composer
            # validate the clash link on its own with just the matched instruction.
            ability(
                {**link.fields, "description": clause[1] + ".", "sub_ability": None},
                build,
                parent=True,
            )
            build.description = text
        tail = chain[-1]
        tail.expect("sub_ability", None)
        tail.expect("description", None)
        if tail.fields.get("condition") == {"type": "EventOutcomeWon"}:
            tail.take("condition")
        tail.expect("condition", None)
        prefix: list[str] = []
        if index:
            head = chain[0]
            prefix.append(
                effect(
                    Node(head.take("effect"), "effect"), build, head.take("duration")
                )
            )
            for part in chain[1:index]:
                prefix.extend(
                    ability(
                        {**part.fields, "sub_ability": None}, build, parent=True
                    ).effects
                )
        consequence = ability(tail.fields, build, parent=True).effect_expression()
        if len(build.targets) > 1:
            raise reject("Clash", "sub_ability", "more than one target")
        action = f"may(you(), &{CLASH_ACTION})" if optional else CLASH_ACTION
        prefix.extend([action, f"if_then(if_you_win_the_clash(), &{consequence})"])
        return f"sequence(&[{', '.join(prefix)}])"
    return None


def connive(node: Node, build: Build) -> str:
    unscoped(build, "Connive")
    count = node.take("count")
    value = node.take("target")
    if type(count) is not int or count != 1:
        raise reject("Connive", "target", "expected one connive")
    if value == SELF:
        return "connives(this())"
    if (
        value
        != {
            "type": "Typed",
            "type_filters": ["Creature"],
            "controller": "You",
            "properties": [],
        }
        or build.targets
    ):
        raise reject("Connive", "target")
    subject = target(value, build)
    build.add_target(subject.spec)
    return (
        f"Effect::Keyword(&KeywordEffect::Connive {{ objects: {subject.objects}, "
        "count: Amount::Fixed(1) })"
    )


def gift_delivery(node: Node, build: Build) -> str:
    unscoped(build, "GiftDelivery")
    gift = Node(node.take("kind"), "effect:GiftDelivery.kind")
    kind = gift.take("type")
    gift.finish()
    node.finish()
    if not isinstance(kind, str) or kind not in GIFT:
        label = node_kind("effect:GiftDelivery.kind", kind)
        raise Unsupported(f"unsupported gift delivery {kind!r}", label)
    _, delivery, token = GIFT[kind]
    build.uses.add(f"use crate::tokens::{delivery};")
    if token:
        build.uses.add(f"use crate::tokens::{token};")
        if f"&{token}" not in build.creating:
            build.creating.append(f"&{token}")
    return f"Effect::gift_promised(&{delivery})"


def manifest_dread(node: Node, build: Build) -> str:
    unscoped(build, "ManifestDread")
    return "manifest_dread(you())"


def manifest(node: Node, build: Build) -> str:
    unscoped(build, "Manifest")
    value = node.take("target")
    if value == {"type": "Controller"}:
        pattern, players = MANIFEST, "Players::You"
    elif value == {"type": "ParentTargetController"} and len(build.targets) == 1:
        pattern, players = MANIFEST_FOR_CONTROLLER, "Players::ControllerOf(target())"
    else:
        raise reject("Manifest", "target")
    count = fixed(node.take("count"), 1, 3)
    matched = pattern.search(description(build))
    if matched is None or CARD_COUNTS[matched[1].lower()] != count:
        # Phase can represent a subsequent reference to the manifested creature
        # as SelfRef, or omit its instruction entirely.
        raise reject("Manifest", "followup", "expected a complete manifest instruction")
    return f"Effect::manifest_top(&{players}, {count})"


def blight(node: Node, build: Build) -> str:
    unscoped(build, "BlightEffect")
    node.expect("target", {"type": "ParentTarget"}, required=True)
    count = number(node.take("count"), 1, 2)
    return (
        "Effect::Keyword(&KeywordEffect::Blight { player: Players::You, "
        f"count: Amount::Fixed({count}) }})"
    )


def set_day_night(node: Node, build: Build) -> str:
    unscoped(build, "SetDayNight")
    time = node.take("to")
    if time not in ("Day", "Night"):
        raise reject("SetDayNight", "to")
    return f"Effect::ItBecomes(TimeOfDay::{time})"


def typed_single(card_type: str) -> dict[str, object]:
    return {
        "type": "Typed",
        "type_filters": [card_type] if card_type else [],
        "controller": None,
        "properties": [STACK, SINGLE] if card_type else [SINGLE],
    }


def stack_single(kind: str) -> dict[str, object]:
    return {"type": "And", "filters": [{"type": kind}, typed_single("")]}


def has_property(value: object, property_kind: str) -> bool:
    if not isinstance(value, dict):
        return False
    node = Node(value, "target")
    if node.take("type") in ("Or", "And"):
        return any(
            has_property(child, property_kind) for child in items(node.take("filters"))
        )
    return any(
        tag(prop) == property_kind for prop in items(node.take("properties", []))
    )


def stack_spec(value: object) -> tuple[str, str]:
    if has_property(value, "TargetsOnly"):
        raise Unsupported(
            "unsupported retarget filter TargetsOnly", "filters:TargetsOnly"
        )
    if value == typed_single("Card"):
        return "TargetSpec::spell()", "spell"
    if value == {
        "type": "Or",
        "filters": [stack_single("StackSpell"), stack_single("StackAbility")],
    }:
        return "TargetSpec::spell_or_ability()", "spell or ability"
    if value == stack_single("StackAbility"):
        return (
            "TargetSpec::one(TargetKind::ActivatedAbility, Filter::Any)",
            "activated ability",
        )
    if value == {
        "type": "Or",
        "filters": [typed_single("Instant"), typed_single("Sorcery")],
    }:
        return (
            "TargetSpec::one(TargetKind::Spell, instant_or_sorcery())",
            "instant or sorcery spell",
        )
    raise reject(
        "ChangeTargets", "scope", "expected a supported single-target stack filter"
    )


def change_targets(node: Node, build: Build) -> str:
    unscoped(build, "ChangeTargets")
    node.expect("scope", {"type": "Single"}, required=True)
    forced = node.take("forced_to")
    if forced is not None and forced != SELF:
        label = node_kind("effect:ChangeTargets.forced_to", tag(forced))
        raise Unsupported(f"unsupported retarget destination {forced!r}", label)
    spec, subject = stack_spec(node.take("target"))
    text = description(build)
    clause = RETARGET.search(text)
    if (
        clause is None
        or clause[1].lower() != subject
        or bool(clause[2]) != (forced == SELF)
    ):
        raise reject("ChangeTargets", "description")
    if build.targets:
        raise reject("ChangeTargets", "target", "expected the first target")
    build.add_target(f"{spec}.with_a_single_target()")
    how = "ChangeOneTo(Objects::This)" if forced == SELF else "ChangeTheTarget"
    return (
        "Effect::OnStack(StackEffect::ChangeTargets { of: target(), "
        f"how: TargetChange::{how} }})"
    )


def lose_the_game(node: Node, build: Build) -> str:
    text = description(build)
    clause = LOSE.search(text)
    if clause is None:
        if DAMAGE_LOSS.fullmatch(text) and build.scope.duration is None:
            unscoped(build, "LoseTheGame")
            return "lose_game(that_player())"
        raise reject("LoseTheGame", "description")
    unscoped(build, "LoseTheGame")
    who = clause[1].lower()
    if who == "target player loses":
        if build.targets:
            raise reject("LoseTheGame", "target", "expected the first target")
        build.add_target("TargetSpec::player()")
        return "lose_game(target_player())"
    return "lose_game(you())" if who == "you lose" else "lose_game(Players::Enchanted)"


def restriction(node: Node, build: Build) -> str:
    rule = Node(node.take("restriction"), "restriction")
    kind = rule.take("type")
    rule.expect("source", 0, required=True)
    rule.expect("expiry", {"type": "EndOfTurn"}, required=True)
    rule.expect("condition", None)
    scope = node.take("scope")
    if kind == "DamagePreventionDisabled":
        if (
            scope is not None
            or rule.fields.get("scope") is not None
            or not NO_PREVENTION.search(description(build))
        ):
            raise Unsupported(
                "damage prevention restriction is not global for this turn",
                "AddRestriction.scope",
            )
        rule.expect("scope", None)
        players, governed = "EachPlayer", "PreventDamage { combat_only: false }"
    elif kind == "CantCastSpells":
        if rule.take("affected_players") != {"type": "OpponentsOfSourceController"}:
            raise Unsupported(
                "expected a restriction on opponents", "restriction:CantCastSpells"
            )
        if not NO_CASTING.fullmatch(description(build)):
            raise reject("AddRestriction", "description")
        players, governed = "EachOpponent", "CastSpells(Filter::Any)"
    else:
        raise Unsupported(
            f"unsupported restriction {kind!r}", node_kind("restriction", kind)
        )
    rule.finish()
    if (
        scope is not None
        or build.scope.duration not in (None, "UntilEndOfTurn")
        or build.scope.all_players
    ):
        raise reject("AddRestriction", "scope")
    return (
        f"change_rule(&RuleChange {{ players: Players::{players}, "
        f"what: Governed::{governed}, when: When::Never }}, Duration::EndOfTurn)"
    )


def choose_and_sacrifice_rest(node: Node, build: Build) -> str:
    chooser = node.take("chooser_scope")
    if chooser != "EachPlayerSelf":
        label = node_kind("effect:ChooseAndSacrificeRest.chooser_scope", chooser)
        raise Unsupported(f"unsupported chooser scope {chooser!r}", label)
    unscoped(build, "ChooseAndSacrificeRest")
    cats: list[str] = []
    for value in items(node.take("categories")):
        if not isinstance(value, str) or value not in TYPES or value in cats:
            raise reject("ChooseAndSacrificeRest", "categories")
        cats.append(value)
    clause = KEEP_TYPES.search(description(build))
    if clause is None or not cats or bool(clause[2]) == bool(clause[4]):
        raise reject("ChooseAndSacrificeRest", "description")
    printed = [
        f"{'an' if cat == 'Artifact' or cat == 'Enchantment' else 'a'} {cat.lower()}"
        for cat in cats
    ]
    choices = (
        ", ".join(printed[:-1]) + f", and {printed[-1]}"
        if len(printed) > 2
        else " and ".join(printed)
    )
    if (clause[2] or clause[4]).strip() != choices:
        raise reject("ChooseAndSacrificeRest", "description")
    players = "EachPlayer" if clause[1].lower() == "player" else "EachOpponent"
    filter_code = (
        "Filter::Not(&Filter::Types(Types::LAND))" if clause[3] else "Filter::Any"
    )
    types = ", ".join(TYPES[cat] for cat in cats)
    return f"keep_by_type_sacrifice_rest(Players::{players}, {filter_code}, &[{types}])"


for _kind, _reader in (
    ("RingTemptsYou", ring_tempts),
    ("Adapt", adapt),
    ("Learn", learn),
    ("Clash", clash),
    ("Connive", connive),
    ("GiftDelivery", gift_delivery),
    ("ManifestDread", manifest_dread),
    ("Manifest", manifest),
    ("BlightEffect", blight),
    ("SetDayNight", set_day_night),
    ("ChangeTargets", change_targets),
    ("LoseTheGame", lose_the_game),
    ("AddRestriction", restriction),
    ("ChooseAndSacrificeRest", choose_and_sacrifice_rest),
):
    EFFECTS.register(_kind, _reader)

FOLDS.add(fold_clash)

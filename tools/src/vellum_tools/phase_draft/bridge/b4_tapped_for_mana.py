"""Readers for `triggers:TapsForMana`: triggered mana abilities (`Ability::mana_change` with
`Added::Of`, `Added::ChosenColor`, `Added::AnyColor`, `Added::TypeProduced`) and non-mana
triggers (`Trigger::tapped_for_mana`).
"""

from __future__ import annotations

from collections.abc import Callable
import re

from ..build import Ability, Build, Target
from ..compose import ability
from ..node import Node, Unsupported
from ..registry import EFFECTS, TARGETS, TRIGGERS
from ..target_counts import TargetCounts
from ..targets import filter_of, target

ALL_COLORS: frozenset[str] = frozenset({"White", "Blue", "Black", "Red", "Green"})

COLOR_ENUM: dict[str, str] = {
    "White": "ManaColor::White",
    "Blue": "ManaColor::Blue",
    "Black": "ManaColor::Black",
    "Red": "ManaColor::Red",
    "Green": "ManaColor::Green",
    "Colorless": "ManaColor::Colorless",
}

YOU_TARGET: dict[str, object] = {"type": "Controller"}

# Exact Oracle descriptions for `Unimplemented` nodes that add one mana of any type the tapped
# permanent produced (`Added::TypeProduced`).
TYPE_PRODUCED_DESCRIPTIONS: dict[str, str] = {
    "Whenever a player taps a land for mana, that player adds one mana of any type that land produced.": "Tapped::A(land())",
    "Whenever a player taps a basic land for mana, that player adds one mana of any type that land produced.": "Tapped::A(Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]))",
    "Whenever a player taps a Forest for mana, that player adds one mana of any type that Forest produced.": "Tapped::A(Filter::Subtype(Subtype::FOREST))",
    "Whenever a player taps a permanent for mana, that player adds one mana of any type that permanent produced.": "Tapped::A(Filter::Any)",
    "Whenever you tap a land for mana, add one mana of any type that land produced.": "Tapped::Your(land())",
    "Whenever you tap a nonland permanent for mana, add one mana of any type that permanent produced.": "Tapped::Your(nonland())",
}


def _expect_plain_execute(node: Node) -> object:
    """Consumes the wrapper fields of a plain triggered mana ability's `execute` node and
    returns its `effect`."""
    node.expect("kind", "Spell")
    node.expect("cost", None)
    node.expect("sub_ability", None)
    node.expect("duration", None)
    node.expect("description", None)
    node.expect("target_prompt", None)
    node.expect("sorcery_speed", False)
    node.expect("condition", None)
    node.expect("optional_targeting", False)
    node.expect("optional", False)
    node.expect("forward_result", False)
    effect = node.take("effect")
    node.finish()
    return effect


def _fixed_count(value: object, path: str) -> int:
    count = Node(value, path)
    kind = count.take("type")
    if kind != "Fixed":
        raise Unsupported(f"{path}: unsupported count {kind!r}", f"{path}:{kind}")
    n = count.take("value")
    count.finish()
    if not isinstance(n, int) or isinstance(n, bool) or n <= 0:
        raise Unsupported(f"{path}: invalid fixed count {n!r}", f"{path}.value")
    return n


def _read_added(effect_value: object, description: str) -> str:
    effect = Node(effect_value, "trigger.execute.effect")
    effect.expect("type", "Mana")
    produced = Node(effect.take("produced"), "trigger.execute.effect.produced")
    effect.finish()
    kind = produced.take("type")
    contribution = produced.fields.get("contribution")
    if "contribution" in produced.fields:
        produced.take("contribution")
    if kind == "Fixed":
        if contribution != "Additional":
            raise Unsupported(
                "trigger:TapsForMana: mana effect without Additional contribution",
                "trigger:TapsForMana.contribution",
            )
        colors = produced.take("colors")
        produced.finish()
        if (
            not isinstance(colors, list)
            or not colors
            or any(not isinstance(c, str) or c not in COLOR_ENUM for c in colors)
            or len(set(colors)) != 1
        ):
            raise Unsupported(
                f"trigger:TapsForMana: unsupported fixed colors {colors!r}",
                "trigger:TapsForMana.colors",
            )
        color = COLOR_ENUM[colors[0]]
        if len(colors) == 1:
            return f"Added::Of(ManaSet::one({color}))"
        return f"Added::Of(ManaSet::of({color}, {len(colors)}))"
    if kind == "ChosenColor":
        if contribution != "Additional":
            raise Unsupported(
                "trigger:TapsForMana: chosen color without Additional contribution",
                "trigger:TapsForMana.contribution",
            )
        n = _fixed_count(produced.take("count"), "mana.count")
        produced.finish()
        if n != 1:
            raise Unsupported(
                f"trigger:TapsForMana: chosen color count {n}",
                "trigger:TapsForMana.count",
            )
        return "Added::ChosenColor"
    if kind in ("AnyOneColor", "AnyCombination"):
        if contribution != "Additional" and not (
            kind == "AnyCombination"
            and contribution is None
            and "an additional " in description
        ):
            raise Unsupported(
                "trigger:TapsForMana: any-color mana without Additional contribution",
                "trigger:TapsForMana.contribution",
            )
        n = _fixed_count(produced.take("count"), "mana.count")
        options = produced.take("color_options")
        produced.finish()
        if not isinstance(options, list) or frozenset(options) != ALL_COLORS:
            raise Unsupported(
                f"trigger:TapsForMana: unsupported color_options {options!r}",
                "trigger:TapsForMana.color_options",
            )
        return f"Added::AnyColor({n})"
    raise Unsupported(
        f"trigger:TapsForMana: unsupported produced {kind!r}",
        f"mana:{kind}",
    )


def _read_tapped(valid_card: object, valid_target: object, build: Build) -> str:
    card = Node(valid_card, "trigger.valid_card")
    kind = card.take("type")
    if kind == "AttachedTo":
        card.finish()
        if valid_target is not None:
            raise Unsupported(
                "trigger:TapsForMana: AttachedTo with valid_target",
                "trigger:TapsForMana.valid_target",
            )
        return "Tapped::AttachedTo"
    if kind == "Typed":
        controller = card.fields.get("controller")
        if controller == "You":
            card.take("controller")
            card.fields["controller"] = None
            filt = filter_of(card, build)
            if valid_target is not None and valid_target != YOU_TARGET:
                raise Unsupported(
                    "trigger:TapsForMana: conflicting valid_target",
                    "trigger:TapsForMana.valid_target",
                )
            return f"Tapped::Your({filt})"
        filt = filter_of(card, build)
        if valid_target == YOU_TARGET:
            return f"Tapped::Your({filt})"
        if valid_target is None:
            return f"Tapped::A({filt})"
        raise Unsupported(
            f"trigger:TapsForMana: unsupported valid_target {valid_target!r}",
            "trigger:TapsForMana.valid_target",
        )
    raise Unsupported(
        f"trigger:TapsForMana: unsupported valid_card {kind!r}",
        f"trigger:TapsForMana.valid_card:{kind}",
    )


def _read_subject(valid_card: object, build: Build) -> str:
    card = Node(valid_card, "trigger.valid_card")
    kind = card.take("type")
    if kind == "SelfRef":
        card.finish()
        return "vellum_card::Subject::This"
    if kind == "AttachedTo":
        card.finish()
        return "vellum_card::Subject::AttachedTo"
    if kind == "Typed":
        return f"vellum_card::Subject::A({filter_of(card, build)})"
    raise Unsupported(
        f"trigger:TapsForMana: unsupported valid_card {kind!r}",
        f"trigger:TapsForMana.valid_card:{kind}",
    )


def taps_for_mana(node: Node, build: Build) -> list[Ability]:
    """Reads `triggers:TapsForMana` as either a mana change (`Ability::mana_change`) or a
    normal triggered ability (`Trigger::tapped_for_mana`)."""
    node.expect("trigger_zones", ["Battlefield"])
    node.expect("origin", None)
    node.expect("destination", None)
    node.expect("phase", None)
    node.expect("optional", False)
    node.expect("damage_kind", "Any")
    node.expect("secondary", False)
    node.expect("valid_source", None)
    node.expect("batched", False)
    valid_card = node.take("valid_card")
    valid_target = node.take("valid_target")
    execute = node.take("execute")

    if "for mana of the chosen color" in build.description:
        raise Unsupported(
            "trigger:TapsForMana: tapping for mana of a specific color is unsupported",
            "trigger:TapsForMana.mana_color_filter",
        )

    effect_type = (
        execute.get("effect", {}).get("type")
        if isinstance(execute, dict) and isinstance(execute.get("effect"), dict)
        else None
    )

    if effect_type == "Mana":
        effect = _expect_plain_execute(Node(execute, "trigger.execute"))
        added = _read_added(effect, build.description)
        tapped = _read_tapped(valid_card, valid_target, build)
        return [
            Ability(
                f"Ability::mana_change(&ManaChange::Adds {{ tapped: {tapped}, added: {added} }})"
            )
        ]

    if effect_type == "Unimplemented":
        tapped_expr = TYPE_PRODUCED_DESCRIPTIONS.get(build.description)
        if tapped_expr is None:
            raise Unsupported(
                "trigger:TapsForMana: unimplemented effect",
                "effect:Unimplemented",
            )
        _expect_plain_execute(Node(execute, "trigger.execute"))
        return [
            Ability(
                f"Ability::mana_change(&ManaChange::Adds {{ tapped: {tapped_expr}, added: Added::TypeProduced }})"
            )
        ]

    subject = _read_subject(valid_card, build)
    if valid_target is None:
        whose = "Players::EachPlayer"
    elif valid_target == YOU_TARGET:
        whose = "Players::You"
    else:
        raise Unsupported(
            f"trigger:TapsForMana: unsupported valid_target {valid_target!r}",
            "trigger:TapsForMana.valid_target",
        )
    builder = f"Ability::triggered(&Trigger::tapped_for_mana({subject}, {whose}))"
    return [ability(execute, build, builder)]


TRIGGERS.register("TapsForMana", taps_for_mana)

_TAPS_FOR_MANA_PLAYER: re.Pattern[str] = re.compile(
    r"Whenever a player taps [^,]+ for mana, "
)
_OTHER_PLAYER: re.Pattern[str] = re.compile(
    r"\btarget\b|\beach player\b|\beach opponent\b|\bcontroller\b|\bowner\b|\bdefending\b"
    r"|\bchooses?\b|\byou\b|\byour\b"
)
_THAT_PLAYER: Target = Target(players="that_player()")
_prev_triggering_player: Callable[[Node, Build, TargetCounts | None], Target] = (
    TARGETS.reader("TriggeringPlayer")
)


def _triggering_player(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    found = _TAPS_FOR_MANA_PLAYER.match(build.description)
    if found is not None:
        if _OTHER_PLAYER.search(build.description[found.end() :]):
            raise Unsupported(
                "target: TriggeringPlayer beside another player",
                "target:TriggeringPlayer",
            )
        return _THAT_PLAYER
    return _prev_triggering_player(node, build, up_to)


TARGETS.readers["TriggeringPlayer"] = _triggering_player

_prev_deal_damage: Callable[[Node, Build], str] = EFFECTS.reader("DealDamage")


def _deal_damage(code: Node, build: Build) -> str:
    if (
        build.scope.duration is None
        and build.scope.distribute is None
        and code.fields.get("target") == {"type": "TriggeringPlayer"}
    ):
        subject = target(code.take("target"), build, build.scope.up_to)
        if subject.players and not subject.spec:
            amount = _fixed_count(code.take("amount"), "effect.amount")
            return f"deal_damage_to({subject.players}, {amount})"
    return _prev_deal_damage(code, build)


EFFECTS.readers["DealDamage"] = _deal_damage

"""Readers for tap, sacrifice, life, cycling and other trigger events."""

from __future__ import annotations

import re
from dataclasses import replace

from ..amounts import condition
from ..build import Ability, Build
from ..compose import ability
from ..node import Json, Node, Unsupported, items, node_kind, tag
from ..registry import TRIGGER_QUALIFIERS, TRIGGERS
from ..targets import filter_of
from . import b14_words

SELF = {"type": "SelfRef"}
ATTACHED = {"type": "AttachedTo"}
CONTROLLER = {"type": "Controller"}
ANOTHER: Json = {"type": "Another"}
BATTLEFIELD = ["Battlefield"]
GRAVEYARD = ["Graveyard"]
CYCLING_ZONES = ".in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))"
SELF_REFERENCE = r"~|[A-Z][\w'’,-]*(?: [A-Z][\w'’,-]*| (?:of|the|and|de|da))*"
TAP_WORDING: re.Pattern[str] = re.compile(
    r"^(?:Whenever|When) (.+?) becomes (tapped|untapped)(?:, |$)"
)
COMPOUND_TAP: re.Pattern[str] = re.compile(r"\b(?:or|and|during|while)\b")
SACRIFICE_WORDING: re.Pattern[str] = re.compile(
    r"^(?:Whenever|When) (you sacrifice|an opponent sacrifices|a player sacrifices)"
    r" (a|an|another) ([^,]+), "
)
SACRIFICERS: dict[str, tuple[str, str | None]] = {
    "you sacrifice": ("Players::You", "You"),
    "an opponent sacrifices": ("Players::EachOpponent", "Opponent"),
    "a player sacrifices": ("Players::EachPlayer", None),
}
LOSE_LIFE: re.Pattern[str] = re.compile(r"^(?:Whenever|When) you lose life, ")
LIFE_LOST_MULTIPLIER: re.Pattern[str] = re.compile(r"\bfor each \d+ life you lost\b")
TARGET_GAINS_LIFE: re.Pattern[str] = re.compile(r"\btarget (?:opponent|player) gains\b")
ADD_MANA: re.Pattern[str] = re.compile(r"\band add \{")
CYCLE_SELF: re.Pattern[str] = re.compile(
    rf"^When you cycle (?:this card|{SELF_REFERENCE}), "
)
CYCLE_OTHER: re.Pattern[str] = re.compile(
    r"^Whenever (you cycle|a player cycles) (a|another) card, "
)
CAST_OR_COPY: re.Pattern[str] = re.compile(
    r"^Whenever you cast or copy an instant or sorcery spell, "
)
CRIME: re.Pattern[str] = re.compile(r"^Whenever you commit a crime, ")
TRANSFORM: re.Pattern[str] = re.compile(
    r"^(?:When|Whenever) (?:this \w+|~) transforms into ([^,]+), "
)
TRANSFORM_ALTERNATIVE: re.Pattern[str] = re.compile(r"\b(?:or|and|dies)\b")
TOKEN_WORDING: re.Pattern[str] = re.compile(
    r"^Whenever you create one or more (creature )?tokens, "
)
EXERT: re.Pattern[str] = re.compile(
    rf"^You may exert (?:this creature|{SELF_REFERENCE}) as (?:it|he|she) attacks\. "
    r"When you do, "
)


def reject(node: Node, field: str, message: str) -> Unsupported:
    path = node.field_kind(field)
    return Unsupported(f"{path}: {message}", path)


def opening(pattern: re.Pattern[str], description: str, node: Node) -> re.Match[str]:
    match = pattern.match(description)
    if match is None:
        raise reject(node, "description", "unsupported trigger wording")
    return match


def typed(types: list[str], properties: list[Json] | None = None) -> Json:
    return {
        "type": "Typed",
        "type_filters": types,
        "controller": None,
        "properties": properties or [],
    }


def alternatives(value: object, path: str) -> list[object]:
    if tag(value) != "Or":
        return [value]
    node = Node(value, path)
    node.expect("type", "Or")
    branches = items(node.take("filters"))
    node.finish()
    if len(branches) < 2 or any(tag(branch) != "Typed" for branch in branches):
        raise Unsupported(f"{path}: expected only Typed alternatives", f"{path}:Or")
    return branches


def subject(value: object, build: Build, *, sacrificer: str | None = None) -> str:
    if sacrificer is None:
        if value == SELF:
            return "vellum_card::Subject::This"
        if value == ATTACHED:
            return "vellum_card::Subject::AttachedTo"
    filters: list[str] = []
    others: set[bool] = set()
    for branch in alternatives(value, "valid_card"):
        if tag(branch) != "Typed":
            kind = node_kind("valid_card", tag(branch))
            raise Unsupported(f"valid_card: unsupported subject {branch!r}", kind)
        node = Node(branch, "valid_card")
        node.expect("type", "Typed")
        if sacrificer is not None:
            node.expect("controller", SACRIFICERS[sacrificer][1])
        properties = items(node.take("properties", []))
        others.add(ANOTHER in properties)
        node.fields["properties"] = [prop for prop in properties if prop != ANOTHER]
        filters.append(filter_of(node, build))
        node.finish()
    if len(others) > 1:
        raise Unsupported("valid_card: mixed Another alternatives", "valid_card:Or")
    variant = "Another" if True in others else "A"
    filter_code = (
        filters[0] if len(filters) == 1 else f"Filter::AnyOf(&[{', '.join(filters)}])"
    )
    return f"vellum_card::Subject::{variant}({filter_code})"


def constructed(expression: str) -> str:
    # The subject or spell filter can require a const function call.
    return f"Ability::triggered(&const {{ Trigger::{expression} }})"


def constant(name: str) -> str:
    return f"Ability::triggered(&Trigger::{name})"


def check_effect_text(effect: Node, description: str) -> None:
    body = Node(effect.fields.get("effect"), "effect")
    # Phase drops part of these clauses while leaving a supported effect shape.
    if "target opponent or planeswalker" in description and body.fields.get(
        "target"
    ) == {**typed([]), "controller": "Opponent"}:
        raise Unsupported(
            "effect.target: Phase dropped the planeswalker option",
            "target:OpponentOrPlaneswalker",
        )
    if (
        LIFE_LOST_MULTIPLIER.search(description)
        and tag(body.fields.get("amount")) == "Fixed"
    ):
        raise Unsupported(
            "effect.amount: Phase dropped the life lost", "qty:EventContextAmount"
        )
    if (
        body.fields.get("type") == "GainLife"
        and body.fields.get("target") is None
        and TARGET_GAINS_LIFE.search(description)
    ):
        raise Unsupported(
            "effect.target: Phase dropped the life recipient", "effect.target"
        )
    if (
        body.fields.get("type") != "Mana"
        and effect.fields.get("sub_ability") is None
        and ADD_MANA.search(description)
    ):
        raise Unsupported("effect: Phase dropped the mana clause", "effect:Mana")


def finish(
    node: Node,
    build: Build,
    builder: str,
    match: re.Match[str] | None = None,
    *,
    zones: str = ".in_graveyard()",
    batched: bool = False,
) -> list[Ability]:
    for field in ("valid_card", "valid_target", "valid_source", "counter_filter"):
        node.expect(field, None)
    node.expect("unless_pay", None)
    node.expect("origin", None)
    node.expect("destination", None)
    node.expect("phase", None)
    node.expect("damage_kind", "Any")
    node.expect("secondary", False)
    node.expect("batched", batched, required=batched)
    active = node.take("trigger_zones", BATTLEFIELD)
    if active == GRAVEYARD and zones:
        builder += zones
    elif active != BATTLEFIELD or zones == CYCLING_ZONES:
        raise reject(node, "trigger_zones", "unsupported trigger zones")

    effect = Node(node.take("execute"), f"{node.path}.execute")
    optional = node.take("optional", False)
    if optional is True and b14_words.head_says_may(effect.fields):
        # The head's reader says who may, so the whole "may" is the effect's.
        optional = False
    effect_optional = effect.take("optional", False)
    node.finish()
    if (
        type(optional) is not bool
        or type(effect_optional) is not bool
        or (
            optional
            and (
                match is None or not match.string[match.end() :].startswith("you may ")
            )
        )
    ):
        raise reject(node, "optional", "expected one optional effect")
    if effect_optional and not optional:
        # Only the instruction is optional: `compose.ability` reads who may.
        effect.fields["optional"] = True
    check_effect_text(effect, build.description)
    drafted = ability(effect.fields, build, builder)
    # The PayCost fold already represents the optional payment inside the effect.
    if optional and tag(effect.fields.get("effect")) != "PayCost":
        drafted = replace(
            drafted, effects=(f"may(you(), &{drafted.effect_expression()})",)
        )
    return [drafted]


def validate_tap(mode: str, word: str, node: Node) -> None:
    node.path = f"triggers:{mode}"
    match = opening(TAP_WORDING, str(node.fields.get("description")), node)
    if match[2] != word or COMPOUND_TAP.search(match[1]):
        raise reject(node, "description", "expected a single unrestricted tap event")
    if node.fields.get("unless_pay") is not None:
        raise reject(node, "unless_pay", "unsupported trigger payment")


def register_tap(mode: str, word: str, name: str) -> None:
    def read(node: Node, build: Build) -> list[Ability]:
        node.path = f"triggers:{mode}"
        match = opening(TAP_WORDING, build.description, node)
        valid_card = node.take("valid_card")
        builder = (
            constant(name)
            if valid_card == SELF
            else constructed(f"becomes_{word}({subject(valid_card, build)})")
        )
        return finish(
            node,
            build,
            builder,
            match,
            zones="" if valid_card == ATTACHED else ".in_graveyard()",
        )

    def validate(node: Node) -> None:
        validate_tap(mode, word, node)

    TRIGGERS.register(mode, read, validate=validate)


def sacrificed(node: Node, build: Build) -> list[Ability]:
    node.path = "triggers:Sacrificed"
    valid_card = node.take("valid_card")
    # Reject an invalid subject before reading wording that may mention that subject.
    alternatives(valid_card, "valid_card")
    if tag(valid_card) not in ("Typed", "Or"):
        kind = node_kind("valid_card", tag(valid_card))
        raise Unsupported("valid_card: expected a filtered sacrifice subject", kind)
    match = opening(SACRIFICE_WORDING, build.description, node)
    if re.search(r"\b(?:and|during|while|is sacrificed|destroyed)\b", match[3]) or (
        " or " in match[3]
    ) != (tag(valid_card) == "Or"):
        raise reject(node, "description", "unsupported sacrifice clause")
    players, _ = SACRIFICERS[match[1]]
    who = subject(valid_card, build, sacrificer=match[1])
    if who.startswith("vellum_card::Subject::Another(") != (match[2] == "another"):
        raise reject(
            node, "description", "the subject disagrees with the printed clause"
        )
    return finish(node, build, constructed(f"sacrifices({players}, {who})"), match)


def life_lost(node: Node, build: Build) -> list[Ability]:
    node.path = "triggers:LifeLost"
    match = opening(LOSE_LIFE, build.description, node)
    node.expect("valid_target", CONTROLLER, required=True)
    return finish(node, build, constructed("loses_life(Players::You)"), match)


def cycled(node: Node, build: Build) -> list[Ability]:
    node.path = "triggers:Cycled"
    valid_card = node.take("valid_card")
    if valid_card == SELF:
        match = opening(CYCLE_SELF, build.description, node)
        return finish(node, build, constant("CYCLED"), match, zones=CYCLING_ZONES)
    match = opening(CYCLE_OTHER, build.description, node)
    own = match[1] == "you cycle"
    other_card = match[2] == "another"
    node.expect("valid_target", CONTROLLER if own else None, required=own)
    if valid_card != (typed([], [ANOTHER]) if other_card else None):
        raise reject(
            node, "valid_card", "the subject disagrees with the printed clause"
        )
    players = "You" if own else "EachPlayer"
    variant = "Another" if other_card else "A"
    builder = constructed(
        f"cycles(Players::{players}, vellum_card::Subject::{variant}(Filter::Any))"
    )
    return finish(node, build, builder, match, zones="")


def cast_or_copy(node: Node, build: Build) -> list[Ability]:
    node.path = "triggers:SpellCastOrCopy"
    match = opening(CAST_OR_COPY, build.description, node)
    node.expect("valid_target", CONTROLLER, required=True)
    node.expect(
        "valid_card",
        {"type": "Or", "filters": [typed(["Instant"]), typed(["Sorcery"])]},
        required=True,
    )
    builder = constructed("casts_or_copies(Players::You, instant_or_sorcery())")
    if f"Magecraft — {build.description}" in build.oracle_lines:
        builder += ".magecraft()"
    return finish(node, build, builder, match)


def crime(node: Node, build: Build) -> list[Ability]:
    node.path = "triggers:CommitCrime"
    match = opening(CRIME, build.description, node)
    return finish(node, build, constant("YOU_COMMIT_A_CRIME"), match)


def transformed(node: Node, build: Build) -> list[Ability]:
    node.path = "triggers:Transformed"
    source = node.take("valid_source")
    if source != SELF:
        kind = node_kind("valid_source", tag(source))
        raise Unsupported("valid_source: expected SelfRef", kind)
    match = opening(TRANSFORM, build.description, node)
    if TRANSFORM_ALTERNATIVE.search(match[1]):
        raise reject(node, "description", "expected a single transform event")
    builder = constant("of(TriggerEvent::Transforms, vellum_card::Subject::This)")
    return finish(node, build, builder, match)


def state(node: Node, build: Build) -> list[Ability]:
    node.path = "triggers:StateCondition"
    node.take("description")
    node.expect("constraint", None)
    node.expect("valid_card", SELF, required=True)
    expression = condition(node.take("condition"), build)
    return finish(node, build, constant(f"state(&{expression})"))


def token_created(node: Node, build: Build) -> list[Ability]:
    node.path = "triggers:TokenCreated"
    match = opening(TOKEN_WORDING, build.description, node)
    node.expect("valid_target", CONTROLLER, required=True)
    node.expect("valid_card", typed(["Creature"]) if match[1] else None)
    tokens = "creature()" if match[1] else "Filter::Any"
    return finish(
        node,
        build,
        constructed(f"creates_tokens(Players::You, {tokens})"),
        match,
        batched=True,
    )


def validate_exert(node: Node) -> None:
    node.path = "triggers:Exerted"
    opening(EXERT, str(node.fields.get("description")), node)
    node.expect("constraint", None)
    if node.fields.get("condition") is not None:
        raise reject(node, "description", "conditional exert is unsupported")


def exerted(node: Node, build: Build) -> list[Ability]:
    node.path = "triggers:Exerted"
    node.expect("valid_card", SELF, required=True)
    index = build.next_index()
    linked = Ability.with_relative_index(
        "Ability::exert(Some(AbilityIx::new($INDEX)))", index, 1
    )
    return [
        linked,
        *finish(
            node,
            build,
            constant("REFLEXIVE"),
            opening(EXERT, build.description, node),
            zones="",
        ),
    ]


register_tap("Taps", "tapped", "BECOMES_TAPPED")
register_tap("Untaps", "untapped", "BECOMES_UNTAPPED")
TRIGGERS.register("Sacrificed", sacrificed)
TRIGGERS.register("LifeLost", life_lost)
TRIGGERS.register("Cycled", cycled)
TRIGGERS.register("SpellCastOrCopy", cast_or_copy)
TRIGGERS.register("CommitCrime", crime)
TRIGGERS.register("Transformed", transformed)
TRIGGER_QUALIFIERS.register("StateCondition+ControlsNone", state)
TRIGGERS.register("TokenCreated", token_created)
TRIGGERS.register("Exerted", exerted, validate=validate_exert)

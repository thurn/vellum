"""The prevention shields, "exile it instead" riders and damage changes that the other
readers refuse.

- "Prevent the next 2 damage that would be dealt to target artifact creature this turn.",
  and the same for this creature, for the enchanted creature, for each creature of a group
  (one shield each) and for damage dealt by this permanent.
- "Prevent all combat damage that would be dealt this turn." is one shield for every player
  and every permanent, including those that arrive later (CR 611.2c).
- "~ deals 5 damage to target creature or planeswalker. If that permanent would die this
  turn, exile it instead."
- Damage doubled or increased to a player, or to a player and their permanents.

Every sentence is compared with the Oracle text, because Phase drops words from a shield.
"""

from __future__ import annotations

import re
from collections.abc import Callable
from typing import cast

from ..build import Ability, Build
from ..effects_players import recipients
from ..node import Json, Node, Unsupported, tag
from ..registry import EFFECTS, REPLACEMENTS, Reader
from ..targets import target

# Imported for its registration, which the reader here wraps.
from . import b9_prevention as _  # noqa: F401
from . import b14_damagetrig
from .b14_damagetrig import Recipient

# The words for the permanent with the ability, or for one an earlier sentence named.
IT = r"(?:~|it|him|her|them|this [a-z]+)"
EVERYTHING = (
    "Recipients::Both(Players::EachPlayer, Objects::All { zone: Zone::Battlefield, "
    "filter: Filter::Any })"
)
DAMAGE = {"AllDamage": (False, "damage"), "CombatDamage": (True, "combat damage")}


def refuse(detail: str) -> Unsupported:
    label = f"effect:PreventDamage@{detail}"
    return Unsupported(f"{label}: unsupported", label)


def power_words(item: Json) -> str | None:
    """ "with power 5 or greater", or None for another property."""
    value = item.get("value")
    if item.get("type") != "PowerGE" or not isinstance(value, dict):
        return None
    fixed = cast(Json, value)
    n = fixed.get("value")
    if fixed.get("type") != "Fixed" or not isinstance(n, int):
        return None
    return f"with power {n} or greater"


def noun(value: object, plural: bool = False) -> str | None:
    """The words of one `Typed` filter, such as "tapped Merfolk creature" or "creature with
    power 5 or greater", or None for a filter this does not say."""
    node = cast(Json, value)
    if tag(value) != "Typed" or node.get("controller") not in (None, "You"):
        return None
    before: list[str] = []
    after: list[str] = []
    for item in cast(list[Json], node.get("properties") or []):
        match item:
            case {"type": "HasSupertype", "value": "Legendary"}:
                before.append("legendary")
            case {"type": "Tapped"}:
                before.append("tapped")
            case {"type": "Attacking"}:
                before.append("attacking")
            case {"type": "WithKeyword", "value": "Flying"}:
                after.append("with flying")
            case _:
                power = power_words(item)
                if power is None:
                    return None
                after.append(power)
    types: list[str] = []
    for item in cast(list[object], node.get("type_filters") or []):
        match item:
            case "Creature" | "Artifact" | "Planeswalker":
                types.append(str(item).lower())
            case {"Subtype": str(name)}:
                types.append(name)
            case _:
                return None
    if not types:
        return None
    # "artifact creature" and "Sliver creature": the card type "creature" comes last.
    types.sort(key=lambda word: word == "creature")
    if plural:
        types[-1] += "s"
    control = ["you control"] if node.get("controller") == "You" else []
    return " ".join([*before, *types, *control, *after])


def either_noun(value: object) -> str | None:
    """The words after "target" for a `Typed` filter or an `Or` of players and filters."""
    if tag(value) != "Or":
        return noun(value)
    branches = cast(list[Json], cast(Json, value).get("filters") or [])
    words: list[str] = []
    for branch in branches:
        said = "player" if branch == {"type": "Player"} else noun(branch)
        if said is None:
            return None
        words.append(said)
    # "tapped Merfolk or Kithkin creature" shares its first and last words.
    split = [word.split(" ") for word in words]
    if len(split) == 2 and len(split[0]) == len(split[1]) == 3:
        first, second = split
        if first[0] == second[0] and first[2] == second[2]:
            return f"{first[0]} {first[1]} or {second[1]} {first[2]}"
    if len(words) == 2:
        return " or ".join(words)
    return f"{', '.join(words[:-1])}, or {words[-1]}" if words else None


def shield(to: str, prevention: str, side: str = "To", combat: bool = False) -> str:
    return (
        f"prevent_damage({to}, Prevention::{prevention}, None, PreventSide::{side}, "
        f"{'true' if combat else 'false'})"
    )


def says(build: Build, clause: str) -> None:
    text = build.description
    if "this way" in text or not re.search(rf"(?<![\w-]){clause}(?:\.|$)", text, re.I):
        raise refuse("description")


def targeted(raw: object, build: Build) -> str:
    subject = target(raw, build, build.scope.up_to)
    build.subject = subject
    if subject.kind == "PermanentOrPlayer" and not build.targets:
        index = build.add_target(subject.spec)
        build.uses.add("use vellum_card::SpecIx;")
        return f"Recipients::target(SpecIx::new({index}))"
    if subject.spec or subject.players:
        return recipients(subject, build)
    raise refuse("recipients")


def recipient(raw: object, scope: object, build: Build) -> tuple[str, str]:
    """The `Recipients` of a shield, adding its target, and the pattern of its words."""
    kind = tag(raw)
    if kind == "SelfRef":
        return "Recipients::Permanents(this())", IT
    if kind == "Controller":
        return "Recipients::Players(Players::You)", "you"
    if kind == "Any" and "any target" in build.description:
        return targeted(raw, build), "any target"
    if raw == {
        "type": "Typed",
        "type_filters": ["Creature"],
        "controller": None,
        "properties": [{"type": "EnchantedBy"}],
    }:
        return "Recipients::Permanents(Objects::AttachedTo)", "enchanted creature"
    if scope == {"type": "All"}:
        many = noun(raw, plural=True)
        one = noun(raw)
        if many is None or one is None:
            raise refuse("recipients")
        chosen = b14_damagetrig.filter_of(Node(raw, "PreventDamage.target"), build)
        return (
            f"Recipients::Permanents(permanents({chosen}))",
            f"(?:{re.escape(many)}|each {re.escape(one)})",
        )
    words = either_noun(raw)
    if words is None:
        raise refuse("target")
    return targeted(raw, build), f"target {re.escape(words)}"


def prevent(code: Node, build: Build) -> str:
    scope = build.scope
    if (
        scope.all_players
        or scope.distribute is not None
        or scope.duration not in (None, "UntilEndOfTurn")
        or code.take("prevention_duration") not in (None, "UntilEndOfTurn")
    ):
        raise refuse("scope")
    if "amount_dynamic" in code.fields:
        raise refuse("amount_dynamic")
    amount = code.take("amount")
    damage_scope = code.take("scope")
    if damage_scope not in DAMAGE:
        raise refuse("scope")
    combat, damage = DAMAGE[str(damage_scope)]
    group = code.take("recipient_scope")
    source = code.take("damage_source_filter")
    raw = code.take("target")
    if amount == "All":
        start = f"prevent all {damage} that would be dealt"
        if source is None and raw == {"type": "Any"}:
            says(build, f"{start} this turn")
            return shield(EVERYTHING, "All", combat=combat)
        if source is None:
            to, words = recipient(raw, group, build)
            says(build, f"{start} (?:to {words} this turn|this turn to {words})")
            return shield(to, "All", combat=combat)
        match source:
            case {
                "type": "And",
                "filters": [{"type": "ParentTargetSlot"}, chosen],
            } if raw == {"type": "Any"}:
                to, words = recipient(chosen, None, build)
                says(build, f"{start} (?:this turn by {words}|by {words} this turn)")
                return shield(to, "All", "By", combat)
            case _:
                raise refuse("source")
    if not (
        isinstance(amount, dict)
        and set(amount) == {"Next"}
        and isinstance(amount["Next"], int)
        and 1 <= amount["Next"] <= 255
    ):
        raise refuse("amount")
    n = amount["Next"]
    start = f"prevent the next {n} {damage} that would be dealt"
    if source == {"type": "SelfRef"} and raw == {"type": "Any"}:
        says(build, f"{start} by {IT} this turn")
        return shield("Recipients::Permanents(this())", f"Next({n})", "By", combat)
    if source is not None:
        raise refuse("source")
    to, words = recipient(raw, group, build)
    says(build, f"{start} (?:to {words} this turn|this turn to {words})")
    if not combat:
        return f"prevent_next_damage({to}, {n})"
    return shield(to, f"Next({n})", combat=combat)


def either(previous: Reader, mine: Reader) -> Reader:
    """`previous`, and `mine` for an effect that it refuses."""

    def read(code: Node, build: Build) -> str:
        def other() -> str | None:
            try:
                return mine(code, build)
            except Unsupported:
                return None

        return b14_damagetrig.retry(code, build, lambda: previous(code, build), other)

    return read


# The damage, any one more instruction, and the rider about the permanent damaged.
DIES: re.Pattern[str] = re.compile(
    r"^[^.]+? deals \d+ damage to target (?P<what>[^.]*?(?:creature|planeswalker))\. "
    r"(?:Exile up to one target [^.]+\. )?"
    r"If that (?P<noun>creature|permanent) would die this turn, exile it instead\.$"
)


def dies(code: Node, build: Build) -> str:
    """The exile rider of a damaging spell whose sentence `b13_exileinstead` refuses."""
    # Imported here: the module reads its own shape first.
    from .b13_exileinstead import exile_on_death

    found = DIES.match(build.description)
    if found is None or (
        found["noun"] == "creature" and "planeswalker" in found["what"]
    ):
        raise Unsupported(
            "AddTargetReplacement: another sentence",
            "effect:AddTargetReplacement.wording",
        )
    rider = code.take("target")
    if rider not in ({"type": "Any"}, {"type": "ParentTargetSlot", "index": 0}):
        raise Unsupported(
            "AddTargetReplacement: another target", "effect:AddTargetReplacement.target"
        )
    exile_on_death(code.take("replacement"))
    return "exile_instead_if_dies_this_turn(target())"


PLAYERS: dict[str, tuple[str, str, str]] = {
    # Phase's player: the `Players`, the words, and the words for them with permanents.
    "Any": ("Players::EachPlayer", "a player", "a permanent or player"),
    "Opponent": (
        "Players::EachOpponent",
        "an opponent",
        "an opponent or a permanent an opponent controls",
    ),
    "Controller": ("Players::You", "you", "you or a permanent you control"),
    "SourceChosenPlayer": (
        "Players::Chosen",
        "the chosen player",
        "the chosen player or a permanent they control",
    ),
}
AGAIN = ("", " to that player")
AGAIN_BOTH = ("", " to that player or permanent", " to that permanent or player")


def damaged(value: object) -> Recipient:
    """The recipient a `damage_target_filter` names."""
    match value:
        case {"Player": {"player": {"type": str(name)}}} if name in PLAYERS:
            players, words, _ = PLAYERS[name]
            return Recipient(f"Some(Recipients::Players({players}))", words, AGAIN)
        case {
            "PlayerOrPermanentsControlledBy": {
                "player": {"type": str(name)},
                "permanent_type": None,
            }
        } if (
            name in PLAYERS and name != "Any"
        ):
            players, _, words = PLAYERS[name]
            expression = (
                f"Some(Recipients::Both({players}, Objects::All {{ zone: "
                f"Zone::Battlefield, filter: Filter::Whose(&{players}) }}))"
            )
            return Recipient(expression, words, AGAIN_BOTH)
        case _:
            kind = next(iter(cast(Json, value)), "null") if value else "null"
            raise Unsupported(
                "damage_target_filter: unsupported", f"damage_target_filter:{kind}"
            )


_damage_change: Callable[[Node, Build], Ability] = REPLACEMENTS.reader("DamageDone")


def changed(node: Node, build: Build) -> Ability:
    def mine() -> Ability | None:
        if not isinstance(node.fields.get("damage_target_filter"), dict):
            return None
        to = damaged(node.take("damage_target_filter"))
        return b14_damagetrig.own_refusal(
            lambda: b14_damagetrig.change(node, build, to)
        )

    return b14_damagetrig.retry(node, build, lambda: _damage_change(node, build), mine)


EFFECTS.readers["PreventDamage"] = either(EFFECTS.reader("PreventDamage"), prevent)
EFFECTS.readers["AddTargetReplacement"] = either(
    EFFECTS.reader("AddTargetReplacement"), dies
)
REPLACEMENTS.readers["DamageDone"] = changed

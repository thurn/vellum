"""Permissions to cast, and keywords for spells: Phase's `CastWithFlash`,
`CastWithKeyword` and `GraveyardCastPermission` static modes.

- "You may cast [Quality] spells as though they had flash." is `Governed::CastSpells`
  with `When::AsInstant` (CR 702.8a).
- "[Quality] spells you cast have convoke." (or delve, improvise) is
  `Governed::GrantPayment`.
- "You may cast this card from your graveyard." (or from exile) is
  `Ability::cast_self_from`, "Once during each of your turns, you may cast a [Quality]
  spell from your graveyard." is `Ability::cast_from_graveyard_each_turn`, and "You may
  play lands from your graveyard." is `Governed::PlayLandsFrom`.

Each sentence is matched whole, so that a clause Phase dropped is refused. No other
keyword can be given to a spell here (`CastWithKeyword:<keyword>`), and no permission
with an extra cost, a replacement or a counter is read (`GraveyardCastPermission.<field>`).
"""

from __future__ import annotations

import re

from ..amounts import condition as read_condition
from ..build import Ability, Build
from ..node import Node, Unsupported, items, tag
from ..registry import CONDITIONED_STATIC_MODES
from ..statics_rules import quiet
from .b13_reduce import WORD, conditioned, refuse, spells_of

FLASH: re.Pattern[str] = re.compile(
    WORD + r"(?P<as>As long as [^,]+, )?(?P<who>[Yy]ou|Any player) may cast "
    r"(?:[\w ,-]+ )?spells as though they had flash\."
)
PAYMENT: re.Pattern[str] = re.compile(
    WORD
    + r"(?:[A-Z][\w-]* )*?[Ss]pells you cast have (?P<keyword>convoke|delve|improvise)\."
)
SELF_CAST: re.Pattern[str] = re.compile(
    WORD + r"You may cast this card from (?P<zone>your graveyard|exile)"
    r"(?P<condition> (?:if|as long as) [^.]+)?\."
)
EACH_TURN: re.Pattern[str] = re.compile(
    WORD + r"Once during each of your turns, you may cast an? [\w ,-]+ spell "
    r"from your graveyard\."
)
PLAY_LANDS = "You may play lands from your graveyard."
SELF_ZONES: dict[str, str] = {"your graveyard": "Graveyard", "exile": "Exile"}


def spells_and_caster(value: object, build: Build, kind: str) -> tuple[str, object]:
    """The `Filter` of the spells an `affected` names and its `controller`, which each
    alternative of an `Or` must share."""
    if tag(value) == "Or":
        node = Node(value, f"{kind}.affected")
        node.take("type")
        branches = [
            spells_and_caster(b, build, kind) for b in items(node.take("filters"))
        ]
        node.finish()
        casters = {caster for _, caster in branches}
        if len(branches) < 2 or len(casters) != 1:
            raise refuse(f"{kind}.affected", "alternatives with different casters")
        filters = ", ".join(spells for spells, _ in branches)
        return f"Filter::AnyOf(&[{filters}])", casters.pop()
    node = Node(value, f"{kind}.affected")
    node.expect("type", "Typed", required=True)
    controller = node.take("controller")
    typed = {
        "type": "Typed",
        "type_filters": node.take("type_filters"),
        "controller": None,
        "properties": node.take("properties", []),
    }
    node.finish()
    return spells_of(typed, build, kind), controller


def any_zone(node: Node, zones: list[str]) -> None:
    """The fields of a permission, whose `active_zones` may be any one of `zones`."""
    active = node.take("active_zones", [])
    if active not in ([], *([zone] for zone in zones)):
        raise refuse("static.active_zones", f"unsupported {active!r}")
    quiet(node, "static")


def rule(players: str, what: str, when: str) -> str:
    return (
        f"Ability::rule_change(&RuleChange {{ players: Players::{players}, "
        f"what: Governed::{what}, when: When::{when} }})"
    )


def cast_with_flash(node: Node, build: Build) -> Ability:
    kind = "CastWithFlash"
    wording = FLASH.fullmatch(build.description.strip())
    if wording is None:
        raise refuse(f"{kind}.wording", "unsupported wording")
    condition = node.take("condition")
    if (wording["as"] is None) != (condition is None):
        raise refuse(f"{kind}.wording", "the condition differs from the text")
    spells, caster = spells_and_caster(node.take("affected"), build, kind)
    expected = None if wording["who"] == "Any player" else "You"
    if caster != expected:
        raise refuse(f"{kind}.affected", "the caster differs from the text")
    any_zone(node, ["Battlefield"])
    players = "EachPlayer" if caster is None else "You"
    return Ability(
        conditioned(
            rule(players, f"CastSpells({spells})", "AsInstant"), condition, build
        )
    )


def cast_with_keyword(node: Node, build: Build) -> Ability:
    kind = "CastWithKeyword"
    mode = Node(node.take("mode"), "static.mode")
    fields = Node(mode.take(kind), kind)
    mode.finish()
    keyword = fields.take("keyword")
    fields.finish()
    name = next(iter(keyword)) if isinstance(keyword, dict) and keyword else keyword
    if keyword not in ("Convoke", "Delve", "Improvise"):
        raise Unsupported(f"{kind}: no spell can be given {name}", f"{kind}:{name}")
    wording = PAYMENT.fullmatch(build.description.strip())
    if wording is None or wording["keyword"] != str(keyword).lower():
        raise refuse(f"{kind}.wording", "unsupported wording")
    node.expect("condition", None)
    spells, caster = spells_and_caster(node.take("affected"), build, kind)
    if caster != "You":
        raise refuse(f"{kind}.affected", "another caster")
    any_zone(node, ["Battlefield"])
    granted = f"GrantPayment {{ spells: {spells}, keyword: Keywords::{str(keyword).upper()} }}"
    return Ability(rule("You", granted, "AsUsual"))


def self_cast(node: Node, build: Build) -> str:
    kind = "GraveyardCastPermission"
    wording = SELF_CAST.fullmatch(build.description.strip())
    if wording is None:
        raise refuse(f"{kind}.wording", "unsupported wording")
    condition = node.take("condition")
    if (wording["condition"] is None) != (condition is None):
        raise refuse(f"{kind}.wording", "the condition differs from the text")
    zone = SELF_ZONES[wording["zone"]]
    any_zone(node, [zone])
    if zone == "Exile":
        # The engine looks for the ability in a graveyard alone. From exile the permission is
        # `CastingOption::FromExile`, which is one of the face's casting options, no ability.
        raise refuse(f"{kind}.exile", "write `.casting(&[CastingOption::FromExile])`")
    permission = f"Ability::cast_self_from(Zone::{zone})"
    if condition is None:
        return permission
    # `statics.conditioned` gates rule changes only; this permission takes `only_if`.
    return f"{permission}.only_if(&{read_condition(condition, build)})"


def graveyard_permission(node: Node, build: Build) -> Ability:
    kind = "GraveyardCastPermission"
    mode = Node(node.take("mode"), "static.mode")
    fields = Node(mode.take(kind), kind)
    mode.finish()
    frequency = fields.take("frequency")
    play = fields.take("play_mode")
    fields.finish()
    affected = node.take("affected")
    if affected == {"type": "SelfRef"} and (frequency, play) == ("Unlimited", "Cast"):
        return Ability(self_cast(node, build))
    text = build.description.strip()
    if (frequency, play) == ("Unlimited", "Play"):
        lands = {
            "type": "Typed",
            "type_filters": ["Land"],
            "controller": None,
            "properties": [],
        }
        if text != PLAY_LANDS or affected != lands:
            raise refuse(f"{kind}.wording", "unsupported wording")
        node.expect("condition", None)
        any_zone(node, [])
        return Ability(rule("You", "PlayLandsFrom(Zone::Graveyard)", "AsUsual"))
    if (frequency, play) != ("OncePerTurn", "Cast"):
        raise refuse(f"{kind}.frequency", f"unsupported {frequency!r} {play!r}")
    if EACH_TURN.fullmatch(text) is None:
        raise refuse(f"{kind}.wording", "unsupported wording")
    node.expect("condition", {"type": "DuringYourTurn"}, required=True)
    spells, caster = spells_and_caster(affected, build, kind)
    if caster is not None:
        raise refuse(f"{kind}.affected", "another owner")
    any_zone(node, [])
    return Ability(f"Ability::cast_from_graveyard_each_turn(&{spells})")


CONDITIONED_STATIC_MODES.register("CastWithFlash", cast_with_flash)
CONDITIONED_STATIC_MODES.register("CastWithKeyword", cast_with_keyword)
CONDITIONED_STATIC_MODES.register("GraveyardCastPermission", graveyard_permission)

"""Life totals set to a number, control of every matching permanent, and removal from
combat.

- `SetLifeTotal` is `set_life`. A number that is counted for each player in turn ("each
  player's life total becomes the number of creatures they control") is done once for each
  of them (CR 119.5, CR 101.4).
- `GainControlAll` is `Modification::Control` of every permanent the filter matches.
- `RemoveFromCombat` is `CombatEffect::RemoveFromCombat` (CR 506.4).
"""

from __future__ import annotations

import re

from ..amounts import amount
from ..build import Build
from ..compose import MAY_FOLDS
from ..effects import targeted, unsupported
from ..effects_players import ENDS, OTHER_PLAYER, permanents_of, reject
from ..node import Node
from ..registry import DURATIONS, EFFECTS, FOLDS, duration_key
from ..targets import target

KEYWORD_EFFECT_USE = "use vellum_card::{CombatEffect, KeywordEffect};"


# "The highest life total among all players" (Phase's `aggregate`), as the amount of the
# player with the most or fewest life, read for each player in your place.
EXTREMES: dict[str, str] = {"Max": "Most", "Min": "Fewest"}
# "The number of creatures they control", counted for each player in turn.
THEIR_CREATURES: dict[str, object] = {
    "type": "Ref",
    "qty": {
        "type": "ObjectCount",
        "filter": {
            "type": "Typed",
            "type_filters": ["Creature"],
            "controller": "ScopedPlayer",
            "properties": [],
        },
    },
}


def extreme_life(value: object) -> str | None:
    for name, amount_name in EXTREMES.items():
        if value == {
            "type": "Ref",
            "qty": {
                "type": "LifeTotal",
                "player": {"type": "AllPlayers", "aggregate": name},
            },
        }:
            return (
                f"Amount::{amount_name}(Players::EachPlayer, "
                "&Amount::Life(Players::You))"
            )
    return None


def set_life_total(code: Node, build: Build) -> str:
    """ "Target player's life total becomes 20" and "each player's life total becomes ..."."""
    scope = build.scope
    if scope.duration is not None or scope.all_players:
        raise unsupported("SetLifeTotal")
    player = code.take("target")
    value = code.take("amount")
    subject = None
    if player == {"type": "Controller"}:
        players = "you()"
    elif player == {"type": "AllPlayers"}:
        players = "each_player()"
    else:
        subject = target(player, build)
        if not subject.players or not subject.spec:
            raise reject("SetLifeTotal", "target", "not a player")
        players = subject.players
    if value == THEIR_CREATURES:
        if players != "each_player()":
            raise reject("SetLifeTotal", "amount", "a scoped player and one player")
        build.uses.add("use vellum_card::Players;")
        return (
            "for_each_player(each_player(), &set_life(that_player(), "
            "Amount::Count(&permanents(Filter::All(&[creature(), "
            "Filter::Whose(&Players::ThatPlayer)])))))"
        )
    extreme = extreme_life(value)
    if extreme is not None:
        build.uses.add("use vellum_card::Players;")
    expression = f"set_life({players}, {extreme or amount(value, build)})"
    return targeted(build, subject, expression) if subject else expression


def gain_control_all(code: Node, build: Build) -> str:
    """As `GainControl`, only the ability's controller can gain control."""
    scope = build.scope
    if scope.all_players or OTHER_PLAYER.search(build.description):
        raise reject("GainControlAll", "player", "someone other than the controller")
    spec, objects = permanents_of(code, build, "GainControlAll")
    if scope.duration is None:
        # Phase may leave a duration out of the node and keep it in the text.
        if ENDS.search(build.description):
            raise reject("GainControlAll", "duration", "the text names one")
        until = "Duration::Indefinite"
    else:
        key = duration_key(scope.duration)
        if key not in DURATIONS:
            raise unsupported("GainControlAll")
        until = DURATIONS.reader(key)(scope.duration, build)
    if spec:
        build.add_target(spec)
    return f"modify({objects}, &[Modification::Control], {until})"


def remove_from_combat(code: Node, build: Build) -> str:
    scope = build.scope
    if scope.duration is not None or scope.all_players:
        raise unsupported("RemoveFromCombat")
    subject = target(code.take("target"), build, scope.up_to)
    if not subject.objects:
        raise reject("RemoveFromCombat", "target", "expected objects")
    build.uses.add(KEYWORD_EFFECT_USE)
    return targeted(
        build,
        subject,
        "Effect::Keyword(&KeywordEffect::Combat(CombatEffect::RemoveFromCombat("
        f"{subject.objects})))",
    )


# The untap and removal of a creature that became blocked. Phase writes "it" as the parent
# target of an ability that has none, so it is read from the sentence.
UNTAP_AND_REMOVE: re.Pattern[str] = re.compile(
    r"^Whenever (?:~|this creature) becomes blocked, you may untap it and remove it "
    r"from combat\.$"
)


def untap_and_remove(chain: list[Node], build: Build) -> str | None:
    """ "Untap it and remove it from combat", of the creature whose trigger this is."""
    it = {"type": "ParentTarget"}
    if len(chain) != 2 or build.targets:
        return None
    if [link.fields.get("effect") for link in chain] != [
        {"type": "Untap", "target": it},
        {"type": "RemoveFromCombat", "target": it},
    ] or not UNTAP_AND_REMOVE.match(build.description):
        return None
    if chain[1].fields.get("optional") or chain[1].fields.get("condition"):
        return None
    build.uses.add(KEYWORD_EFFECT_USE)
    return (
        "sequence(&[Effect::Untap(this()), "
        "Effect::Keyword(&KeywordEffect::Combat("
        "CombatEffect::RemoveFromCombat(this())))])"
    )


FOLDS.add(untap_and_remove)
MAY_FOLDS.append(untap_and_remove)
EFFECTS.register("SetLifeTotal", set_life_total)
EFFECTS.register("GainControlAll", gain_control_all)
EFFECTS.register("RemoveFromCombat", remove_from_combat)

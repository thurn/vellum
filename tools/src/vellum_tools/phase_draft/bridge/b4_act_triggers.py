"""Readers for act triggers on a player's library (`TriggerEvent::Acts`): "whenever you
scry", "whenever you surveil", "whenever you scry or surveil" and "whenever an opponent
searches their library".

Phase gives each act a mode of its own (`Scry`, `Surveil`, `SearchedLibrary`), and a set of
them as `PlayerPerformedAction` with `player_actions`. The acting player is `valid_target`:
`Controller` for "you", a `Typed` filter with no types whose controller is `Opponent` for "an
opponent". Each reader also requires the Oracle opening that says the same player and acts,
and rejects anything else.

Phase marks Archivist of Oghma's effect `player_scope: TriggeringPlayer` though its Oracle
text says "you gain 1 life and draw a card". The scope is dropped only where the effect's
sentence is about "you" and names no other player; any other scoped effect is rejected.
"""

from __future__ import annotations

import re

from ..build import Ability, Build
from ..compose import ability
from ..node import Node, Unsupported
from ..registry import TRIGGERS, TriggerReader

YOU: dict[str, object] = {"type": "Controller"}
OPPONENT: dict[str, object] = {
    "type": "Typed",
    "type_filters": [],
    "controller": "Opponent",
    "properties": [],
}

# Each act set's Vellum constructor, and its Oracle verbs after "you" and after "an
# opponent".
ACTS: dict[tuple[str, ...], tuple[str, str, str]] = {
    ("Scry",): ("scries", "scry", "scries"),
    ("Surveil",): ("surveils", "surveil", "surveils"),
    ("Scry", "Surveil"): (
        "scries_or_surveils",
        "scry or surveil",
        "scries or surveils",
    ),
    ("SearchedLibrary",): (
        "searches_library",
        "search your library",
        "searches their library",
    ),
}

# The players a trigger may name, by `valid_target`: the Vellum players and the Oracle
# words for them.
PLAYERS: tuple[tuple[dict[str, object], str, str], ...] = (
    (YOU, "Players::You", "you"),
    (OPPONENT, "Players::EachOpponent", "an opponent"),
)

# Words of an effect that name a player other than "you".
OTHER_PLAYER: re.Pattern[str] = re.compile(r"\b(?:that player|they|their|them)\b")


def head(node: Node, build: Build, mode: str, acts: tuple[str, ...]) -> str:
    """The trigger's builder for the act set `acts`, from its player and Oracle opening."""
    node.expect("valid_card", None)
    node.expect("trigger_zones", ["Battlefield"])
    node.expect("origin", None)
    node.expect("destination", None)
    node.expect("phase", None)
    node.expect("optional", False)
    node.expect("damage_kind", "Any")
    node.expect("secondary", False)
    node.expect("valid_source", None)
    node.expect("batched", False)
    valid_target = node.take("valid_target")
    constructor, first, third = ACTS[acts]
    for phase, players, words in PLAYERS:
        if valid_target != phase:
            continue
        verb = first if players == "Players::You" else third
        if not build.description.startswith(f"Whenever {words} {verb}, "):
            raise Unsupported(
                f"trigger.{mode}: unsupported wording", f"trigger:{mode}.wording"
            )
        return f"Ability::triggered(&Trigger::{constructor}({players}))"
    raise Unsupported(
        f"trigger.{mode}: unsupported player {valid_target!r}",
        f"trigger:{mode}.valid_target",
    )


def execute(node: Node, build: Build) -> object:
    """The trigger's `execute`, without a `TriggeringPlayer` scope Phase gives an effect
    whose sentence is about "you" alone."""
    value = node.take("execute")
    if not isinstance(value, dict) or "player_scope" not in value:
        return value
    effect = build.description.split(", ", 1)[1] if ", " in build.description else ""
    if value["player_scope"] != {"type": "TriggeringPlayer"} or (
        not effect.startswith("you ") or OTHER_PLAYER.search(effect)
    ):
        raise Unsupported(
            f"ability.player_scope: unsupported value {value['player_scope']!r}",
            "ability.player_scope",
        )
    return {key: field for key, field in value.items() if key != "player_scope"}


def act_trigger(mode: str) -> TriggerReader:
    """The reader of the mode of one act."""

    def read(node: Node, build: Build) -> list[Ability]:
        builder = head(node, build, mode, (mode,))
        return [ability(execute(node, build), build, builder)]

    return read


def player_performed_action(node: Node, build: Build) -> list[Ability]:
    """ "Whenever you scry or surveil" and "whenever an opponent scries or surveils"; any
    other set of actions is rejected."""
    actions = node.take("player_actions")
    if actions != ["Scry", "Surveil"]:
        raise Unsupported(
            f"trigger.PlayerPerformedAction: unsupported actions {actions!r}",
            "trigger:PlayerPerformedAction.actions",
        )
    builder = head(node, build, "PlayerPerformedAction", ("Scry", "Surveil"))
    return [ability(execute(node, build), build, builder)]


TRIGGERS.register("Scry", act_trigger("Scry"))
TRIGGERS.register("Surveil", act_trigger("Surveil"))
TRIGGERS.register("SearchedLibrary", act_trigger("SearchedLibrary"))
TRIGGERS.register("PlayerPerformedAction", player_performed_action)

"""Refusals of the scenarios where XMage's version of a card, or of a game's start, differs
from the rules."""

from __future__ import annotations

import json
from collections.abc import Sequence
from pathlib import Path
from typing import cast

from . import paths, xmage_classes
from .card_facts import Json, Unsupported

CARD_BUGS: Path = paths.REPO / "data" / "oracle-xmage-card-bugs.json"


def targets_card(after: Sequence[Json]) -> bool:
    """Whether the answers right after a cast, which `after` starts with, target a card."""
    for action in after:
        if action["action"] != "Answer":
            return False
        if action["kind"] == "Target" and "card" in cast(Json, action["pick"]):
            return True
    return False


def returns_enterer(card: str, actions: Sequence[Json], trace: Sequence[Json]) -> bool:
    """Whether a triggered ability of `card` that asked how many targets it has goes on to
    target a permanent with an enters ability."""
    asked = False
    for action, position in zip(actions, trace):
        stack = cast(list[Json], position.get("stack", []))
        of_card = bool(stack) and stack[-1]["name"] == card
        if of_card and action.get("kind") == "TargetCount":
            asked = True
        answers = [*cast(list[Json], position.get("forced", [])), action]
        if asked and any(
            a.get("kind") == "Target"
            and "card" in (pick := cast(Json, a["pick"]))
            and xmage_classes.uses(
                cast(str, pick["card"]), "EntersBattlefieldTriggeredAbility"
            )
            for a in answers
        ):
            return True
    return False


def refuse_phasing(permanents: Sequence[object]) -> None:
    """Refuses a setup with one of `permanents` that has phasing: XMage's game begins with
    an untap step, which phases out those of the player whose turn it is."""
    for entry in permanents:
        name = cast(str, entry["card"] if isinstance(entry, dict) else entry)
        if xmage_classes.uses(name, "PhasingAbility"):
            raise Unsupported(f"XMage phases {name} out before the scenario starts")


def refuse_card_bugs(
    setup: Json, actions: list[Json], random_trace: Sequence[Json] = ()
) -> None:
    """Refuses a scenario where XMage's version of a card differs from the card's text, as
    `data/oracle-xmage-card-bugs.json` lists. `counts_every_players` names a subtype whose
    permanents the card's bonus counts for every player, not only its controller.
    `sacrifices_nothing_as_it_leaves` is a leaves-the-battlefield sacrifice that XMage
    writes with its effect for "target player sacrifices" and no target.
    `needs_every_target` is a spell whose "up to one target" XMage requires, so it can't be
    cast without one. A spell with `loses_all_life_if_graveyard_nonempty` takes the player's
    entire life total when they leave cards in their graveyard. A scripted Done with cards
    still available shows when the bug applies. Named scenarios record their own divergences.
    `xmage_optional.leave_out_exile_offers` reads `exiles_without_asking`.
    `differs_once_cast` says what XMage does instead of the card's text once it is cast.
    `returns_without_enters_triggers` is a triggered exile and return after which XMage does
    not trigger the returned creature's enters ability (CR 603.6a); it refuses only random
    scenarios whose trigger returns a creature with one.
    `gives_both_doors_colors` is a Room that XMage gives both halves' colors with one door
    unlocked (CR 709.5), and `effect_ends_with_an_empty_stack` is an effect that XMage applies
    only while a spell or ability is on the stack. Those two and `differs_once_cast` refuse only
    random scenarios, which also refuse a permanent with phasing that starts on the battlefield:
    XMage's game begins with an untap step, which phases it out.
    """
    bugs = cast(dict[str, Json], json.loads(CARD_BUGS.read_text(encoding="utf-8")))
    asserted = [cast(Json, a["assertion"]) for a in actions if a["action"] == "Assert"]
    states = [
        (cast(Json, a["object"]), cast(Json, a["state"]))
        for a in asserted
        if a["assert"] == "PermanentState"
    ]
    if random_trace:
        for player in cast(list[Json], setup["players"]):
            refuse_phasing(cast(list[object], player.get("battlefield", [])))
    for card, bug in bugs.items():
        if (
            random_trace
            and (differs := bug.get("differs_once_cast"))
            and any(a["action"] == "Cast" and a.get("card") == card for a in actions)
        ):
            raise Unsupported(f"XMage's {card} {differs}")
        if bug.get("returns_without_enters_triggers") and returns_enterer(
            card, actions, random_trace
        ):
            raise Unsupported(
                f"XMage's {card} returns a creature without its enters ability triggering"
            )
        if subtype := bug.get("counts_every_players"):
            owners = {of["player"] for of, _ in states if of["name"] == card}
            if owners and any(
                of["player"] not in owners
                and subtype in cast(list[str], state["subtypes"])
                for of, state in states
            ):
                raise Unsupported(f"XMage's {card} counts another player's {subtype}s")
        if bug.get("needs_every_target") and any(
            a["action"] == "Cast" and a.get("card") == card and not targets_card(rest)
            for a, *rest in (actions[i:] for i in range(len(actions)))
        ):
            raise Unsupported(f'XMage\'s {card} requires its "up to one target"')
        if (
            bug.get("needs_trigger_target")
            and any(
                entry == card or (isinstance(entry, dict) and entry.get("card") == card)
                for player in cast(list[Json], setup["players"])
                for zone in (
                    "battlefield",
                    "hand",
                    "library",
                    "graveyard",
                    "exile",
                    "command",
                )
                for entry in cast(list[object], player.get(zone, []))
            )
            and (
                any(
                    a["action"] == "Answer"
                    and a.get("kind") == "TargetCount"
                    and cast(Json, a["pick"]).get("n") == 0
                    for a in actions
                )
                or (
                    any(
                        a["action"] == "Answer" and a.get("kind") == "Attacker"
                        for a in actions
                    )
                    and not any(
                        a["action"] == "Answer"
                        and a.get("kind") == "TargetCount"
                        and cast(int, cast(Json, a["pick"]).get("n", 0)) > 0
                        for a in actions
                    )
                )
            )
        ):
            raise Unsupported(f'XMage\'s {card} requires its "up to one target"')
        if bug.get("loses_all_life_if_graveyard_nonempty"):
            for action, p in zip(actions, random_trace):
                if (
                    action.get("kind") == "ChooseUpTo"
                    and p.get("purpose") == "choose"
                    and cast(Json, action["pick"])["pick"] == "Done"
                    and (stack := cast(list[Json], p["stack"]))
                    and stack[-1]["name"] == card
                ):
                    raise Unsupported(
                        f"XMage's {card} takes all life from a player who leaves cards in their graveyard"
                    )
        if (
            random_trace
            and bug.get("gives_both_doors_colors")
            and any(
                of["name"] == card and len(cast(list[str], state["colors"])) == 1
                for of, state in states
            )
        ):
            raise Unsupported(f"XMage gives {card} both doors' colors")
        if (
            random_trace
            and bug.get("effect_ends_with_an_empty_stack")
            and any(
                a["action"] == "Activate" and a.get("card") == card for a in actions
            )
        ):
            raise Unsupported(f"XMage ends {card}'s effect as its ability resolves")
        # A card that started in one of these zones says nothing about its leaving.
        already = {
            zone
            for player in cast(list[Json], setup["players"])
            for zone in ("Graveyard", "Exile")
            if card in cast(list[str], player.get(zone.lower(), []))
        }
        if bug.get("sacrifices_nothing_as_it_leaves") and any(
            a["assert"] == "Count"
            and a.get("card") == card
            and a["zone"] in ("Graveyard", "Exile")
            and a["zone"] not in already
            and a["count"]
            for a in asserted
        ):
            raise Unsupported(f"XMage's {card} sacrifices nothing as it leaves")
        if (
            bug.get("missing_reflexive_trigger")
            and any(
                a["action"] == "Answer"
                and a.get("kind") == "Mode"
                and cast(int, cast(Json, a.get("pick", {})).get("n", 0)) > 0
                for a in actions
            )
            and any(a.get("card") == card for a in actions)
        ):
            raise Unsupported(f"XMage's {card} omits its reflexive trigger (CR 603.12)")

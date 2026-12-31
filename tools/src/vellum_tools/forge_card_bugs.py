"""Refusals of the scenarios where Forge's version of a card differs from the rules."""

from __future__ import annotations

import json
from pathlib import Path
from typing import cast

from . import paths
from .card_facts import Json, Unsupported

CARD_BUGS: Path = paths.REPO / "data" / "oracle-forge-card-bugs.json"


def refuse_card_bugs(setup: Json, actions: list[Json], lands: set[str]) -> None:
    """Refuses a scenario that casts a card Forge gets wrong, as
    `data/oracle-forge-card-bugs.json` lists. `mode_0_targets_are_shared` is a repeatable
    first mode whose script names `Targeted` again, so each instance of it acts on every
    player the mode targets. `discovers_no_land` is a discover where Forge finds no card in a
    library of only lands, though the last land exiled is the discovered card (CR 701.57c).
    """
    bugs = cast(dict[str, Json], json.loads(CARD_BUGS.read_text(encoding="utf-8")))
    players = cast(list[Json], setup["players"])
    for i, action in enumerate(actions):
        if action["action"] != "Cast":
            continue
        name = cast(str, action.get("card", ""))
        bug = bugs.get(name, {})
        if bug.get("mode_0_targets_are_shared") and shares_targets(actions[i + 1 :]):
            raise Unsupported(
                f"Forge's {name} acts on every player its first mode targets"
            )
        if bug.get("discovers_no_land"):
            library = players[cast(int, action["player"])].get("library", [])
            if all(card in lands for card in cast(list[str], library)):
                raise Unsupported(f"Forge's {name} discovers no land")


def shares_targets(after: list[Json]) -> bool:
    """Whether the answers right after a cast, which `after` starts with, choose the first mode
    for two different players."""
    answers: list[Json] = []
    for answer in after:
        if answer["action"] != "Answer" or answer["kind"] not in ("Mode", "Target"):
            break
        answers.append(answer)
    first = sum(
        a["kind"] == "Mode" and cast(Json, a["pick"]).get("n") == 0 for a in answers
    )
    targets = [cast(Json, a["pick"]) for a in answers if a["kind"] == "Target"]
    return len({pick.get("player") for pick in targets[:first]}) > 1


def refuse_unpaid_end(trace: list[Json]) -> None:
    """A random script can stop while Vellum still asks how to pay for a spell. Forge casts and
    pays in one step, so no Forge state matches."""
    if trace and trace[-1].get("kind") == "PaymentPlan":
        raise Unsupported("the script ends before the mana is paid")

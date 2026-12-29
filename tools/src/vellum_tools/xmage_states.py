"""The characteristics of permanents and spells, as XMage assertions."""

from __future__ import annotations

from collections import defaultdict
from collections.abc import Callable, Sequence
from typing import TYPE_CHECKING, cast

from .card_facts import Json
from .xmage_java import java_string, snapshot_ref

if TYPE_CHECKING:
    from .xmage import Exporter

Player = Callable[[object], str]
# A permanent as a snapshot refers to it: its controller, its name (None when it is face
# down) and its index among that player's permanents of that name.
Ref = tuple[int, str | None, int]


def state_assertion(exporter: Exporter, assertion: Json) -> str | None:
    """The code that checks `assertion`, or None where the code of an assertion before it did.

    Vellum numbers a player's permanents of one name in the order they entered. XMage's order
    can differ, because it creates the different tokens of one effect in the order of a hash
    map: Wurmcoil Larva's lifelink Wurm sometimes comes before its deathtouch Wurm. So one
    call checks all the permanents that share a name, and those attached to them, and passes
    where they can be paired with XMage's permanents one to one."""
    run, here = _assertion_run(exporter)
    joint = joint_states(run)
    if not any(a is assertion for a in joint):
        return permanent_assertion(assertion, exporter.player)
    if any(a["assert"] == "PermanentState" and a in joint for a in run[:here]):
        return None
    return joint_assertion(joint, exporter.player)


def _assertion_run(exporter: Exporter) -> tuple[list[Json], int]:
    """The assertions made at the exporter's position, with nothing done between them, and
    which of them it is at."""
    actions = exporter.actions
    first = last = exporter.index
    while first and actions[first - 1]["action"] == "Assert":
        first -= 1
    while last < len(actions) and actions[last]["action"] == "Assert":
        last += 1
    run = [cast(Json, a["assertion"]) for a in actions[first:last]]
    return run, exporter.index - first


def _ref(ref: Json) -> Ref:
    return (
        cast(int, ref["player"]),
        cast("str | None", ref["name"]),
        cast(int, ref["index"]),
    )


def joint_states(run: Sequence[Json]) -> list[Json]:
    """The state assertions of `run` that must be checked together: those of every permanent
    of a name that a player controls several of, and of the permanents attached to one. A
    scenario that asserts only some of the indices means those exact permanents."""
    states = [a for a in run if a["assert"] == "PermanentState"]
    indices: dict[tuple[int, str | None], list[int]] = defaultdict(list)
    for a in states:
        player, name, index = _ref(cast(Json, a["object"]))
        indices[player, name].append(index)
    shared: set[tuple[int, str | None]] = {
        key
        for key, found in indices.items()
        if len(found) > 1 and sorted(found) == list(range(len(found)))
    }

    def is_shared(ref: Json | None) -> bool:
        return ref is not None and _ref(ref)[:2] in shared

    return [
        a
        for a in states
        if is_shared(cast(Json, a["object"]))
        or is_shared(cast("Json | None", cast(Json, a["state"])["attached_to"]))
    ]


def joint_assertion(joint: Sequence[Json], player: Player) -> str:
    """One check of all the states in `joint`. An attachment names its host by the host's
    place in the call, or by a lookup when the host is not in it."""
    places = {_ref(cast(Json, a["object"])): i for i, a in enumerate(joint)}
    expected: list[str] = []
    for a in joint:
        ref, state = cast(Json, a["object"]), cast(Json, a["state"])
        attachment = cast("Json | None", state["attached_to"])
        place = places.get(_ref(attachment), -1) if attachment else -1
        host = "null" if place >= 0 else _host(state, player)
        name = ref["name"]
        quoted = "null" if name is None else java_string(cast(str, name))
        expected.append(
            f"new ExpectedPermanent({player(ref['player'])}, {quoted}, {ref['index']}, "
            f"{place}, {_permanent_arguments(state, host)})"
        )
    return f"assertPermanentStates({', '.join(expected)})"


def permanent_assertion(a: Json, player: Player) -> str:
    """The check of the one permanent that `a` names, looked up by its index."""
    obj = snapshot_ref(cast(Json, a["object"]), player)
    state = cast(Json, a["state"])
    return (
        f"assertPermanentState((mage.game.permanent.Permanent) {obj}, "
        f"{_permanent_arguments(state, _host(state, player))})"
    )


def _host(state: Json, player: Player) -> str:
    """The ID of what the permanent is attached to."""
    attachment = state["attached_to"]
    enchanted_player = state.get("enchanted_player")
    if attachment:
        return f"{snapshot_ref(cast(Json, attachment), player)}.getId()"
    if enchanted_player is not None:
        return f"{player(enchanted_player)}.getId()"
    return "null"


def spell_assertion(a: Json) -> str:
    """The characteristics of the spell at `depth`, counting from the top."""
    state = cast(Json, a["state"])
    characteristics, all_creature_types, power_toughness = _state_arguments(state)
    return (
        f"assertSpellState({a['depth']}, {characteristics}, {all_creature_types}, "
        f"{state['mana_value']}, {power_toughness})"
    )


def _permanent_arguments(state: Json, host: str) -> str:
    characteristics, all_creature_types, power_toughness = _state_arguments(state)
    keywords = java_string("|".join(cast(list[str], state["keywords"])))
    extra = ", true" if state.get("all_nonbasic_land_types") else ""
    return (
        f"{characteristics}, {keywords}, {all_creature_types}, "
        f"{state['damage']}, {host}, {power_toughness}{extra}"
    )


def _state_arguments(state: Json) -> tuple[str, str, str]:
    """The arguments for colors, types and subtypes, the all-types flag, and power/toughness."""
    characteristics = ", ".join(
        java_string("|".join(cast(list[str], state[field])))
        for field in ("colors", "types", "subtypes")
    )
    all_creature_types = str(state["all_creature_types"]).lower()
    pt = state["pt"]
    power_toughness = ", ".join(map(str, cast(list[int], pt))) if pt else "null, null"
    return characteristics, all_creature_types, power_toughness

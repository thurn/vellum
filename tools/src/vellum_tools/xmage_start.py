"""The XMage test lines that set the setup's day or night, each player's speed and, after a
step trigger, each player's life as the start step begins (`xmage_java.at_start`)."""

from __future__ import annotations

import re
from collections.abc import Callable, Mapping
from typing import cast

from .card_facts import Cards, Unsupported
from .xmage_java import ORDER, STEPS, Json


def refuse_day_made_by_setup(setup: Json, oracle: Mapping[str, str]) -> None:
    """Refuses a setup that is neither day nor night with a permanent on the battlefield that
    makes it day or night as it enters ("If it's neither day nor night, it becomes day as this
    creature enters"). XMage's `addCard` enters the permanent for real, so it is day when the
    scenario starts, and XMage has no way to make it neither again. Vellum and Forge place the
    permanent without entering it, and leave it neither (CR 732.2 makes it day or night only
    once a permanent enters or has daybound or nightbound).
    """
    if setup.get("day_night") is not None:
        return
    for each in cast(list[Json], setup["players"]):
        for permanent in cast(list[Json], each["battlefield"]):
            name = cast(str, permanent["card"])
            if re.search(
                r"neither day nor night, it becomes (day|night) as",
                oracle.get(name, ""),
            ):
                raise Unsupported(
                    f"{name} starts on the battlefield, which makes it day in XMage"
                )


def day_night_setup(setup: Json, first_turn: int) -> list[str]:
    """The line that gives XMage the setup's day or night, if it has one. XMage plays the turns
    before the start, which may change day and night, so it is set as the start step begins.
    """
    day_night = setup.get("day_night")
    if day_night is None:
        return []
    turn = cast(int, setup["turn"]) - first_turn + 1
    daytime = "true" if day_night == "day" else "false"
    return [
        f'runCode("make it {day_night}", {turn}, PhaseStep.{STEPS[cast(str, setup["step"])]}, '
        f"playerA, (info, player, game) -> game.setDaytime({daytime}));"
    ]


def speed_setup(
    setup: Json, first_turn: int, player: Callable[[int], str]
) -> list[str]:
    """The lines that give each player of the setup their speed, if one has any. XMage has no
    way to set a speed: a player's first speed is 1 (`initSpeed`) and each increase adds one.
    XMage plays the turns before the start, in which a start your engines! permanent may
    already have given its controller speed 1, so it is set as the start step begins.
    """
    lines = []
    turn = cast(int, setup["turn"]) - first_turn + 1
    step = STEPS[cast(str, setup["step"])]
    for seat, each in enumerate(cast(list[Json], setup["players"])):
        speed = cast(int, each.get("speed", 0))
        if speed == 0:
            continue
        who = player(seat)
        lines.append(
            f'runCode("{who} has speed {speed}", {turn}, PhaseStep.{step}, playerA, '
            f"(info, player, game) -> {{ mage.players.Player p = game.getPlayer({who}.getId()); "
            f"p.initSpeed(game); while (p.getSpeed() < {speed}) {{ p.increaseSpeed(game); }} }});"
        )
    return lines


def turns_setup(
    setup: Json, first_turn: int, player: Callable[[int], str], cards: Cards
) -> list[str]:
    """The lines that give each player the number of turns they have begun by the setup's turn,
    when a card of the setup can't be cast in its player's first turns. XMage's game begins with
    the setup's turn, so it would count that turn as each player's first. A setup's turns
    alternate in turn order, and the active player began the last of them.
    """
    seats = cast(list[Json], setup["players"])
    if not any(
        # A card the scenario only names has no facts.
        name in cards.faces
        and "turns of the game" in (cards.cast_condition(name, 0) or "")
        for seat in seats
        for zone in ("hand", "graveyard", "exile", "library")
        for name in cast(list[str], seat.get(zone, []))
    ):
        return []
    turn = cast(int, setup["turn"])
    active = cast(int, setup["active"])
    step = STEPS[cast(str, setup["step"])]
    lines = []
    for seat in range(len(seats)):
        since = (active - seat) % len(seats)
        begun = max(0, -((since - turn) // len(seats)))
        lines.append(
            f'runCode("{player(seat)} has begun {begun} turns", {turn - first_turn + 1}, '
            f"PhaseStep.{step}, playerA, "
            f"(info, player, game) -> setTurnsBegun(game.getPlayer({player(seat)}.getId()), {begun}));"
        )
    return lines


# The trigger events of a step, as the card facts name them.
STEP_TRIGGERS = ("Step", "FirstStep", "MainPhase")


def life_setup(
    setup: Json, first_turn: int, player: Callable[[int], str], cards: Cards
) -> list[str]:
    """The lines that give each player the setup's life again as the start step begins, when a
    permanent of the setup has a step trigger. XMage plays the start turn from its untap step,
    where Vellum's setup starts at its step with the earlier ones done, so a trigger such as
    Copper Tablet's "At the beginning of each player's upkeep, this artifact deals 1 damage to
    that player" would deal damage that Vellum's scenario never saw. A trigger of the start
    step itself is put on the stack before this runs, and resolves after it.

    XMage's duel skips the draw step of its first turn (CR 103.8a), so a setup that starts at
    the draw step gets its life back in the precombat main phase instead: a command queued for
    a step that never happens stays unrun, and XMage fails the test with "must have 0 actions".
    """
    start = cast(str, setup["step"])
    if ORDER.index(start) <= ORDER.index("Upkeep"):
        return []
    if not any(
        a["kind"] == "Triggered" and a.get("trigger") in STEP_TRIGGERS
        # Only a trigger of an earlier step fires in XMage's turns before the start: Dress
        # Down's sacrifice at the end step comes after a Draw start, so no damage precedes it.
        and ORDER.index(cast(str, a.get("trigger_step", "Untap"))) < ORDER.index(start)
        for seat in cast(list[Json], setup["players"])
        for p in cast(list[Json], seat.get("battlefield", []))
        # Only the face that is up: a back face's abilities, such as Reflection of Kiki-Jiki's
        # sacrifice at the next end step on Fable of the Mirror-Breaker, do not trigger.
        for a in cards.abilities(cast(str, p["card"]), cast(int, p.get("face", 0)))
    ):
        return []
    turn = cast(int, setup["turn"]) - first_turn + 1
    step = "PrecombatMain" if start == "Draw" else start
    return [
        f'runCode("{player(seat)} has {each["life"]} life", {turn}, PhaseStep.{STEPS[step]}, '
        f"playerA, (info, player, game) -> game.getPlayer({player(seat)}.getId())"
        f".setLife({each['life']}, game, null));"
        for seat, each in enumerate(cast(list[Json], setup["players"]))
    ]


def decline_start_triggers(
    setup: Json, first_turn: int, player: Callable[[int], str], cards: Cards
) -> list[str]:
    """The lines that decline each "you may" of a trigger of the start step. XMage plays the
    start turn from its untap step with the setup's permanents already in play, so Shriek,
    Treblemaker's "At the beginning of your first main phase, you may discard a card" triggers
    as the start step begins and asks its controller, where Vellum's setup starts with the
    step's triggers already done. Each answer is optional, because XMage does not ask about a
    cost the player cannot pay."""
    start = cast(str, setup["step"])
    turn = cast(int, setup["turn"]) - first_turn + 1
    return [
        f'setOptionalChoice({player(seat)}, {turn}, PhaseStep.{STEPS[start]}, "No");'
        for seat, each in enumerate(cast(list[Json], setup["players"]))
        for p in cast(list[Json], each.get("battlefield", []))
        for a in cards.abilities(cast(str, p["card"]), cast(int, p.get("face", 0)))
        if a["kind"] == "Triggered"
        and a.get("trigger") == "Step"
        and a.get("trigger_step") == start
        and any(i.get("may") for i in cast(list[Json], a.get("instructions", []))[:1])
    ]


def pays_at_upkeep(oracle: str) -> bool:
    """Whether a permanent's own upkeep trigger sacrifices or taps it unless its controller
    pays or gives something up, as Phantasmal Forces' does. XMage plays the upkeep that Vellum's
    setup has passed, where nothing scripted answers it, so the permanent would be lost.
    """
    return bool(
        re.search(
            r"^At the beginning of your upkeep, (?:sacrifice this [^\n]*unless you pay"
            r"|you may sacrifice [^\n]*If you don't, tap this)",
            oracle,
            re.M,
        )
    )


def declined_transforms(
    setup: Json, player: Callable[[int], str], cards: Cards
) -> list[str]:
    """A no for each permanent of the setup that asks at each upkeep whether to transform it, as
    Aang, Master of Elements does. XMage plays the start turn from its untap step, so it asks
    this at the upkeep that Vellum's setup has passed, and a no leaves the permanent as the
    setup has it. Transforming itself is always possible, so XMage always asks.
    """
    if ORDER.index(cast(str, setup["step"])) <= ORDER.index("Upkeep"):
        return []
    return [
        f"setChoice({player(seat)}, false);"
        for seat, each in enumerate(cast(list[Json], setup["players"]))
        for permanent in cast(list[Json], each.get("battlefield", []))
        if asks_to_transform_at_each_upkeep(permanent, cards)
    ]


def asks_to_transform_at_each_upkeep(permanent: Json, cards: Cards) -> bool:
    """Whether the face of `permanent` that is up says "At the beginning of each upkeep, you may
    transform" itself."""
    card, face = cast(str, permanent["card"]), cast(int, permanent.get("face", 0))
    # Each face has its own Oracle text, by the face's name.
    names = [cast(str, f["name"]) for f in cards.faces.get(card, [])[face : face + 1]]
    return bool(
        re.search(
            r"^At the beginning of each upkeep, you may transform ",
            cards.oracle.get(names[0] if names else card, ""),
            re.M,
        )
    ) and any(
        a.get("trigger_step") == "Upkeep"
        and any(
            i["kind"] == "Transform" and i.get("may")
            for i in cast(list[Json], a.get("instructions", []))
        )
        for a in cards.abilities(card, face)
    )

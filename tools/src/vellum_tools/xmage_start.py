"""The XMage test lines that set the setup's day or night, each player's speed and, after a
step trigger, each player's life as the start step begins (`xmage_java.at_start`)."""

from __future__ import annotations

import re
from collections.abc import Callable, Iterable, Mapping
from functools import cache
from typing import cast

from .card_facts import Cards, Unsupported
from .mana_symbols import SYMBOLS
from .xmage_commander import OPPONENT_CHOOSES_TYPE
from .xmage_java import (
    ANOTHER_CARD,
    COUNTERS,
    ORDER,
    STEPS,
    Json,
    entering_counters,
    java_string,
)

CHOSEN_CARD_TYPE = r"(?:artifact|battle|creature|enchantment|instant|kindred|land|planeswalker|sorcery)"


def refuse_supplements(setup: Json) -> None:
    """Refuses an Attraction deck or sticker sheets, which XMage has no setup for."""
    for player in cast(list[Json], setup["players"]):
        if player.get("supplement") or player.get("visits") is not None:
            raise Unsupported("an Attraction deck or sticker sheets, which XMage lacks")


def refuse_marked_colors(setup: Json) -> None:
    """Refuses a setup with a card whose player marked colors on it as they built their deck
    (CR 207.5): XMage has no class for the one such card, Cryptic Spires, nor any way to mark a
    card of a deck."""
    for player in cast(list[Json], setup["players"]):
        if player.get("deck_colors"):
            raise Unsupported("marked colors on a card, which XMage has no way to set")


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
            if "enters, turn all other nontoken creatures face down" in oracle.get(
                name, ""
            ):
                raise Unsupported(
                    f"{name} starts on the battlefield, which turns other creatures face down in XMage"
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


def reveal_skip(oracle: str, who: str) -> list[str]:
    """The line that declines XMage's question of which Soldier card to reveal as a permanent
    with the Oracle text `oracle` enters. XMage asks it even when the hand holds none, and
    Vellum asks nothing then.
    """
    if "you may reveal a Soldier card from your hand" not in oracle:
        return []
    return [f"addTarget({who}, TestPlayer.TARGET_SKIP);"]


def setup_choice(oracle: str, skipped: str, costs: Iterable[str] = ()) -> str:
    """The answer to a setup permanent's choice as it enters, which is `skipped` unless it taps
    for the chosen color: XMage finds no payable mana at all beside such a land with none.
    Vellum's setup chooses no color, so where the permanent changes objects of the chosen color
    too, as Heraldic Banner's "Creatures you control of the chosen color get +1/+0", the answer
    is a color that none of the mana costs `costs` has, if there is one.
    """
    if "Add one mana of the chosen color" not in oracle:
        return skipped
    if "of the chosen color " not in oracle:
        return "White"
    used = "".join(costs)
    unused = (c for c, s in SYMBOLS.items() if s[1] not in used and c != "Colorless")
    return next(unused, "White")


def entry_choices(
    cards: Cards, name: str, who: str, costs: Iterable[str] = ()
) -> list[str]:
    """Answers XMage asks when it places a permanent from the starting position. `costs` are the
    mana costs of the scenario's cards."""
    cards.refuse_unmade_player_choice(name)
    quoted = java_string(name)
    oracle = cards.oracle.get(name, "")
    lines: list[str] = []
    looks_at_hand = "enters, look at an opponent's hand" in oracle
    choose_type_after_look = (
        looks_at_hand and "then choose a card type other than creature" in oracle
    )
    if looks_at_hand:
        opponent = "PlayerB" if who == "playerA" else "PlayerA"
        lines.append(f"setChoice({who}, {java_string(opponent)});")
        if not choose_type_after_look:
            lines.append(f"setChoice({who}, true);")
    if choose_type_after_look:
        # XMage's card-type chooser asks no confirmation. Land is a neutral choice
        # for a setup permanent that would otherwise tax spells of its chosen type.
        lines.append(f'setChoice({who}, "Land");')
    elif cards.chooses_as_it_enters(
        name, "card name", "nonland card name", "noncreature, nonland card name"
    ):
        lines.append(f"setChoice({who}, {java_string(ANOTHER_CARD)});")
    elif "cast a creature spell of the chosen type" in oracle:
        # Vellum's setup chooses no type, which pays as a type no card names does: changelings.
        lines.append(f'setChoice({who}, "Kithkin");')  # As `creature_type` does.
    elif re.search(
        rf"enters, choose (?:{CHOSEN_CARD_TYPE}, )*{CHOSEN_CARD_TYPE},? or {CHOSEN_CARD_TYPE}\.",
        oracle,
    ):
        # A printed list of card types has no "choose a card type" clause to match.
        lines.append(f'setChoice({who}, "[choice_skip]");')
    elif re.search(r"enters, choose (?:[A-Z][a-z]+, ){2,}or [A-Z][a-z]+\.", oracle):
        # A printed list of creature types, as "choose Elf, Faerie, or Giant" says. Vellum's setup
        # chooses none of them.
        lines.append(f'setChoice({who}, "[choice_skip]");')
    elif OPPONENT_CHOOSES_TYPE in oracle:
        # Vellum's setup chooses no type, so no creature is of it. They name Homarid, which no
        # creature of a scenario is, to match.
        opponent = "playerB" if who == "playerA" else "playerA"
        lines.append(f"addTarget({who}, {opponent});")
        lines.append(f'setChoice({opponent}, "Homarid");')
    elif choice := cards.skipped_enter_choice(name):
        answer = setup_choice(oracle, choice, costs)
        lines.append(f"setChoice({who}, {java_string(answer)});")
    elif mode := cards.mode_chosen_as_it_enters(name):
        # XMage asks for one of the two modes; Vellum's setup chooses neither, so the test
        # player forgets the answer before any mode can do something.
        lines.append(f"setChoice({who}, {java_string(mode)});")
        lines.append(f"clearModeAtStart({who}, {quoted});")
    elif cards.enters_as_copy(name):
        lines.append(f"setChoice({who}, false);")
    elif re.search(r"(?m)^Tribute \d+\b", oracle):
        opponent = "playerB" if who == "playerA" else "playerA"
        lines.append(f"setChoice({opponent}, false);")
    elif re.search(r"(?m)^Unleash\b", oracle):
        lines.append(f"setChoice({who}, false);")
    return lines


def taps_others(cards: Cards) -> bool:
    """Whether a card of the scenario makes other permanents enter tapped."""
    return any(
        "enter tapped" in p for name in cards.faces for p in cards.paragraphs(name)
    )


def counts_on_entering(cards: Cards, name: str) -> bool:
    """Whether XMage's `addCard` may give the permanent `name` +1/+1 counters that depend on
    what else is in play, which Vellum's setup does not give it: its own "enters with a +1/+1
    counter on it for each ..." (Luxknight Breacher), or another card's "creatures you control
    enter with an additional +1/+1 counter" (Grumgully, the Generous)."""
    if re.search(
        r"enters with [^.]*\+1/\+1 counters? on it for each", cards.oracle.get(name, "")
    ):
        return True
    return any(map(_gives_entering_counters, cards.oracle.values()))


@cache
def _gives_entering_counters(oracle: str) -> bool:
    """Whether a card with the text `oracle` makes permanents enter with additional counters.
    Kept for each text, because every permanent of every scenario asks it of the same few
    cards."""
    return (
        re.search(r"enters? with (?:an|\w+) additional \+1/\+1 counters?", oracle)
        is not None
    )


@cache
def _own_entering_counter(oracle: str) -> str | None:
    """XMage's name for the first kind of counter that a permanent with the text `oracle`
    enters with, or None. It tries every kind of counter, which took over half the time of
    exporting a scenario for XMage before the answer was kept for each text."""
    return next(
        (
            counter
            for kind, counter in COUNTERS.items()
            if entering_counters(oracle, kind)
        ),
        None,
    )


def starting_counters(
    cards: Cards, name: str, counters: Json | None
) -> tuple[str, int] | None:
    """The fixture's counter total when XMage would otherwise start with different counters."""
    if counters is not None:
        kind = cast(str, counters["kind"])
        if kind not in COUNTERS:
            raise Unsupported(f"starting {kind} counters on a permanent")
        return COUNTERS[kind], cast(int, counters["count"])
    counter = _own_entering_counter(cards.oracle.get(name, ""))
    return None if counter is None else (counter, 0)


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
        f".initLife({each['life']}));"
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


def linked_exile(
    who: str,
    source: str,
    linked: list[str],
    cards: Cards,
    card_name: str = "",
) -> list[str]:
    """Seed XMage's linked exile zone and the permanent's record of imprinted cards."""
    from . import xmage_classes

    aliases = [f"{source}_exiled_{index}" for index in range(len(linked))]
    joined = ", ".join(map(java_string, aliases))
    zone_offset = 0
    main_card = False
    if card_name and any(
        xmage_classes.uses(card_name, counted)
        for counted in (
            "permanent.getMainCard().getZoneChangeCounter(game) - 1",
            # Dinosaur Headdress and Wretched Bonemass.
            "getZoneChangeCounter(equipment.getMainCard().getId()) - 1",
            "permanent.getMainCard().getId(), permanent.getZoneChangeCounter(game) - 1",
        )
    ):
        zone_offset = -1
        main_card = True
    elif card_name and any(
        xmage_classes.uses(card_name, counted)
        for counted in (
            "CardUtil.getExileZoneId(game, source, -2)",
            # Cosmium Catalyst.
            "getZoneChangeCounter(source.getSourceId()) - 2",
        )
    ):
        zone_offset = -2
    save_state = bool(
        card_name
        and xmage_classes.uses(
            card_name,
            "game.getState().setValue(source.getSourceId().toString(), exileId)",
        )
    )
    if zone_offset or main_card or save_state:
        call = (
            f"linkExileAtStartWith({who}, {java_string(source)}, {zone_offset}, "
            f"{'true' if main_card else 'false'}, {'true' if save_state else 'false'}, "
            f"{joined});"
        )
    else:
        call = f"linkExileAtStart({who}, {java_string(source)}, {joined});"
    return [
        *(
            f"addCard(Zone.EXILED, {who}, {java_string(f'{cards.printed_name(name)}@{alias}')});"
            for name, alias in zip(linked, aliases, strict=True)
        ),
        call,
    ]

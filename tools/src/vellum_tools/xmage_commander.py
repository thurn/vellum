"""XMage's side of N-seat and Commander scenarios (docs/engine-architecture.md, section 17.2).

A scenario of 2 to 6 seats is played as XMage's `CommanderFreeForAll` game type when its format is
`Commander`, and as a free-for-all otherwise. XMage names its players `playerA` to `playerF`, and
the setup's active seat is `playerA` because XMage's turn 1 is the setup's turn. The seats after
it keep their turn order, which XMage plays from `playerA` back through the last player
it created (`player_name`).

`VellumScenarioTest` reads the number of seats and the format from the `@Seats` annotation on a
generated test method (`seats_annotation`)."""

from __future__ import annotations

from collections.abc import Callable
from typing import TYPE_CHECKING, cast

from . import xmage_classes, xmage_java
from .card_facts import Json, Unsupported

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position

PLAYERS = ("playerA", "playerB", "playerC", "playerD", "playerE", "playerF")
# The life total each player starts a Commander game with (CR 903.7), which XMage's
# `CommanderFreeForAll` also starts them at.
COMMANDER_LIFE = 40
STANDARD_LIFE = 20
# The purpose of the question whether to put a commander into the command zone from a graveyard
# or exile (CR 903.9a), which XMage asks as a yes/no question when the commander would move.
COMMAND_ZONE = "command-zone"


def seat_count(setup: Json) -> int:
    return max(2, len(cast(list[Json], setup.get("players", []))))


def is_commander(setup: Json) -> bool:
    return setup.get("format") == "Commander"


def player_name(seat: int, active: int, seats: int) -> str:
    """The XMage player of `seat`: the active seat is `playerA`, and the others follow in turn
    order. XMage plays its players in the order A, then the last one it created, and so on back
    to B ("Player order: A -> D -> C -> B" in its own multiplayer test bases), so the seat that
    plays after the active one is the last player, not `playerB`."""
    return PLAYERS[(active - seat) % seats]


def opponent(setup: Json, player: Callable[[object], str], seat: int) -> str:
    """The XMage player of `seat`'s one opponent: only a two-player game has one."""
    if seat_count(setup) != 2:
        raise Unsupported("a decision about the opponent among more than two players")
    return player(1 - seat)


def names(setup: Json) -> list[str]:
    """Every XMage player of the scenario, in turn order starting at the active seat."""
    return list(PLAYERS[: seat_count(setup)])


def start_life(setup: Json) -> int:
    return COMMANDER_LIFE if is_commander(setup) else STANDARD_LIFE


def seats_annotation(setup: Json) -> str | None:
    """The annotation `VellumScenarioTest` reads to build the game: None for the two-player
    game it builds without one."""
    seats = seat_count(setup)
    commander = is_commander(setup)
    if seats == 2 and not commander:
        return None
    return f"@Seats(value = {seats}, commander = {str(commander).lower()})"


def first_draw_lines(setup: Json) -> list[str]:
    """The command that skips the active player's draw in XMage's first turn, where XMage must
    skip it. A `@Seats` game is a free-for-all to XMage, `CommanderFreeForAll` included, which
    draws on the first turn (CR 103.8c: "In all other multiplayer games, no player skips the draw
    step of their first turn"). The draw must be skipped when a Vellum setup starts after the draw
    step, and on turn 1 of a two-player game, whichever step it starts in (CR 103.8a: "In a
    two-player game, the player who plays first skips the draw step"). XMage's duel, the game
    without `@Seats`, skips that draw itself."""
    if seats_annotation(setup) is None:
        return []
    first_of_two = seat_count(setup) == 2 and setup["turn"] == 1
    if setup["step"] in ("Untap", "Upkeep", "Draw") and not first_of_two:
        return []
    return [
        'runCode("skip the setup turn\'s draw", 1, PhaseStep.UPKEEP, playerA, '
        "(info, player, game) -> game.getState().getTurnMods().add("
        "new mage.game.turn.TurnMod(player.getId()).withSkipStep(PhaseStep.DRAW)));"
    ]


def setup_lines(
    setup: Json, who: Callable[[int], str], quote: Callable[[str], str]
) -> list[str]:
    """The commands that place each player's command zone and Commander facts. XMage's test API
    can put a commander in the command zone, and nothing else: a commander that starts in
    another zone, a commander's tax and the damage a player has taken from one have no setup
    command, so those scenarios are unsupported (data/oracle-exporter-gaps.json)."""
    if not is_commander(setup):
        return []
    lines: list[str] = []
    for seat, p in enumerate(cast(list[Json], setup["players"])):
        command = cast(list[str], p.get("command", []))
        for commander in cast(list[str], p.get("commanders", [])):
            if commander not in command:
                raise Unsupported(
                    f"a commander that starts outside the command zone ({commander})"
                )
        if p.get("commander_casts"):
            raise Unsupported("a commander that has already been cast")
        if p.get("commander_damage"):
            raise Unsupported("a player who starts with commander damage")
        lines += [
            f"addCard(Zone.COMMAND, {who(seat)}, {quote(card)});" for card in command
        ]
        if color := cast(str, p.get("commander_color", "")):
            lines.append(commander_color_line(who(seat), color))
    return lines


def commander_color_line(who: str, color: str) -> str:
    """The command that makes the commander of `who` that asks for a color `color` (CR 903.4b).
    XMage chooses it as the game starts (`GameCommanderImpl.handlePipers`), before its test API
    adds the commanders, and records it as this does, on the color of the card."""
    return (
        f'runCode("choose the color of a commander", 1, PhaseStep.UPKEEP, playerA, '
        f"(info, player, game) -> game.getCommandersIds({who}, "
        "mage.constants.CommanderCardType.ANY, false).stream().map(game::getCard)"
        ".filter(mage.abilities.common.CommanderChooseColorAbility::checkCard)"
        f".forEach(card -> card.getColor(game).addColor(mage.ObjectColor.{color.upper()})));"
    )


def command_zone_answer(who: str, pick: Json) -> str:
    """The answer to the question of a commander in a graveyard or exile: XMage asks the owner
    "Move commander to command zone instead?" as a yes/no choice (CR 903.9a)."""
    what = pick["pick"]
    if what not in ("Yes", "No"):
        raise Unsupported(f"answering the command zone question with {what}")
    return f"setChoice({who}, {'true' if what == 'Yes' else 'false'});"


def attack_target(
    action: Json,
    player: Callable[[object], str],
    quote: Callable[[str], str],
    object_name: Callable[[str], str],
    seats: int,
) -> str:
    """The defender XMage's `TargetDefender` question is answered with, for Vellum's answer to
    an attack target question: the named player, the named permanent, or in a two-player game
    the defending player, the only opponent."""
    pick = cast(Json, action["pick"])
    what = pick["pick"]
    if what == "Player":
        return player(pick["player"])
    if what == "Card":
        return quote(object_name(cast(str, pick["card"])))
    if what == "DefendingPlayer" and seats == 2:
        return player(1 - cast(int, action["player"]))
    raise Unsupported(f"an attack target answered with {what} among {seats} players")


def commander_assertion(
    a: Json, player: Callable[[object], str], quote: Callable[[str], str]
) -> str | None:
    """The XMage assertion of a Commander fact of the final state, or None for another one:
    how many cards a player's command zone holds, the damage a player took from a seat's
    commander, and whether the player has left the game (CR 800.4)."""
    what = cast(str, a["assert"])
    if what == "Count" and a["zone"] == "Command":
        card = cast("str | None", a.get("card"))
        name = "null" if card is None else quote(card)
        return f"assertCommandCount({player(a['player'])}, {name}, {a['count']})"
    if what == "CommanderDamage":
        victim, owner = player(a["victim"]), player(a["commander"])
        return f"assertCommanderDamage({victim}, {owner}, {a['damage']})"
    if what == "Left":
        return f"assertLeftGame({player(a['player'])}, {str(a['left']).lower()})"
    return None


def queue_looked_at_opponent(exporter: Exporter, who: str, source: str | None) -> None:
    """Name the opponent whose hand a permanent looks at as it enters.

    XMage has the player choose that opponent, even when there is only one, before it asks for
    the card type or card name.
    """
    from .xmage_java import java_string  # It imports this module, so import it here.

    text = exporter.cards.oracle.get(source or "", "")
    if "enters, look at an opponent's hand" in text:
        opponent = "PlayerB" if who == "playerA" else "PlayerA"
        exporter.emit(f"setChoice({who}, {xmage_java.java_string(opponent)});")


OPPONENT_CHOOSES_TYPE = "enters, an opponent chooses a creature type"


def queue_opponent_who_chooses(
    exporter: Exporter, chooser: str, source: str | None
) -> None:
    """Name the opponent who chooses a creature type as a permanent enters (Callous Oppressor).

    XMage has the permanent's controller target that opponent, even when there is only one.
    """
    if OPPONENT_CHOOSES_TYPE in exporter.cards.oracle.get(source or "", ""):
        controller = "playerB" if chooser == "playerA" else "playerA"
        exporter.emit(f"addTarget({controller}, {chooser});")


def opponent_chooses_target(source: str | None) -> bool:
    """Whether XMage's class for `source` has a target "of an opponent's choice"."""
    return source is not None and xmage_classes.uses(
        source, "new TargetOpponentsChoicePermanent("
    )


def queue_opponent_who_targets(
    exporter: Exporter, chooser: str, p: Position, source: str | None
) -> None:
    """Names the opponent about to choose a target of a spell or ability (Diaochan, Artful Beauty).

    XMage has the controller target that opponent (`TargetOpponentsChoicePermanent`), even when
    there is only one. Where several could be, Vellum asks the controller, whose answer is
    queued as `choose-player` and is the last line here.
    """
    if not p.stack or not opponent_chooses_target(source):
        return
    controller = exporter.player(p.stack[-1]["controller"])
    line = f"addTarget({controller}, {chooser});"
    if controller != chooser and exporter.lines[-1:] != [line]:
        exporter.emit(line)

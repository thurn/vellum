"""Phase's `TriggeringPlayer` target: "that player" of a step, draw or attack trigger.

Phase writes "that player" as `target: {"type": "TriggeringPlayer"}` whatever the player is:
the player whose step begins ("At the beginning of each player's upkeep, this artifact deals
1 damage to that player"), the player who drew, the attacking player, the controller of the
object that died or entered, but also a player an earlier sentence targeted ("target opponent
reveals their hand ... That player discards that card") or the player of a "for each player".
A target reader is not told the trigger's mode, so this one reads the trigger's Oracle text
(`Build.description`) and accepts only the openings below, followed by a sentence that names
no other player. Everything else is rejected, because a draft that renders "that player"
correctly but means another player is a failure no check catches.

- A step (Phase's `Phase` mode): `Players::ThatPlayer`, the active player. Vellum's step,
  first-step and main-phase triggers name the active player.
- A draw (`Drawn`): `Players::ThatPlayer`, the player who drew, once for each card.
- A player attacking (`Attacks` or `YouAttack` with a player as the subject):
  `Players::ThatPlayer`, the attacking player.
- A source dealing damage to a player (`DamageDone` with a player recipient): "that player" is
  the player dealt the damage, `Players::ThatPlayer` (`DealtTo::Player` says the trigger's
  player is "the player dealt the damage").
- An object an opponent controls dying, entering or being sacrificed (`ChangesZone`,
  `Sacrificed`): `Players::ControllerOf(Objects::TriggeredOn)`.
- A creature attacking (`Attacks` of a creature): rejected as
  `target:TriggeringPlayer@Attacks`. Vellum's `Attacks` trigger records the defending player,
  and no Oracle text calls that player "that player" with a fixed meaning.
"""

from __future__ import annotations

import re

from ..build import Build, Target
from ..node import Node, Unsupported
from ..registry import TARGETS
from ..target_counts import TargetCounts

THAT_PLAYER: Target = Target(players="that_player()")
CONTROLLER: Target = Target(players="Players::ControllerOf(that_card())")

# The trigger's opening, up to the comma before its effect.
STEP: re.Pattern[str] = re.compile(
    r"At the beginning of (?:"
    r"(?:each player's|each opponent's|each other player's|the chosen player's"
    r"|enchanted player's) (?:first )?(?:upkeep|draw step|end step)"
    r"|each (?:upkeep|end step)"
    r"|the (?:upkeep|draw step|end step) of enchanted"
    r" (?:creature|permanent|artifact|enchantment|land)'s controller"
    r"), "
)
DRAW: re.Pattern[str] = re.compile(
    r"Whenever (?:a player|an opponent) draws"
    r" (?:a card|their (?:first|second|third) card each turn), "
)
PLAYER_ATTACKS: re.Pattern[str] = re.compile(
    r"Whenever (?:a player|an opponent|another player) attacks"
    r"(?: you| you or a planeswalker you control)?(?: while you're the monarch)?, "
)
DAMAGE_TO_PLAYER: re.Pattern[str] = re.compile(
    r"Whenever [^,]*? deals (?:combat |noncombat )?damage to (?:a player|an opponent), "
)
CREATURE_ATTACKS: re.Pattern[str] = re.compile(
    r"Whenever (?:a|another|this|[A-Z][^,]*?)\b.*\battacks\b"
)
CONTROLLED: re.Pattern[str] = re.compile(
    r"Whenever (?:a|an|another) (?:nontoken )?"
    r"(?:creature|land|artifact|enchantment|permanent)"
    r" an opponent controls (?:dies|enters|is put into a graveyard from the battlefield), "
    r"|Whenever an opponent sacrifices an? (?:creature|land|artifact|permanent), "
)
# Words in the effect that name another player "that player" could refer to.
OTHER_PLAYER: re.Pattern[str] = re.compile(
    r"\btarget\b|\beach player\b|\beach opponent\b|\bcontroller\b|\bowner\b|\bdefending\b"
    r"|\bchooses?\b|\byou\b|\byour\b"
)


def triggering_player(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    text = build.description
    for opening, result in (
        (STEP, THAT_PLAYER),
        (DRAW, THAT_PLAYER),
        (PLAYER_ATTACKS, THAT_PLAYER),
        (DAMAGE_TO_PLAYER, THAT_PLAYER),
        (CONTROLLED, CONTROLLER),
    ):
        found = opening.match(text)
        if found is not None:
            if OTHER_PLAYER.search(text[found.end() :]):
                raise Unsupported(
                    "target: TriggeringPlayer beside another player",
                    "target:TriggeringPlayer",
                )
            return result
    if CREATURE_ATTACKS.match(text):
        raise Unsupported(
            "target: TriggeringPlayer of a creature's attack",
            "target:TriggeringPlayer@Attacks",
        )
    raise Unsupported(
        "target: TriggeringPlayer of an unknown trigger", "target:TriggeringPlayer"
    )


TARGETS.register("TriggeringPlayer", triggering_player)

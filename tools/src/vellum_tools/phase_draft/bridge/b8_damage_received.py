"""Phase's `DamageReceived` trigger: "whenever this creature is dealt damage", "whenever
enchanted creature is dealt damage", "whenever a creature you control is dealt damage",
"whenever you're dealt combat damage". It is read as `TriggerEvent::IsDealtDamage`.

- `damage_kind`: `Any` is any damage and `CombatOnly` is `combat: true`. `NoncombatOnly` has
  no vocabulary (`combat: bool` means combat only or any), so it is rejected.
- `valid_card` names a permanent that is dealt the damage (`DamageTaker::Permanent`), read
  through `subject()`: `Trigger::is_dealt_damage(subject, combat)`.
- `valid_target` names a player (`DamageTaker::Player`): `Controller` is "you" and a `Typed`
  opponent with no types is "an opponent": `Trigger::player_dealt_damage(whose, combat)`.
- Exactly one of the two is set.
- `valid_source` must be null. Phase drops the source of "is dealt damage by a red
  instant or sorcery spell" and leaves that card with a `valid_card` that names a player, so
  the trigger's description must also read "[subject] is dealt [combat] damage, " exactly.
"""

from __future__ import annotations

import re

from ..build import Ability, Build
from ..node import Node, Unsupported, tag
from ..registry import TRIGGERS
from ..trigger_events import BATTLEFIELD, SELF, finish, subject

OPENING = (
    r"^(?:Whenever|When) (?P<who>.+?)(?: is| are|'re) dealt (?P<kind>combat )?damage, "
)
YOU: re.Pattern[str] = re.compile(
    r"^(?:Whenever|When) you're dealt (?:combat )?damage, "
)
OPPONENT: re.Pattern[str] = re.compile(
    r"^(?:Whenever|When) an opponent is dealt (?:combat )?damage, "
)


def reject(kind: str, why: str) -> Unsupported:
    return Unsupported(f"trigger.DamageReceived: {why}", f"DamageReceived.{kind}")


def player(target: object, text: str) -> str:
    """The `Players` of `valid_target`, checked against the description's subject."""
    reading = Node(target, "valid_target")
    kind = reading.take("type")
    if kind == "Controller":
        reading.finish()
        whose, pattern = "Players::You", YOU
    elif kind == "Typed":
        filters = reading.take("type_filters")
        controller = reading.take("controller")
        reading.expect("properties", [])
        reading.finish()
        if filters != [] or controller != "Opponent":
            raise reject("valid_target:Typed", "an unsupported typed recipient")
        whose, pattern = "Players::EachOpponent", OPPONENT
    else:
        raise reject(f"valid_target:{kind}", f"unsupported recipient {kind!r}")
    if pattern.match(text) is None:
        raise reject("wording", "wording that differs from the recipient")
    return whose


def damage_received(node: Node, build: Build) -> list[Ability]:
    """A trigger on a permanent or a player being dealt damage."""
    node.expect("origin", None)
    node.expect("destination", None)
    node.expect("phase", None)
    node.expect("secondary", False)
    node.expect("batched", False)
    node.expect("valid_source", None)
    if node.take("trigger_zones", BATTLEFIELD) != BATTLEFIELD:
        raise reject("trigger_zones", "unsupported trigger zones")
    kind = node.take("damage_kind")
    if kind not in ("Any", "CombatOnly"):
        raise reject("damage_kind", f"unsupported damage kind {kind!r}")
    combat = "true" if kind == "CombatOnly" else "false"
    opening = re.match(OPENING, build.description)
    if opening is None or (opening["kind"] is not None) != (kind == "CombatOnly"):
        raise reject("wording", "wording the event does not say")
    valid_card = node.take("valid_card")
    valid_target = node.take("valid_target")
    if (valid_card is None) == (valid_target is None):
        raise reject("recipient", "expected one recipient")
    if valid_target is not None:
        whose = player(valid_target, build.description)
        head = f"Ability::triggered(&Trigger::player_dealt_damage({whose}, {combat}))"
    else:
        if tag(valid_card) == "Typed" and not _has_types(valid_card):
            raise reject("valid_card:Typed", "a recipient with no types")
        who = subject(valid_card, build)
        if valid_card == SELF and combat == "false":
            head = "Ability::triggered(&Trigger::IS_DEALT_DAMAGE)"
        else:
            head = f"Ability::triggered(&Trigger::is_dealt_damage({who}, {combat}))"
    return finish(node, build, head)


def _has_types(value: object) -> bool:
    return isinstance(value, dict) and value.get("type_filters") != []


TRIGGERS.register("DamageReceived", damage_received)

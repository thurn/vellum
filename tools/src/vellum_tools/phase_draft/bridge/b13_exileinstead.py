"""Phase's `AddTargetReplacement`: "If that creature would die this turn, exile it
instead." (CR 614.1a, `exile_instead_if_dies_this_turn`).

Phase writes the rider as a replacement it puts on the target of the instruction before it.
Only the rider about one target is read, from its exact fields and its exact sentence. The
rider about every creature dealt damage, and the turn-long rules about entering, have no
vocabulary yet and are refused.
"""

from __future__ import annotations

from ..build import Build
from ..node import Node, Unsupported
from ..registry import EFFECTS
from .b8_exile_instead import dies

KIND = "effect:AddTargetReplacement"


def reject(what: str, why: str) -> Unsupported:
    return Unsupported(f"AddTargetReplacement: {why}", what)


def exile_on_death(value: object) -> None:
    """Checks every field of the replacement: "would die" (a move from the battlefield to a
    graveyard) exiles instead, once, until end of turn."""
    node = Node(value, f"{KIND}.replacement")
    node.expect("event", "Moved")
    node.expect("mode", {"type": "Mandatory"}, required=True)
    node.expect("valid_card", {"type": "SelfRef"}, required=True)
    node.expect("destination_zone", "Graveyard", required=True)
    node.expect("consume_on_apply", True, required=True)
    node.expect("expiry", {"type": "EndOfTurn"}, required=True)
    node.expect("condition", None)
    node.take("description")
    execute = Node(node.take("execute"), f"{KIND}.replacement.execute")
    node.finish()
    execute.take("kind")
    for key in ("cost", "sub_ability", "duration", "target_prompt", "condition"):
        execute.expect(key, None)
    execute.take("description")
    for key in ("sorcery_speed", "optional_targeting", "optional", "forward_result"):
        execute.expect(key, False)
    move = Node(execute.take("effect"), f"{KIND}.replacement.execute.effect")
    execute.finish()
    move.expect("type", "ChangeZone", required=True)
    move.expect("origin", "Battlefield", required=True)
    move.expect("destination", "Exile", required=True)
    move.expect("target", {"type": "SelfRef"}, required=True)
    for key in ("owner_library", "enter_transformed", "under_your_control"):
        move.expect(key, False)
    for key in ("enter_tapped", "enters_attacking"):
        move.expect(key, False)
    move.finish()


def rider(code: Node, build: Build) -> str:
    text = build.description
    if not dies(text):
        raise reject(f"{KIND}.wording", "not the die-instead sentence of one target")
    if len(build.targets) != 1:
        raise reject(f"{KIND}.target", "not one target")
    code.expect("target", {"type": "Any"}, required=True)
    exile_on_death(code.take("replacement"))
    return "exile_instead_if_dies_this_turn(target())"


EFFECTS.register("AddTargetReplacement", rider)

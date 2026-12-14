"""Reader for expend triggers (`TriggerEvent::Expends`): "whenever you expend N".

Phase gives expend triggers the mode `ManaExpend` with `expend_threshold` (the integer N)
and `valid_target: None` (or `Controller`) for "you". The reader requires the Oracle
opening `"Whenever you expend N, "` and a threshold in `1..=255`, rejecting anything else.
"""

from __future__ import annotations

from ..build import Ability, Build
from ..compose import ability
from ..node import Node, Unsupported
from ..registry import TRIGGERS

YOU: dict[str, object] = {"type": "Controller"}


def mana_expend(node: Node, build: Build) -> list[Ability]:
    """Read `"Whenever you expend N, ..."` into `Trigger::expends(Players::You, N)`."""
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
    if valid_target is not None and valid_target != YOU:
        raise Unsupported(
            f"trigger.ManaExpend: unsupported player {valid_target!r}",
            "trigger:ManaExpend.valid_target",
        )
    threshold = node.take("expend_threshold")
    if (
        isinstance(threshold, bool)
        or not isinstance(threshold, int)
        or not 1 <= threshold <= 255
    ):
        raise Unsupported(
            f"trigger.ManaExpend: unsupported threshold {threshold!r}",
            "trigger:ManaExpend.expend_threshold",
        )
    if not build.description.startswith(f"Whenever you expend {threshold}, "):
        raise Unsupported(
            "trigger.ManaExpend: unsupported wording",
            "trigger:ManaExpend.wording",
        )
    builder = f"Ability::triggered(&Trigger::expends(Players::You, {threshold}))"
    return [ability(node.take("execute"), build, builder)]


TRIGGERS.register("ManaExpend", mana_expend)

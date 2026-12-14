"""Amplify and tribute: keywords whose creature enters with counters chosen as it enters, and
tribute's "if tribute wasn't paid" condition.

Phase names both with their number (`{"Amplify": 1}`, `{"Tribute": 3}`). It emits no other
node for amplify. For tribute it also emits a `Moved` replacement that chooses an opponent and
then pays `{"type": "Tribute", "count": N}`, which only repeats the keyword: the keyword
reader consumes that replacement when its count is the keyword's N, and leaves any other one
to be rejected. The trigger condition `TributeNotPaid` is `Condition::TributeNotPaid`.
"""

from __future__ import annotations

from ..build import Ability, Build
from ..node import Json, Node, Unsupported
from ..registry import CONDITIONS, GATES, KEYWORDS

# The largest N of amplify and tribute that Vellum's builders accept (`DEVOUR_MOST`).
ENTRY_MOST = 10


def numbered(payload: object, name: str) -> int:
    if not isinstance(payload, int) or isinstance(payload, bool):
        raise Unsupported(f"keyword:{name}: unsupported {payload!r}", f"keyword:{name}")
    if not 0 <= payload <= ENTRY_MOST:
        raise Unsupported(
            f"keyword:{name}: N {payload} out of range", f"keyword:{name}"
        )
    return payload


def keyword_line(build: Build, line: str) -> None:
    """Sets the description to the face's Oracle line that is exactly `line`."""
    if line not in build.oracle_lines:
        raise Unsupported(f"keyword: no Oracle line {line!r}")
    build.description = line


def amplify(payload: object, build: Build) -> Ability:
    n = numbered(payload, "Amplify")
    keyword_line(build, f"Amplify {n}")
    return Ability(f"Ability::amplify({n})")


def tribute_replacement(node: Json, n: int) -> bool:
    """Whether `node` is the replacement Phase writes for "Tribute N" (CR 702.104a): as the
    creature enters, choose an opponent, who may pay N counters. Every field is checked, so a
    replacement that says anything more is left to the replacement readers."""
    execute = node.get("execute")
    if not isinstance(execute, dict):
        return False
    choose = execute.get("effect")
    paid = execute.get("sub_ability")
    if not isinstance(paid, dict):
        return False
    tribute = paid.get("effect")
    plain = {
        "cost": None,
        "duration": None,
        "description": None,
        "target_prompt": None,
        "sorcery_speed": False,
        "condition": None,
        "optional_targeting": False,
        "optional": False,
        "forward_result": False,
    }
    return (
        node.get("event") == "Moved"
        and node.get("mode") == {"type": "Mandatory"}
        and node.get("valid_card") == {"type": "SelfRef"}
        and node.get("condition") is None
        and execute.get("kind") == "Spell"
        and all(execute.get(key) == value for key, value in plain.items())
        and choose == {"type": "Choose", "choice_type": "Opponent", "persist": True}
        and paid.get("kind") == "Spell"
        and paid.get("sub_ability") is None
        and all(paid.get(key) == value for key, value in plain.items())
        and tribute == {"type": "Tribute", "count": n}
    )


def tribute(payload: object, build: Build) -> Ability:
    n: int = numbered(payload, "Tribute")
    keyword_line(build, f"Tribute {n}")

    def drop(field: str, node: Json) -> bool:
        return field == "replacements" and tribute_replacement(node, n)

    build.drops.append(drop)
    return Ability(f"Ability::tribute({n})")


def tribute_not_paid(node: Node, build: Build) -> str:
    """ "If tribute wasn't paid" (CR 702.104b). The condition has no field but its type."""
    return "Condition::TributeNotPaid"


def gate_tribute_not_paid(node: Node, build: Build, expression: str) -> str:
    """A trigger's intervening "if tribute wasn't paid" (CR 702.104b), as Thunder Brute's
    enters trigger has. Only a triggered ability is gated so."""
    if not expression.startswith("Ability::triggered("):
        raise Unsupported(
            "condition TributeNotPaid: only on a triggered ability",
            "trigger.condition:TributeNotPaid",
        )
    node.expect("type", "TributeNotPaid", required=True)
    node.finish()
    return f"{expression}.only_if(&{tribute_not_paid(node, build)})"


KEYWORDS.register("Amplify", amplify)
KEYWORDS.register("Tribute", tribute)
CONDITIONS.register("TributeNotPaid", tribute_not_paid)
GATES.register("TributeNotPaid", gate_tribute_not_paid)

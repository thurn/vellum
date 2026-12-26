"""What a destroyed target was: "Destroy target land. If that land was nonbasic, ...".

The condition is about the permanent whether or not the destroy moved it, since an
indestructible or regenerated one stays. `those()` names only what the destroy did move, and
no characteristics of a target are kept once it has left, so the test is read before the
destroy, while the permanent is as it last was on the battlefield (CR 608.2h):
`if_else(test, sequence(destroy, then), destroy)`.
"""

from __future__ import annotations

from typing import cast

from ..build import Build
from ..compose import ability
from ..effects import effect
from ..node import Json, Node, Unsupported
from ..registry import PREFIX_FOLDS
from .b7_conditions_objects import flag, negate, tested_filter


def destroyed_kind(
    body: Node, duration: object, child: object, build: Build, parent: bool
) -> tuple[str, object] | None:
    if parent or body.fields.get("type") != "Destroy" or not isinstance(child, dict):
        return None
    link = dict(cast(Json, child))
    condition = link.get("condition")
    if (
        not isinstance(condition, dict)
        or cast(Json, condition).get("type") != "TargetMatchesFilter"
        # "destroyed this way" asks about what left, which `those()` names.
        or "this way" in build.description
        or any(
            link.get(key) is not None
            for key in ("sub_ability", "else_ability", "instruction_join")
        )
    ):
        return None
    before = len(build.targets)
    destroyed = effect(body, build, duration)
    if len(build.targets) != before + 1:
        label = "condition:TargetMatchesFilter@destroyed"
        raise Unsupported(f"{label}: not one target", label)
    node = Node(condition, "condition:TargetMatchesFilter")
    node.take("type")
    flag(node, "use_lki")
    negated = flag(node, "negated")
    test = tested_filter(node.take("filter"), build, "TargetMatchesFilter")
    node.finish()
    subject = "target()"
    if before:
        build.uses.add("use vellum_card::SpecIx;")
        subject = f"Objects::Target(SpecIx::new({before}))"
    link["condition"] = None
    then = ability(link, build, parent=True).effect_expression()
    test = negate(f"Condition::Is({subject}, {test})", negated)
    return f"if_else({test}, &sequence(&[{destroyed}, {then}]), &{destroyed})", None


PREFIX_FOLDS.add(destroyed_kind)

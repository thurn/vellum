"""Phase's `MayChooseNotToUntap` static mode ("You may choose not to untap this artifact
during your untap step") as the rule change `MAY_STAY_TAPPED`, which is about the permanent
itself. The mode on any other set of permanents is rejected, because the vocabulary says it
only of the permanent itself.
"""

from __future__ import annotations

from ..build import Ability, Build
from ..node import Node, Unsupported
from ..registry import STATIC_MODES


def may_choose_not_to_untap(node: Node, build: Build) -> Ability:
    """ "You may choose not to untap ~ during your untap step." """
    del build
    affected = Node(node.take("affected"), "affected")
    kind = affected.take("type")
    if kind != "SelfRef":
        raise Unsupported(
            f"MayChooseNotToUntap: affected {kind!r}",
            f"MayChooseNotToUntap:affected:{kind}",
        )
    affected.finish()
    node.expect("modifications", [])
    for key in ("affected_zone", "effect_zone"):
        node.expect(key, None)
    node.expect("active_zones", [])
    node.expect("characteristic_defining", False)
    return Ability("Ability::rule_change(&MAY_STAY_TAPPED)")


STATIC_MODES.register("MayChooseNotToUntap", may_choose_not_to_untap)

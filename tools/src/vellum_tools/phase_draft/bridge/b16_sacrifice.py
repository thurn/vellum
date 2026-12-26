"""A sacrifice of the permanent the ability targets.

"Choose target creature that player controls. The player sacrifices that creature" and
"Target artifact creature's controller sacrifices it": the permanent's controller
sacrifices it (CR 701.21a: "To sacrifice a permanent, its controller moves it from the
battlefield directly to its owner's graveyard."), which `sacrifice(target())` says.
"""

from __future__ import annotations

import re

from ..build import Build
from ..node import Node
from ..registry import EFFECTS, Reader

PARENT = {"type": "ParentTarget"}
THEIRS: re.Pattern[str] = re.compile(
    r"\b(?:target [\w ]+?['\u2019]s controller sacrifices it"
    r"|choose target creature that player controls\. the player sacrifices that "
    r"creature)\.",
    re.I,
)

_older: Reader = EFFECTS.reader("Sacrifice")


def sacrifice(code: Node, build: Build) -> str:
    if (
        code.fields.get("target") != PARENT
        or code.fields.get("count") != {"type": "Fixed", "value": 1}
        or len(build.targets) != 1
        or THEIRS.search(build.description) is None
    ):
        return _older(code, build)
    code.take("target")
    code.take("count")
    return "sacrifice(target())"


EFFECTS.readers["Sacrifice"] = sacrifice

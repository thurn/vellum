"""Keywords that choose or move +1/+1 counters as a creature enters: riot, unleash,
ravenous and graft.

Phase names riot, unleash and ravenous bare (`"Riot"`) and graft with its number
(`{"Graft": 2}`), and emits no other node for any of them, so each reader is the whole
keyword. Unleash, ravenous and graft are two abilities each: the reader returns the first
and leaves the second in `build.following`.
"""

from __future__ import annotations

from ..build import Ability, Build
from ..node import Unsupported
from ..registry import KEYWORDS

# The largest N of graft that Vellum's `Ability::graft` accepts (`COUNTERS_MOST`).
GRAFT_MOST = 10


def keyword_line(build: Build, line: str) -> None:
    """Sets the description to the face's Oracle line that is exactly `line`."""
    if line not in build.oracle_lines:
        raise Unsupported(f"keyword: no Oracle line {line!r}")
    build.description = line


def bare(payload: object, name: str) -> None:
    if payload is not None:
        raise Unsupported(f"keyword:{name}: unexpected payload {payload!r}")


def riot(payload: object, build: Build) -> Ability:
    bare(payload, "Riot")
    keyword_line(build, "Riot")
    return Ability("Ability::riot()")


def unleash(payload: object, build: Build) -> Ability:
    bare(payload, "Unleash")
    keyword_line(build, "Unleash")
    build.following.append("Ability::UNLEASH[1]")
    return Ability("Ability::UNLEASH[0]")


def ravenous(payload: object, build: Build) -> Ability:
    """Ravenous reads the X of the face's mana cost (CR 702.156a), so a face without {X} is
    rejected."""
    bare(payload, "Ravenous")
    if not build.has_x:
        raise Unsupported("keyword: Ravenous on a face without {X}", "keyword:Ravenous")
    keyword_line(build, "Ravenous")
    build.following.append("Ability::RAVENOUS[1]")
    return Ability("Ability::RAVENOUS[0]")


def graft(payload: object, build: Build) -> Ability:
    if not isinstance(payload, int) or isinstance(payload, bool):
        raise Unsupported(f"keyword:Graft: unsupported {payload!r}", "keyword:Graft")
    if not 0 <= payload <= GRAFT_MOST:
        raise Unsupported(f"keyword:Graft: N {payload} out of range", "keyword:Graft")
    keyword_line(build, f"Graft {payload}")
    build.following.append("Ability::graft_move()")
    return Ability(f"Ability::graft({payload})")


KEYWORDS.register("Riot", riot)
KEYWORDS.register("Unleash", unleash)
KEYWORDS.register("Ravenous", ravenous)
KEYWORDS.register("Graft", graft)

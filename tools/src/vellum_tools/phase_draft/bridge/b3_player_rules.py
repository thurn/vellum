"""Player rule for playing with the top card of a library revealed: Phase's
`RevealTopOfLibrary` static mode as `Governed::Player(PlayerRules::TOP_CARD_REVEALED)`.

Phase emits `{"RevealTopOfLibrary": {"all_players": false}}` with `affected: {"type": "SelfRef"}`
for "Play with the top card of your library revealed." (Courser of Kruphix, Oracle of Mul Daya,
Future Sight) and `all_players: true` for "Players play with the top card of their libraries
revealed." (Lantern of Insight, Field of Dreams).
"""

from __future__ import annotations

from ..build import Ability, Build
from ..node import Node, Unsupported
from ..registry import STATIC_MODES


def reveal_top_of_library(node: Node, _build: Build) -> Ability:
    """ "Play with the top card of your library revealed." (`all_players: false`) and
    "Players play with the top card of their libraries revealed." (`all_players: true`).
    """
    raw_mode = node.take("mode")
    if not isinstance(raw_mode, dict) or set(raw_mode) != {"RevealTopOfLibrary"}:
        raise Unsupported(f"RevealTopOfLibrary: mode {raw_mode!r}")
    mode = Node(raw_mode["RevealTopOfLibrary"], "RevealTopOfLibrary")
    all_players = mode.take("all_players")
    mode.finish()
    if all_players is False:
        players = "Players::You"
    elif all_players is True:
        players = "Players::EachPlayer"
    else:
        raise Unsupported(
            f"RevealTopOfLibrary: all_players {all_players!r}",
            "RevealTopOfLibrary:all_players",
        )

    affected = Node(node.take("affected"), "affected")
    kind = affected.take("type")
    if kind == "SelfRef" or (kind == "You" and all_players is False):
        affected.finish()
    else:
        raise Unsupported(f"RevealTopOfLibrary: affected {kind!r}", f"affected:{kind}")

    node.expect("modifications", [])
    for key in ("affected_zone", "effect_zone"):
        node.expect(key, None)
    node.expect("active_zones", [])
    node.expect("characteristic_defining", False)

    return Ability(
        f"Ability::rule_change(&RuleChange {{ players: {players}, "
        "what: Governed::Player(PlayerRules::TOP_CARD_REVEALED), "
        "when: When::AsUsual })"
    )


STATIC_MODES.register("RevealTopOfLibrary", reveal_top_of_library)

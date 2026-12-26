"""Cards discarded this turn, counters on an object, and a stat of what was exiled.

- `CardsDiscardedThisTurn`: `Amount::Tally(<player>, Tally::CardsDiscarded, Span::ThisTurn)`
  of you, or of the target opponent the wording names.
- `CountersOn`: the counters of one kind, or of every kind, on the object its `scope` names.
  A count for each object a static ability affects has no vocabulary, so the `Recipient`
  scope is refused.
- `PropertyAggregate`: "the power of the creature exiled this way" is the stat of the target
  the first instruction exiled, as it last was, and "the power of the exiled card" is the
  stat of the card exiled with the source. Totals over attackers or over spells cast have no
  vocabulary.
"""

from __future__ import annotations

from ..amounts import OBJECT_EVENTS, PLAYER_SPECS, reject
from ..build import Build
from ..node import Node, node_kind
from ..registry import QUANTITIES

STATS: tuple[str, ...] = ("Power", "Toughness", "ManaValue")


def discarded(node: Node, build: Build) -> str:
    kind = "qty:CardsDiscardedThisTurn"
    player = Node(node.take("player"), f"{kind}.player")
    scope = player.take("type")
    player.finish()
    text = build.description.lower()
    if scope == "Controller":
        if "you've discarded" not in text and not any(
            words in text for words in ("you discarded", "cycled or discarded")
        ):
            raise reject(f"{kind}@description", "unexpected wording")
        players = "Players::You"
    elif scope == "Target":
        if "target opponent discarded" not in text:
            raise reject(f"{kind}@description", "unexpected wording")
        build.uses.add("use vellum_card::SpecIx;")
        index = build.add_target("TargetSpec::opponent()")
        players = f"Players::Target(SpecIx::new({index}))"
    else:
        raise reject(f"{kind}.player", f"unsupported player {scope!r}")
    return f"Amount::Tally({players}, Tally::CardsDiscarded, Span::ThisTurn)"


def only_object_target(build: Build, kind: str) -> str:
    """The `Objects` of the one target, which must be an object."""
    if len(build.targets) != 1 or build.targets[0] in PLAYER_SPECS:
        raise reject(f"{kind}.scope", "the counted object is not certain")
    if build.targets[0] == "TargetSpec::any_target()":
        raise reject(f"{kind}.scope", "the target may be a player")
    return "nth_target(0)"


def counted_object(scope: object, build: Build, kind: str) -> str:
    if scope == "Source":
        return "Objects::This"
    if scope == "EventSource" and build.trigger_mode in OBJECT_EVENTS:
        return "Objects::TriggeredOn"
    if scope in ("Target", "ChainRootTarget"):
        return only_object_target(build, kind)
    if scope == "GrantingObject":
        return "Objects::Granter"
    raise reject(node_kind(f"{kind}.scope", scope), "no such object")


def counters_on(node: Node, build: Build) -> str:
    # Bridge modules register in name order, so this one is read as a translation runs.
    from .b7_amounts_refs import counter_type

    kind = "qty:CountersOn"
    scope = Node(node.take("scope"), f"{kind}.scope")
    found = scope.take("type")
    scope.finish()
    objects = counted_object(found, build, kind)
    if "counter_type" not in node.fields:
        return f"Amount::AllCounters(&{objects})"
    return f"Amount::Counters({objects}, {counter_type(node, 'CountersOn')})"


def property_aggregate(node: Node, build: Build) -> str:
    kind = "qty:PropertyAggregate"
    function, stat = node.take("function"), node.take("property")
    if function != "Sum" or stat not in STATS:
        raise reject(f"{kind}.function", f"no amount for the {function} {stat}")
    source = Node(node.take("source"), f"{kind}.source")
    found = source.take("type")
    text = build.description.lower()
    if found == "ExiledBySource" and "of the exiled card" in text:
        source.finish()
        return f"Amount::{stat}(Objects::ExiledWithThis)"
    if found == "TrackedSet" and "set" not in source.fields:
        source.finish()
        first_exiles = build.chain[:1] == ["ChangeZone"]
        if (
            first_exiles
            and text.startswith("exile target ")
            and "exiled this way" in text
            and build.targets
            and build.targets[0] not in PLAYER_SPECS
        ):
            return f"Amount::{stat}(nth_target(0))"
        raise reject(f"{kind}.source", "the exiled object is not certain")
    raise reject(node_kind(f"{kind}.source", found), "no amount over these objects")


QUANTITIES.register("CardsDiscardedThisTurn", discarded)
QUANTITIES.register("CountersOn", counters_on)
QUANTITIES.register("PropertyAggregate", property_aggregate)

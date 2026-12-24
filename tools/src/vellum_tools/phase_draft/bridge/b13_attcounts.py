"""Counts of what is attached to something, of a party, and of objects sharing a name.

- The `AttachedTo` property: "for each Aura attached to it", `Filter::AttachedTo(..)`. Phase
  says what it is attached to as `Recipient` (the "it" of a "gets" sentence: the enchanted
  or equipped creature, or the source), `Source`, `Host` (any permanent of a filter) or a
  `DeclaredTarget`. Each is read only with its own Oracle wording.
- `PartySize`: "creatures in your party" and "a full party", `Amount::Party`.
- The `SharesQuality` property with `quality` `Name`: "the same name as another creature
  you control", `Filter::SameNameAs`. Vellum has no filter for sharing a color, creature
  type or card type with a named object, so those are refused.

`your_domain` is the controller and wording of `BasicLandTypeCount`.
"""

from __future__ import annotations

import re

from ..amounts import object_targets
from ..build import Build
from ..node import Node, Unsupported, node_kind
from ..registry import PROPERTIES, QUANTITIES
from ..targets import ANOTHER, filter_of

DOMAIN: re.Pattern[str] = re.compile(r"\bbasic land types? among lands you control\b")
PARTY: re.Pattern[str] = re.compile(r"\bin your party\b|\ba full party\b")
# The subject of a "gets" sentence whose "attached to it" is that subject.
HOST_GETS: re.Pattern[str] = re.compile(
    r"^(?:Enchanted|Equipped) creature gets [^.]* attached to it\b"
)
# How a description names the source itself; `source_names` adds the card's own name.
SELF: tuple[str, ...] = ("~", r"[Tt]his (?:creature|permanent)")
ATTACHED_TO_ANY: re.Pattern[str] = re.compile(
    r"\battached to (?:a )?(?:creatures?|permanents you control)\b"
)
IN_PLAY: dict[str, str] = {"type": "InZone", "zone": "Battlefield"}


def reject(kind: str, reason: str) -> Unsupported:
    return Unsupported(f"{kind}: {reason}", kind)


def worded(pattern: re.Pattern[str], build: Build, kind: str) -> None:
    if not pattern.search(build.description):
        raise reject(f"{kind}@description", "unexpected wording")


def source_names(build: Build) -> str:
    """A pattern of the words a description may call the source: "this creature", or the
    card's name, whole or before its comma."""
    names = [build.card_name, build.card_name.partition(",")[0]]
    return "|".join([*SELF, *(re.escape(name) for name in names if name)])


def attached_to(node: Node, build: Build) -> str:
    kind = "target_property:AttachedTo"
    to = Node(node.take("to"), kind)
    what = to.take("type")
    if what == "Recipient":
        if HOST_GETS.search(build.description):
            objects = "Objects::AttachedTo"
        else:
            own = rf"^(?:{source_names(build)}) gets [^.]* attached to it\b"
            worded(re.compile(own), build, kind)
            objects = "Objects::This"
    elif what == "Source":
        own = source_names(build)
        source = rf"\battached to (?:{own}|him|her|them)(?!\w)|\benchanted by\b"
        worded(re.compile(source), build, kind)
        objects = "Objects::This"
    elif what == "Host":
        host = Node(to.take("filter"), f"{kind}.filter")
        host.expect("type", "Typed", required=True)
        worded(ATTACHED_TO_ANY, build, kind)
        objects = f"permanents({filter_of(host, build)})"
        host.finish()
    elif what == "DeclaredTarget":
        to.expect("slot", 0, required=True)
        if object_targets(build) != [0]:
            raise reject(f"{kind}.to", "expected the one object target")
        if "attached to that creature" not in build.description:
            raise reject(f"{kind}@description", "unexpected wording")
        objects = "Objects::Target(SpecIx::new(0))"
    else:
        raise reject(node_kind(kind, what), "attached to what?")
    to.finish()
    return f"Filter::AttachedTo(&{objects})"


def shares_quality(node: Node, build: Build) -> str:
    kind = "target_property:SharesQuality"
    quality = node.take("quality")
    if quality != "Name":
        raise reject(f"{kind}.quality:{quality}", "no filter shares it")
    reference = Node(node.take("reference"), f"{kind}.reference")
    reference.expect("type", "Typed", required=True)
    properties = reference.take("properties")
    if (
        reference.fields.get("controller") != "You"
        or properties != [ANOTHER, IN_PLAY]
    ):
        raise reject(f"{kind}.reference", "expected another permanent you control")
    if "same name as another" not in build.description:
        raise reject(f"{kind}@description", "unexpected wording")
    reference.fields["properties"] = []
    named = filter_of(reference, build)
    reference.finish()
    return f"Filter::SameNameAs(&Objects::Other(&permanents({named})))"


def party_size(node: Node, build: Build) -> str:
    node.expect("player", {"type": "Controller"}, required=True)
    worded(PARTY, build, "qty:PartySize")
    return "Amount::Party(Players::You)"


def your_domain(node: Node, build: Build) -> None:
    """Rejects a `BasicLandTypeCount` of anyone's lands but yours."""
    if node.take("controller", "You") != "You":
        raise reject("qty:BasicLandTypeCount.controller", "expected your lands")
    worded(DOMAIN, build, "qty:BasicLandTypeCount")


PROPERTIES.register("AttachedTo", attached_to)
PROPERTIES.register("SharesQuality", shares_quality)
QUANTITIES.register("PartySize", party_size)

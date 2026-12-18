"""Phase's "exile it instead" links: an instruction on one target, then a `ChangeZone` to
exile of its `ParentTarget`, where the Oracle text says the exile replaces a later move.

Phase writes the replacement as a plain exile of the target, so the link alone would read
as "exile that creature". Its meaning is in the wording only, so each shape is read from
the ability's exact description and the link's exact fields:

- "[Instruction on target creature]. If that creature would die this turn, exile it
  instead." (Lava Coil, Scorching Dragonfire): the instruction, then
  `exile_instead_if_dies_this_turn(target())`. The link's `origin` is null.
- "Counter target spell. If that spell is countered this way, exile it instead of putting it
  into its owner's graveyard." (Assert Authority, Dissipate): `counter_and_exile(target())`.
  The link's `origin` is `Graveyard`.

Any other chain is left to the other readers, so a different replacement ("If that creature
is white or blue, Lightning Dart deals 4 damage to it instead") stays rejected as
`target:ParentTarget@Replacement`. A chain whose description has one of these sentences but
whose fields differ is rejected as `ChangeZone.exile_instead`.
"""

from __future__ import annotations

import re

from ..build import Build
from ..effects import effect
from ..node import Node, Unsupported
from ..registry import FOLDS

# "[Instruction on target ... creature]. If that creature would die this turn, exile it
# instead.": the noun after "that" ends the target's phrase in the first sentence, which
# names one target ("Target attacking or blocking creature", "target creature or
# planeswalker").
DIES: re.Pattern[str] = re.compile(
    r"^(?P<first>[^.]*)\. If that (?P<noun>[a-z ]+?) would die this turn, exile it instead\.$"
)
# "Counter target [noun ...] spell. If that spell is countered this way, exile it instead of
# putting it into its owner's graveyard."
COUNTERED: re.Pattern[str] = re.compile(
    r"^Counter target (?:[\w-]+ )*?spell\. If that spell is countered this way, exile it "
    r"instead of putting it into its owner's graveyard\.$"
)
TARGET: re.Pattern[str] = re.compile(r"\btarget\b", re.I)


def dies(text: str) -> bool:
    """Whether `text` is one sentence naming one target, then the die-instead sentence about
    that target."""
    found = DIES.match(text)
    if found is None:
        return False
    first, noun = found.group("first"), found.group("noun")
    if len(TARGET.findall(first)) != 1:
        return False
    named = re.search(rf"\btarget (?:[\w-]+ )*?{re.escape(noun)}\b", first, re.I)
    return named is not None


EXILE_PARENT: dict[str, object] = {
    "owner_library": False,
    "enter_transformed": False,
    "under_your_control": False,
    "enter_tapped": False,
    "enters_attacking": False,
}


def reject(why: str) -> Unsupported:
    return Unsupported(f"ChangeZone: {why}", "ChangeZone.exile_instead")


def exile_link(node: Node, origin: str | None) -> None:
    """Checks every field of the second link: a plain spell link whose effect exiles the
    parent target from `origin`."""
    node.expect("kind", "Spell", required=True)
    for key in ("cost", "sub_ability", "duration", "description", "target_prompt"):
        node.expect(key, None)
    node.expect("condition", None)
    for key in ("sorcery_speed", "optional_targeting", "optional", "forward_result"):
        node.expect(key, False)
    move = Node(node.take("effect"), "effect")
    node.finish()
    move.expect("type", "ChangeZone", required=True)
    move.expect("origin", origin)
    move.expect("destination", "Exile", required=True)
    move.expect("target", {"type": "ParentTarget"}, required=True)
    for key, value in EXILE_PARENT.items():
        move.expect(key, value)
    move.finish()


def exile_instead(chain: list[Node], build: Build) -> str | None:
    """The instruction and its "exile it instead" link as one effect, or None for a chain of
    another shape."""
    if len(chain) != 2:
        return None
    link = chain[1].fields.get("effect")
    if not isinstance(link, dict) or link.get("type") != "ChangeZone":
        return None
    if (
        link.get("target") != {"type": "ParentTarget"}
        or link.get("destination") != "Exile"
    ):
        return None
    text = build.description
    die = dies(text)
    if not die and COUNTERED.match(text) is None:
        return None
    if build.targets:
        raise reject("an earlier target")
    first = chain[0]
    instruction = effect(
        Node(first.take("effect"), "effect"), build, first.take("duration")
    )
    first.finish()
    if len(build.targets) != 1:
        raise reject("not one target")
    exile_link(chain[1], None if die else "Graveyard")
    if die:
        return f"sequence(&[{instruction}, exile_instead_if_dies_this_turn(target())])"
    if instruction != "counter(target())":
        raise reject("a counter with terms")
    return "counter_and_exile(target())"


FOLDS.add(exile_instead)

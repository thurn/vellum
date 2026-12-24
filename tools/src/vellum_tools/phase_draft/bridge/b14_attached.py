"""What an instruction attaches, and where a permanent's owner may put it.

Phase's `Attach` has a `target`, the object attached to, and often leaves out or only
points at the object that moves. Both are taken from the sentence, which must name them:

- "Attach it to target creature you control", with "it" the permanent with the ability.
- "Attach target Equipment you control to target creature you control."
- "You may attach any number of Equipment you control to it", chosen on resolution.
- "Return target Equipment card from your graveyard to the battlefield attached to this
  creature", which is one instruction (`Effect::PutOntoAttached`).

"[Its] owner puts it on their choice of the top or bottom of their library" is
`LibraryPosition::TopOrBottom`, chosen by the owner as the instruction is reached
(CR 608.2d).
"""

from __future__ import annotations

import re
from typing import cast

from ..build import Build, Link
from ..effects_zones import affected, targeted
from ..node import Json, Node, Unsupported, items, number, tag
from ..registry import ABILITY_FIELDS, EFFECTS, Reader, Wrapper
from ..targets import filter_of, target

KIND: str = "effect.attached"
# "up to one" holds a "to" of its own.
MOVE: re.Pattern[str] = re.compile(
    r"\battach (?P<what>(?:up to one )?.+?) to (?P<host>(?:up to one )?[^.,;]+)", re.I
)
SELF: re.Pattern[str] = re.compile(
    r"(?:~|it|her|him|this (?:creature|permanent|equipment|aura))", re.I
)
ENTERS: re.Pattern[str] = re.compile(r"^When(?:ever)? [^,]+? enters\b", re.I)
UP_TO: str = "up to one "
CALL: re.Pattern[str] = re.compile(
    r"^(?:return_to_battlefield\((?P<owned>.*)\)|"
    r"put_onto_battlefield\(&(?P<put>onto_battlefield\w*\(.*\))\))$"
)


def refused(why: str, what: str = KIND) -> Unsupported:
    return Unsupported(f"attach: {why}", what)


def filtered(value: object, build: Build) -> str:
    """The `Filter` of the permanents a `Typed` or `Or` node names."""
    node = Node(value, "target")
    kind = node.take("type")
    if kind == "Or":
        parts = [filtered(part, build) for part in items(node.take("filters"))]
        node.finish()
        return f"Filter::AnyOf(&[{', '.join(parts)}])"
    if kind != "Typed":
        raise refused(f"a {kind} set")
    result = filter_of(node, build)
    node.finish()
    return result


def aimed(value: object, words: str, build: Build) -> str:
    """Adds the target that `words` of the sentence name, and returns the reference to it."""
    up_to = build.scope.up_to if words.startswith(UP_TO) else None
    if words.startswith(UP_TO) and up_to is None:
        raise refused("an up to that Phase dropped", "effect.attached@up_to")
    found = target(value, build, up_to)
    if not found.spec or found.kind == "Player":
        raise refused("not a targeted permanent")
    first = not build.targets
    build.add_target(found.spec)
    index = len(build.targets) - 1
    return "target()" if first else f"nth_target({index})"


def is_aimed(words: str) -> bool:
    return words.removeprefix(UP_TO).startswith(("target ", "another target "))


class Attaching:
    """One `attach` instruction, and the choices made before it."""

    def __init__(self, build: Build) -> None:
        self.build = build
        self.choices: list[str] = []

    def choose(self, value: object, purpose: str) -> str:
        build = self.build
        if self.choices:
            raise refused("two choices")
        builder = "choose"
        if build.optional:
            builder, build.chose_itself = "may_choose", True
        self.choices.append(
            f"{builder}(you(), permanents({filtered(value, build)}), "
            f"Prompt::new(Purpose::{purpose}).most(1))"
        )
        return "those()"

    def host(self, value: object, words: str) -> str:
        build = self.build
        kind = tag(value)
        if kind == "SelfRef":
            if not SELF.fullmatch(words):
                raise refused(f"{words!r} is not this permanent")
            return "this()"
        if kind == "LastCreated":
            if words not in ("it", "the token", "that token"):
                raise refused(f"{words!r} is not the token")
            return "those()"
        if kind == "ParentTarget":
            if words not in ("it", "that creature"):
                raise refused(f"{words!r} is not the earlier object")
            found = target(value, build)
            if not found.objects or (found.objects == "those()" and self.choices):
                raise refused("no one earlier object")
            return found.objects
        if words == "enchanted creature" and value == {
            "type": "Typed",
            "type_filters": ["Creature"],
            "controller": None,
            "properties": [{"type": "EnchantedBy"}],
        }:
            return "Objects::AttachedTo"
        if is_aimed(words):
            return aimed(value, words, build)
        if words.startswith(("a ", "an ")):
            return self.choose(value, "AttachTo")
        raise refused(f"the host {words!r}")

    def attached(self, value: object, words: str) -> str:
        build = self.build
        kind = tag(value)
        if kind is None:
            if words == "it" and not (
                ENTERS.match(build.description) and tag(build.trigger_card) == "SelfRef"
            ):
                raise refused('which object "it" is')
            if words != "it" and not SELF.fullmatch(words):
                raise refused(f"the sentence attaches {words!r}")
            return "this()"
        if kind == "TriggeringSource":
            if words not in ("it", "that equipment", "that aura"):
                raise refused(f"{words!r} is not the triggering object")
            return "Objects::TriggeredOn"
        if kind == "ParentTarget":
            if words not in ("it", "that equipment"):
                raise refused(f"{words!r} is not the earlier object")
            found = target(value, build)
            if not found.objects:
                raise refused("no earlier object")
            return found.objects
        if is_aimed(words):
            return aimed(value, words, build)
        if words.startswith("any number of ") and words.endswith(" you control"):
            self.choices.append(
                f"choose_any_number(you(), permanents({filtered(value, build)}), "
                "Prompt::new(Purpose::AttachEach))"
            )
            return "those()"
        if words == "all equipment on the battlefield":
            node = dict(cast(Json, value))
            properties = items(node.get("properties", []))
            node["properties"] = [
                p for p in properties if p != {"type": "InZone", "zone": "Battlefield"}
            ]
            return f"permanents({filtered(node, build)})"
        if words.startswith(("a ", "an ")):
            return self.choose(value, "AttachWhich")
        raise refused(f"the sentence attaches {words!r}")


def attach(code: Node, build: Build) -> str:
    text = build.description
    found = MOVE.findall(text)
    if len(found) != 1 or len(re.findall(r"\battach\b", text, re.I)) != 1:
        raise refused("the sentence does not name one attachment")
    what, host_words = (part.strip().lower() for part in found[0])
    scope = build.scope
    if scope.duration is not None or scope.all_players:
        raise refused("a duration or each player")
    code.take("selection")
    attachment = code.take("attachment")
    host = code.take("target")
    up_to = scope.up_to
    if up_to is not None and UP_TO not in f"{what} {host_words}":
        raise refused("counts the sentence does not say", "effect.attached@up_to")
    reader = Attaching(build)
    moved = reader.attached(attachment, what)
    to = reader.host(host, host_words)
    expression = f"attach({moved}, {to})"
    if reader.choices:
        return f"sequence(&[{', '.join([*reader.choices, expression])}])"
    return expression


def attaching(previous: Reader) -> Reader:
    """`previous`, and `attach` where it refuses."""

    def read(code: Node, build: Build) -> str:
        fields = dict(code.fields)
        targets = list(build.targets)
        uses, chose = set(build.uses), build.chose_itself
        try:
            expression = previous(code, build)
            code.finish()
            return expression
        except Unsupported:
            code.fields = fields
            build.targets, build.uses, build.chose_itself = targets, uses, chose
            return attach(code, build)

    return read


# -- "return ... to the battlefield attached to ..." ---------------------------------


def return_link(build: Build) -> Json | None:
    """The `Attach` link that says where the card being moved returns."""
    following = build.chain_after
    if not isinstance(following, dict):
        return None
    effect = cast(Json, following).get("effect")
    if not isinstance(effect, dict) or cast(Json, effect).get("type") != "Attach":
        return None
    said = re.search(r"\bto the battlefield attached to\b", build.description, re.I)
    return cast(Json, following) if said else None


def host_filter(link: Json, build: Build) -> tuple[str, object]:
    """The `Filter` of the host a returned card is attached to, and the chain after."""
    node = Node(link, "ability")
    node.expect("kind", "Spell", required=True)
    body = Node(node.take("effect"), "effect")
    body.take("type")
    body.take("selection")
    attachment = body.take("attachment")
    host = body.take("target")
    body.finish()
    if attachment not in (None, {"type": "ParentTarget"}):
        raise refused("another object than the one returned")
    following = node.take("sub_ability")
    node.expect("sub_link", "SequentialSibling")
    for key in ("cost", "duration", "description", "target_prompt", "condition"):
        node.expect(key, None)
    for key in ("optional_targeting", "optional", "forward_result", "sorcery_speed"):
        node.expect(key, False)
    node.finish()
    words = re.findall(
        r"\bto the battlefield attached to ([^.,;]+)", build.description, re.I
    )
    if len(words) != 1:
        raise refused("the sentence does not name one host")
    said = words[0].strip().lower()
    reader = Attaching(build)
    if tag(host) == "ParentTarget" and said == "that creature":
        found = target(host, build)
        objects = found.objects
    elif tag(host) == "SelfRef" or is_aimed(said) or said == "enchanted creature":
        objects = reader.host(host, said)
    else:
        raise refused(f"the host {said!r}")
    return f"Filter::OneOf(&{objects})", following


def returning(previous: Reader) -> Reader:
    def read(code: Node, build: Build) -> str:
        link = return_link(build)
        if link is None:
            return previous(code, build)
        after = build.chain_after
        expression = previous(code, build)
        code.finish()
        build.chain_after = after
        found = CALL.match(expression)
        if found is None:
            raise refused("a return that already says how it arrives")
        put = found["put"] or f"onto_battlefield({found['owned']})"
        host, build.chain_after = host_filter(link, build)
        return f"put_onto_attached(&{put}, &{host})"

    return read


# -- the top or bottom of a library --------------------------------------------------

EITHER_END: re.Pattern[str] = re.compile(
    r"\btheir choice of the top or bottom of (?:their|its owner's) library\b", re.I
)
NTH_OR_BOTTOM: re.Pattern[str] = re.compile(
    r"\bsecond from the top or on the bottom of (?:their|its owner's) library\b", re.I
)


def top_or_bottom(code: Node, build: Build) -> str:
    text = build.description
    subject = affected(code, build, "PutOnTopOrBottom")
    if not subject.objects:
        raise refused("needs objects", "effect:PutOnTopOrBottom.target")
    # The owner of the card chooses, which is what `LibraryPosition` says.
    code.expect("chooser", None)
    top = code.take("top_position")
    if top is None:
        if not EITHER_END.search(text):
            raise refused(
                "the text does not give the owner the choice",
                "effect:PutOnTopOrBottom.wording",
            )
        where = "LibraryPosition::TopOrBottom"
    else:
        position = Node(top, "effect:PutOnTopOrBottom.top_position")
        position.expect("type", "NthFromTop", required=True)
        nth = number(position.take("n"), 2)
        position.finish()
        if nth != 2 or not NTH_OR_BOTTOM.search(text):
            raise refused(
                "another place than the text says",
                "effect:PutOnTopOrBottom.top_position",
            )
        where = f"LibraryPosition::FromTopOrBottom({nth})"
    return targeted(build, subject, f"put_into_library({subject.objects}, {where})")


def chosen_on_resolution(previous: object) -> object:
    """Phase marks an `Attach` to a permanent chosen or targeted as if chosen on
    resolution; `attach` reads which from the sentence."""

    def read(value: object, build: Build, link: Link) -> Wrapper | None:
        if value == "Resolution" and link.effect == "Attach":
            return lambda expression: expression
        return previous(value, build, link)  # type: ignore[operator]

    return read


EFFECTS.readers["Attach"] = attaching(EFFECTS.reader("Attach"))
EFFECTS.readers["ChangeZone"] = returning(EFFECTS.reader("ChangeZone"))
EFFECTS.register("PutOnTopOrBottom", top_or_bottom)
ABILITY_FIELDS.readers["target_choice_timing"] = chosen_on_resolution(  # type: ignore[assignment]
    ABILITY_FIELDS.reader("target_choice_timing")
)

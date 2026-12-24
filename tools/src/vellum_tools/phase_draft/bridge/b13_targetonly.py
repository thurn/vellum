"""More `TargetOnly` heads: a target that the next instruction uses in its own way.

Each shape is one instruction on the target, checked against the sentence that says it,
because Phase drops clauses from these chains. A head of another shape is left to the other
`TARGET_HEADS` readers and to `heads.read_head`.

- "Target player exiles a card from their hand" (or graveyard): that player chooses as the
  ability resolves (CR 608.2d), then the card is exiled. One card only: `Effect::Choose` picks
  one object.
- "Target opponent puts a card from their hand on top of their library": `Effect::PutBack`.
- "Target player exiles all [type] cards from their graveyard".
- "Target player shuffles their graveyard into their library", and "... up to N target cards
  from their graveyard into their library".
- "Target creature and all Auras attached to it": destroyed, exiled or returned at once.
  "Destroy all Auras attached to target land" is the same without the target itself.
- "Its owner shuffles it into their library" (CR 400.3: an object goes to its owner's
  library).
- "Draw a card for each tapped creature target opponent controls".
- "Target creature you control explores" and "it explores" (CR 701.44a).
"""

from __future__ import annotations

import re
from collections.abc import Callable
from typing import cast

from ..build import Build, Target
from ..compose import ability
from ..node import Json, Node, Unsupported, fixed, items, tag
from ..registry import TARGET_HEADS

from ..target_counts import TargetCounts
from ..target_numbers import PARENT_REFERENCE
from ..targets import subtype_filter, target

PARENT = {"type": "ParentTarget"}
SCOPED = {"type": "ScopedPlayer"}
CARD_TYPES = ("Artifact", "Creature", "Enchantment", "Instant", "Land", "Sorcery")
NUMBERS = {1: "a|one", 2: "two", 3: "three", 4: "four", 5: "five", 6: "six"}
ATTACHMENTS = ("Aura", "Equipment")


def reject(why: str) -> Unsupported:
    kind = f"effect:TargetOnly@{why}"
    return Unsupported(f"{kind}: a shape the reader cannot say", kind)


def link(value: object, **allowed: object) -> tuple[Node, object, dict[str, object]]:
    """A plain link of the chain: its effect, the links after it, and the values of the
    fields named in `allowed`, which the shape reads itself."""
    node = Node(value, "sub_ability")
    node.expect("kind", "Spell", required=True)
    for key in ("cost", "duration", "condition", "target_prompt"):
        if key not in allowed:
            node.expect(key, None)
    for key in ("optional", "optional_targeting", "forward_result", "sorcery_speed"):
        node.expect(key, False)
    node.take("description")
    if node.take("sub_link", "SequentialSibling") not in (
        "SequentialSibling",
        "ContinuationStep",
    ):
        raise reject("sub_link")
    effect = Node(node.take("effect"), "effect")
    child = node.take("sub_ability")
    values = {key: node.take(key) for key in allowed}
    for key, value_ in values.items():
        if allowed[key] is not Ellipsis and value_ not in (None, allowed[key]):
            raise reject(key)
    node.finish()
    return effect, child, values


def number(value: object) -> int:
    """A count from one to six, which `shapes` may have written as a plain number."""
    count = value if type(value) is int else fixed(value, 1, 6)
    if count not in NUMBERS:
        raise reject("count")
    return count


def said(build: Build, pattern: str) -> re.Match[str]:
    found = re.search(pattern, build.description, re.IGNORECASE)
    if found is None:
        raise reject("wording")
    return found


def head_of(body: Node, build: Build, player: bool) -> Target:
    """The head's target, added to the ability: a player, or a permanent."""
    chosen = target(body.take("target"), build)
    body.finish()
    wanted = (
        chosen.players == "target_player()" if player else chosen.kind == "Permanent"
    )
    if not chosen.spec or not wanted:
        raise reject("head")
    build.add_target(chosen.spec)
    return chosen


def after(value: object, build: Build) -> tuple[str, ...]:
    """The effects of the links after the shape, which must not refer to its target."""
    if value is None:
        return ()
    words = repr(value)
    if PARENT_REFERENCE.search(words) or "Scoped" in words or "Declared" in words:
        raise reject("later-reference")
    before = len(build.targets)
    drafted = ability(value, build, parent=True)
    if len(build.targets) != before:
        raise reject("later-target")
    return drafted.effects


def card_of(zone: str, owner: object, raw: object) -> list[object]:
    """The card types of a filter for the cards of `zone` that `owner` owns."""
    node = Node(raw, "effect.target")
    node.expect("type", "Typed", required=True)
    node.expect("controller", None)
    types = items(node.take("type_filters"))
    node.expect(
        "properties",
        [{"type": "Owned", "controller": owner}, {"type": "InZone", "zone": zone}],
        required=True,
    )
    node.finish()
    return types


def by_player(effect: Node, player: str) -> None:
    effect.expect("actor", {"Player": {"player": {"type": player}}}, required=True)


def move_flags(effect: Node) -> None:
    for flag in (
        "owner_library",
        "enter_transformed",
        "enter_tapped",
        "enters_attacking",
        "under_your_control",
    ):
        effect.expect(flag, False)


def player_moves(body: Node, build: Build, child: object) -> tuple[str, ...]:
    """A target player moves cards of their own hand or graveyard."""
    effect, following, values = link(
        child, target_choice_timing="Resolution", multi_target=...
    )
    kind = effect.take("type")
    origin = effect.take("origin", None)
    if values["multi_target"] is not None:
        if kind == "ChangeZone" and origin == "Graveyard":
            return graveyard_targets(
                body, build, effect, following, values["multi_target"]
            )
        raise reject("multi_target")
    if kind == "PutAtLibraryPosition":
        said(
            build,
            r"\btarget (?:player|opponent) puts a card from their hand on top of their "
            r"library\b",
        )
        if number(effect.take("count", 1)) != 1:
            raise reject("count")
        effect.expect("position", {"type": "Top"}, required=True)
        if card_of("Hand", "ScopedPlayer", effect.take("target")) != ["Card"]:
            raise reject("filter")
        effect.finish()
        head_of(body, build, player=True)
        return ("put_back(target_player(), 1)", *after(following, build))
    by_player(effect, "ParentTarget")
    destination = effect.take("destination")
    move_flags(effect)
    raw = effect.take("target")
    if kind == "ChangeZone" and destination == "Exile":
        if origin not in ("Hand", "Graveyard"):
            raise reject("origin")
        zone = str(origin)
        said(
            build,
            r"\btarget (?:player|opponent) exiles a card from their "
            rf"{zone.lower()}(?:\.|$| and )",
        )
        if card_of(zone, "ScopedPlayer", raw) != ["Card"]:
            raise reject("filter")
        effect.finish()
        head_of(body, build, player=True)
        return (
            f"choose(target_player(), cards_in(Zone::{zone}, &target_player(), "
            "Filter::Any), Prompt::new(Purpose::Choose).most(1)"
            ".places(Place::Exile, Place::None))",
            "exile(those())",
            *after(following, build),
        )
    if kind == "ChangeZoneAll" and origin == "Graveyard" and destination == "Exile":
        types = card_of("Graveyard", "ScopedPlayer", raw)
        if len(types) != 1 or types[0] not in CARD_TYPES:
            raise reject("filter")
        word = str(types[0])
        said(
            build,
            rf"\btarget player exiles all {word.lower()} cards from their graveyard\b",
        )
        effect.finish()
        head_of(body, build, player=True)
        return (
            "exile(cards_in(Zone::Graveyard, &target_player(), "
            f"Filter::Types(Types::{word.upper()})))",
            *after(following, build),
        )
    if kind == "ChangeZoneAll" and origin == "Graveyard" and destination == "Library":
        said(build, r"\btarget player shuffles their graveyard into their library\b")
        if raw != PARENT:
            raise reject("filter")
        effect.expect("library_shuffle", {"type": "TerminalShuffle"}, required=True)
        effect.finish()
        shuffle, rest, _ = link(following)
        shuffle.expect("type", "Shuffle", required=True)
        shuffle.expect("target", PARENT, required=True)
        shuffle.finish()
        head_of(body, build, player=True)
        return (
            "shuffle_into(target_player(), graveyard_of(&target_player()))",
            *after(rest, build),
        )
    raise reject("player-move")


def graveyard_targets(
    body: Node, build: Build, effect: Node, following: object, multi: object
) -> tuple[str, ...]:
    """ "Target player shuffles up to N target cards from their graveyard into their
    library": the cards are targets that the targeted player owns."""
    by_player(effect, "ParentTarget")
    effect.expect("destination", "Library", required=True)
    effect.expect("library_shuffle", {"type": "TerminalShuffle"}, required=True)
    move_flags(effect)
    raw = effect.take("target")
    effect.finish()
    count = Node(multi, "multi_target")
    count.expect("min", 0)
    most = number(count.take("max"))
    count.finish()
    found = said(
        build,
        r"\btarget player shuffles up to (\w+) target cards? from their graveyard into "
        r"their library\b",
    )
    if found[1].lower() not in NUMBERS[most].split("|"):
        raise reject("count")
    shuffle, rest, _ = link(following)
    shuffle.expect("type", "Shuffle", required=True)
    declared = Node(shuffle.take("target"), "effect.target")
    declared.expect("type", "DeclaredPlayer", required=True)
    group = declared.take("group")
    declared.finish()
    shuffle.finish()
    owner = {"DeclaredPlayer": {"group": group}}
    if card_of("Graveyard", owner, raw) != ["Card"]:
        raise reject("filter")
    head_of(body, build, player=True)
    spec = (
        "TargetSpec::up_to_one(TargetKind::GraveyardCard, Filter::Any)"
        if most == 1
        else f"TargetSpec::up_to({most}, TargetKind::GraveyardCard, Filter::Any)"
    )
    build.add_target(f"{spec}.owned_by_target(0)")
    return ("shuffle_into(target_player(), nth_target(1))", *after(rest, build))


def attachments(raw: object, build: Build) -> tuple[str, str]:
    """The filter of "all Auras [you control] attached to it", and who controls them."""
    node = Node(raw, "effect.target")
    node.expect("type", "Typed", required=True)
    types = items(node.take("type_filters"))
    controller = node.take("controller", None)
    node.expect(
        "properties",
        [{"type": "AttachedTo", "to": {"type": "Host", "filter": PARENT}}],
        required=True,
    )
    node.finish()
    if len(types) != 1 or not isinstance(types[0], dict):
        raise reject("attachment")
    name = cast(Json, types[0]).get("Subtype")
    if name not in ATTACHMENTS or controller not in (None, "You"):
        raise reject("attachment")
    words = "Auras" if name == "Aura" else "Equipment"
    owner = " you control" if controller == "You" else ""
    said(build, rf"\ball {words}{owner} attached to\b")
    return subtype_filter(str(name)), str(controller or "")


def attached(body: Node, build: Build, child: object) -> tuple[str, ...]:
    """The target and what is attached to it, or what is attached to it alone."""
    effect, following, _ = link(child)
    kind = effect.take("type")
    raw = effect.take("target")
    if kind == "DestroyAll":
        verb, word = "destroy", "destroy"
        effect.expect("cant_regenerate", False)
    elif kind == "ChangeZoneAll":
        effect.expect("destination", "Exile", required=True)
        effect.expect("origin", None)
        verb, word = "exile", "exile"
    elif kind == "BounceAll":
        effect.expect("destination", None)
        verb, word = "return_to_hand", "return"
    else:
        raise reject("attached")
    effect.finish()
    said(build, rf"\b{word}\b")
    with_target = tag(raw) == "Or"
    if with_target:
        members = items(Node(raw, "effect.target").fields.get("filters"))
        if len(members) != 2 or members[0] != PARENT:
            raise reject("attached")
        raw = members[1]
    elif kind != "DestroyAll":
        raise reject("attached")
    attachment, controller = attachments(raw, build)
    if not with_target and len(re.findall(r"\btarget\b", build.description)) != 1:
        raise reject("attached")
    head_of(body, build, player=False)
    filter_ = f"Filter::All(&[{attachment}, Filter::AttachedTo(&target())])"
    objects = (
        f"permanents_controlled_by(&you(), {filter_})"
        if controller
        else f"permanents({filter_})"
    )
    if with_target:
        objects = f"Objects::And(&target(), &{objects})"
    return (f"{verb}({objects})", *after(following, build))


def owner_shuffles(body: Node, build: Build, child: object) -> tuple[str, ...]:
    effect, following, _ = link(child)
    effect.expect("type", "ChangeZoneAll", required=True)
    effect.expect("origin", None)
    effect.expect("destination", "Library", required=True)
    effect.expect("target", PARENT, required=True)
    effect.expect("library_shuffle", {"type": "TerminalShuffle"}, required=True)
    if "actor" in effect.fields:
        by_player(effect, "ParentTargetOwner")
    effect.finish()
    said(
        build,
        r"\b(?:its owner shuffles it|the owner of target [^.,]+ shuffles it) into their "
        r"library\b",
    )
    shuffle, rest, values = link(following, player_scope=...)
    shuffle.expect("type", "Shuffle", required=True)
    shuffle.expect("target", SCOPED, required=True)
    shuffle.finish()
    scope = Node(values["player_scope"], "player_scope")
    scope.expect("type", "TrackedSetPossessor", required=True)
    scope.expect("relation", {"type": "All"}, required=True)
    scope.expect("possession", "Owner", required=True)
    scope.expect("filter", {"type": "Any"}, required=True)
    scope.expect("caused_by", "OwnerLibraryShuffleSubject", required=True)
    scope.finish()
    head_of(body, build, player=False)
    effects = ("shuffle_into(owner_of(target()), target())",)
    if rest is None:
        return effects
    # "... then draws two cards": the owner again.
    draw, last, _ = link(rest, condition={"type": "HasObjectTarget"})
    draw.expect("type", "Draw", required=True)
    draw.expect("target", SCOPED, required=True)
    count = number(draw.take("count", 1))
    draw.finish()
    said(build, rf"\bthen draws (?:{NUMBERS[count]}) cards?\b")
    if last is not None:
        raise reject("later-reference")
    return (*effects, f"draw(owner_of(target()), {count})")


def explores(body: Node, build: Build, child: object) -> tuple[str, ...]:
    effect, following, _ = link(child)
    effect.expect("type", "Explore", required=True)
    effect.finish()
    if body.fields.get("target") == {"type": "TriggeringSource"}:
        said(build, r", it explores\b")
        subject = target(body.take("target"), build)
        body.finish()
        if not subject.objects:
            raise reject("head")
        return (f"explore({subject.objects})", *after(following, build))
    said(build, r"\btarget [^.]*?\bexplores\b")
    head_of(body, build, player=False)
    return ("explore(target())", *after(following, build))


def draws_for_theirs(body: Node, build: Build, child: object) -> tuple[str, ...]:
    """ "Draw a card for each tapped creature target opponent controls"."""
    effect, following, _ = link(child)
    effect.expect("type", "Draw", required=True)
    effect.expect("target", {"type": "Controller"})
    count = Node(effect.take("count"), "effect.count")
    effect.finish()
    count.expect("type", "Ref", required=True)
    qty = Node(count.take("qty"), "effect.count.qty")
    count.finish()
    qty.expect("type", "ObjectCount", required=True)
    qty.expect(
        "filter",
        {
            "type": "Typed",
            "type_filters": ["Creature"],
            "controller": "TargetOpponent",
            "properties": [{"type": "Tapped"}],
        },
        required=True,
    )
    qty.finish()
    said(build, r"\bdraw a card for each tapped creature target opponent controls\b")
    head_of(body, build, player=True)
    return (
        "Effect::Draw { player: you(), count: Amount::Count(&permanents_controlled_by("
        "&target_player(), Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Tapped]))) }",
        *after(following, build),
    )


Shape = Callable[[Node, Build, object], "tuple[str, ...]"]


def shape_of(child: Json) -> Shape | None:
    """The reader of the chain's first link, if it has one of this module's shapes."""
    effect = child.get("effect")
    if not isinstance(effect, dict):
        return None
    kind = tag(effect)
    subject = effect.get("target")
    text = repr(subject)
    if "'AttachedTo'" in text and kind in ("DestroyAll", "ChangeZoneAll", "BounceAll"):
        return attached
    if kind == "Explore":
        return explores
    if kind == "Draw" and "'TargetOpponent'" in repr(effect.get("count")):
        return draws_for_theirs
    if kind == "ChangeZoneAll" and effect.get("destination") == "Library":
        if subject == PARENT and effect.get("origin") is None:
            return owner_shuffles
    if (
        kind in ("ChangeZone", "ChangeZoneAll", "PutAtLibraryPosition")
        and child.get("target_choice_timing") == "Resolution"
    ) or (kind == "ChangeZone" and "actor" in effect):
        if "'ScopedPlayer'" in text or "'DeclaredPlayer'" in text or subject == PARENT:
            return player_moves
    return None


def leading_target(
    body: Node,
    build: Build,
    child: object,
    duration: object,
    up_to: TargetCounts | None,
    optional: bool,
    test: str,
) -> tuple[str, ...] | None:
    """The effects of a head and its chain, or None to leave it to the other readers."""
    if not isinstance(child, dict) or duration is not None or up_to or test or optional:
        return None
    shape = shape_of(child)
    if shape is None:
        return None
    body.take("type")
    return shape(body, build, child)


TARGET_HEADS.add(leading_target)

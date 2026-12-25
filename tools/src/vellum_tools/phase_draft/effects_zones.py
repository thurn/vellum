"""Effects that act on zones and objects: sacrifice, tap, untap, attach, shuffle, discard,
mill, scry, surveil and putting a card into a library.

Each reader handles one Phase node. A search, and a move whose origin is a zone other than
the battlefield, is several Phase nodes that `compose` folds, so neither is read here.
"""

from __future__ import annotations

import re

from .amounts import amount
from .build import Build, Target, put_onto
from .effects import affected, targeted
from .node import Node, Unsupported, fixed, items, node_kind, number
from .registry import (
    DURATIONS,
    EFFECTS,
    PERMISSION_DURATIONS,
    SACRIFICERS,
    Reader,
    duration_key,
)
from .targets import STACK, filter_of, target, typed_filters

# The "this Equipment" an attach effect moves is not a field of the Phase node, so the
# reader accepts only the wordings that name it.
ATTACHES_THIS: re.Pattern[str] = re.compile(
    r"^(When this \w+ enters(?: the battlefield)?, attach it to target |"
    r"Attach this \w+ to target )"
)
PLAYER_COUNTS = {
    "Discard": ("discard", "Discard"),
    "Mill": ("mill", "Mill"),
    "Scry": ("scry", "Scry"),
    "Surveil": ("surveil", "Surveil"),
}


def count_of(value: object, build: Build) -> tuple[int | None, str]:
    """A count as a number when it is fixed (Phase writes some as a bare integer), and as
    an `Amount` expression otherwise."""
    if type(value) is int:
        return number(value), f"Amount::Fixed({value})"
    node = value if isinstance(value, dict) else {}
    if node.get("type") == "Fixed":
        return fixed(value), f"Amount::Fixed({fixed(value)})"
    return None, amount(value, build)


def player_count(kind: str) -> Reader:
    builder: str = PLAYER_COUNTS[kind][0]
    variant: str = PLAYER_COUNTS[kind][1]

    def read(code: Node, build: Build) -> str:
        subject = affected(code, build, kind)
        if not subject.players:
            raise Unsupported(
                f"effect.target: {kind} needs a player", code.field_kind("target")
            )
        if kind == "Mill":
            code.expect("destination", "Graveyard")
        random = False
        up_to = False
        if kind == "Discard":
            code.expect("filter", None)
            code.expect("self_ref", False)
            code.expect("unless_filter", None)
            random = bool(code.take("random", False))
            up_to = bool(code.take("up_to", False))
            if random and up_to:
                raise Unsupported(
                    "effect.up_to: unsupported with random", code.field_kind("up_to")
                )
        number_, expression = count_of(code.take("count"), build)
        if random:
            result = f"discard_at_random({subject.players}, {expression})"
        elif up_to:
            if number_ is None:
                raise Unsupported(
                    "effect.count: up to a variable count", code.field_kind("count")
                )
            result = f"discard_up_to({subject.players}, {number_})"
        elif number_ is None:
            result = f"Effect::{variant} {{ player: {subject.players}, count: {expression} }}"
        else:
            result = f"{builder}({subject.players}, {number_})"
        return targeted(build, subject, result)

    return read


def sacrifice(code: Node, build: Build) -> str:
    """ "Sacrifice [this]" or "[player] sacrifices [count] [permanents] of their choice". A
    `Typed` target here is a filter the sacrificing player chooses from, never a target.
    """
    scope = build.scope
    if scope.duration is not None:
        raise Unsupported(
            "ability.duration: unsupported on Sacrifice", "ability.duration"
        )
    count = (
        number(code.take("count"), 1) if type(code.fields.get("count")) is int else None
    )
    if count is None:
        count = fixed(code.take("count"), 1)
    value = code.take("target")
    # The bridge module is imported when a translation runs, as it imports this package.
    from .bridge.b13_sacfilter import sacrifice_another_or_either

    widened = sacrifice_another_or_either(value, count, build)
    if widened is not None:
        return widened
    chosen = Node(value, "target")
    kind = chosen.take("type")
    if kind == "SelfRef" and count == 1 and not scope.all_players:
        chosen.finish()
        return "sacrifice(this())"
    if (
        kind == "ParentTarget"
        and build.unless_pay
        and not build.targets
        and count == 1
        and not scope.all_players
    ):
        # "When this enters, sacrifice it unless you pay {1}": the trigger reader checked the
        # wording, so "it" is the permanent with the ability.
        chosen.finish()
        return "sacrifice(this())"
    if kind != "Typed":
        raise Unsupported(
            f"target.type: unsupported value {kind!r} for Sacrifice",
            node_kind("target", kind),
        )
    properties = items(chosen.fields.get("properties", []))
    if STACK in properties or any(
        isinstance(item, dict) and item.get("type") in ("Another", "InZone")
        for item in properties
    ):
        raise Unsupported(
            "target.properties: unsupported on Sacrifice", "effect:Sacrifice.properties"
        )
    controller = chosen.take("controller")
    if controller is not None and scope.all_players:
        raise Unsupported(
            "target.controller: unsupported with player_scope on Sacrifice",
            "effect:Sacrifice.controller",
        )
    filter_ = filter_of(chosen, build)
    if controller is not None:
        players = SACRIFICERS.reader(controller)(build, count)
    else:
        players = scope.all_players or "you()"
    return f"sacrifice_chosen({players}, {filter_}, {count})"


HAND_CHOICE: re.Pattern[str] = re.compile(
    r"\bput an? [^.]*? card from your hand onto the battlefield", re.IGNORECASE
)
# What `typed_filters` adds for "from your hand"; `cards_in` says both itself.
HAND_FILTERS = ("Filter::Whose(&Players::You)", "Filter::InZone(Zone::Hand)")


def from_hand(code: Node, build: Build) -> str:
    """ "You may put a [type] card from your hand onto the battlefield". Phase writes the
    chosen card as a `Typed` target in `Hand`, but the text names no target (CR 115.1), so
    it is a choice made on resolution, not a target. The tapped and attacking flags are read
    only where the text says "tapped" and "tapped and attacking"."""
    text = build.description
    if re.search(r"\btarget\b", text, re.IGNORECASE):
        raise Unsupported(
            "effect.target: a targeted move from the hand", code.field_kind("target")
        )
    scope = build.scope
    if scope.duration is not None or scope.all_players or scope.up_to:
        raise Unsupported(
            "ability.duration: unsupported on a move from the hand",
            "effect:ChangeZone.hand_scope",
        )
    if not build.optional or not HAND_CHOICE.search(text):
        raise Unsupported(
            "effect.optional: only an optional choice of one card from the hand",
            code.field_kind("optional"),
        )
    code.expect("origin", "Hand", required=True)
    code.expect("destination", "Battlefield", required=True)
    for flag in ("owner_library", "enter_transformed", "under_your_control"):
        code.expect(flag, False)
    tapped = bool(code.take("enter_tapped", False))
    attacking = bool(code.take("enters_attacking", False))
    if attacking and "tapped and attacking" not in text:
        raise Unsupported(
            "effect.enters_attacking: the text does not say tapped and attacking",
            code.field_kind("enters_attacking"),
        )
    if tapped != bool(re.search(r"\btapped\b", text)):
        raise Unsupported(
            "effect.enter_tapped: the text and the flag disagree",
            code.field_kind("enter_tapped"),
        )
    chosen = Node(code.take("target"), "target")
    chosen.expect("type", "Typed", required=True)
    if chosen.fields.get("controller") != "You":
        raise Unsupported(
            "target.controller: expected your hand", "effect:ChangeZone.controller"
        )
    _, filters = typed_filters(chosen, build)
    chosen.finish()
    filters = [f for f in filters if f not in HAND_FILTERS]
    filter_ = (
        f"Filter::All(&[{', '.join(filters)}])"
        if len(filters) > 1
        else (filters[0] if filters else "Filter::Any")
    )
    entering = ""
    if attacking:
        build.uses.add("use vellum_card::Defenders;")
        entering = "Some(Attacking::Players(Defenders::EachOpponent))"
    build.chose_itself = True
    put = put_onto(build, "those()", tapped=tapped, attacking=entering)
    return (
        "sequence(&[may_choose_hidden(you(), "
        f"cards_in(Zone::Hand, &you(), {filter_}), "
        "Prompt::new(Purpose::Look).most(1).places(Place::Battlefield, Place::None)), "
        f"{put}])"
    )


def object_action(kind: str) -> Reader:
    def read(code: Node, build: Build) -> str:
        subject = affected(code, build, kind)
        if not subject.objects:
            raise Unsupported(
                f"effect.target: {kind} needs objects", code.field_kind("target")
            )
        return targeted(build, subject, f"Effect::{kind}({subject.objects})")

    return read


def attach(code: Node, build: Build) -> str:
    if not ATTACHES_THIS.match(build.description):
        raise Unsupported(
            "effect.target: the attached object is not in the node",
            code.field_kind("attached"),
        )
    subject = affected(code, build, "Attach")
    if not subject.objects or subject.kind != "Permanent":
        raise Unsupported(
            "effect.target: Attach needs a permanent", code.field_kind("target")
        )
    return targeted(build, subject, f"attach(this(), {subject.objects})")


def shuffle(code: Node, build: Build) -> str:
    subject = affected(code, build, "Shuffle")
    if not subject.players:
        raise Unsupported(
            "effect.target: Shuffle needs a player", code.field_kind("target")
        )
    return targeted(build, subject, f"shuffle({subject.players})")


def put_at_library_position(code: Node, build: Build) -> str:
    subject = affected(code, build, "PutAtLibraryPosition")
    if not subject.objects:
        raise Unsupported(
            "effect.target: PutAtLibraryPosition needs objects",
            code.field_kind("target"),
        )
    position = Node(code.take("position"), "position")
    kind = position.take("type")
    if kind in ("Top", "Bottom"):
        where = f"LibraryPosition::{kind}"
    elif kind == "NthFromTop":
        where = f"LibraryPosition::FromTop({number(position.take('n'), 2)})"
    else:
        raise Unsupported(
            f"position.type: unsupported value {kind!r}", node_kind("position", kind)
        )
    position.finish()
    return targeted(build, subject, f"put_into_library({subject.objects}, {where})")


# The players of a `RevealTop`, by Phase's tag of the player. `Player` is "target player"; a
# typed opponent is "each opponent" or "target opponent", which the tag does not tell apart.
REVEAL_PLAYERS = ("Controller", "Player", "TriggeringPlayer", "DefendingPlayer")


def reveal_top(code: Node, build: Build) -> str:
    """ "[Player] reveals the top [N] card(s) of their library." The revealed cards are what
    a later `ParentTarget` names (`those()`, see `b1_damage_trigger.untargeted_parent`).
    """
    node = Node(code.take("player"), "player")
    kind = node.take("type")
    if kind not in REVEAL_PLAYERS:
        raise Unsupported(
            f"effect.player: unsupported value {kind!r} for RevealTop",
            f"RevealTop.player:{kind}",
        )
    if kind == "DefendingPlayer":
        # Vellum's `defending_player()` is the defender of the attack that triggered.
        if build.trigger_mode != "Attacks":
            raise Unsupported(
                "effect.player: a defending player outside an attack trigger",
                "RevealTop.player:DefendingPlayer",
            )
        subject = Target(players="defending_player()")
    else:
        subject = target({"type": kind}, build)
        if not subject.players:
            raise Unsupported(
                "effect.player: RevealTop needs a player", "RevealTop.player"
            )
    node.finish()
    number_, expression = count_of(code.take("count"), build)
    if number_ is not None and number_ <= 20:
        cards = f"top_of_library(&{subject.players}, {number_})"
    elif number_ is None:
        cards = f"top_of_library_amount(&{subject.players}, &{expression})"
    else:
        raise Unsupported("effect.count: more than 20 cards", "RevealTop.count")
    return targeted(build, subject, f"reveal({cards})")


def cast_from_zone(code: Node, build: Build) -> str:
    """ "You may play those cards this turn", after an effect that exiled cards. Phase writes
    the cards as `ParentTarget`. Every other target is Phase's `Any` or a typed filter that
    drops the zone and the card filter of the text, so it is rejected."""
    chosen = Node(code.take("target"), "target")
    kind = chosen.take("type")
    chosen.finish()
    if kind != "ParentTarget":
        raise Unsupported(
            f"effect.target: CastFromZone of {kind!r}", f"effect:CastFromZone@{kind}"
        )
    if not build.links or build.links[-1][0] != "ExileTop":
        raise Unsupported(
            "effect.target: ParentTarget that no exile before it names",
            "effect:CastFromZone@ParentTarget",
        )
    mode = code.take("mode")
    free = code.take("without_paying_mana_cost")
    if mode not in ("Cast", "Play") or type(free) is not bool:
        raise Unsupported(
            f"effect.mode: unsupported value {mode!r}", "CastFromZone.mode"
        )
    duration = build.scope.duration
    if duration is None or duration_key(duration) not in DURATIONS:
        raise Unsupported(
            "ability.duration: CastFromZone needs an end of turn permission",
            "CastFromZone.duration",
        )
    until = DURATIONS.reader(duration_key(duration))(duration, build)
    terms = "CastTerms::PLAIN"
    if mode == "Play":
        terms += ".played()"
    if free:
        terms += ".free()"
    if mode == "Play":
        terms += ".worded_this_turn()"
    return f"permit_cast(you(), those(), {until}, {terms})"


# "Until end of turn, you may play that card", the words Phase's `PlayFromExile` stands for.
PLAY_THOSE: re.Pattern[str] = re.compile(
    r"\byou may play (?:that|those|it|them)\b", re.I
)
PLAY_UNTIL: re.Pattern[str] = re.compile(
    r"\buntil (?:the )?end of (?:the )?turn\b", re.I
)
# Words of a play permission that `CastTerms::PLAIN.played()` does not say. "Next" is read
# only by a reader of `PERMISSION_DURATIONS`, which checks the words of its own duration.
PLAY_OTHER: re.Pattern[str] = re.compile(
    r"without paying|any type|any color|\bspend\b|\binstead\b", re.I
)
PLAY_NEXT: re.Pattern[str] = re.compile(r"\bnext\b", re.I)
# The end the permission must name, since Phase writes `UntilEndOfTurn` for longer ones too
# ("until your next end step").
PLAY_THIS_TURN: re.Pattern[str] = re.compile(
    r"\buntil (?:the )?end of (?:the )?turn\b|\bthis turn\b", re.I
)


def grant_casting_permission(code: Node, build: Build) -> str:
    """ "Exile the top card of your library. Until end of turn, you may play that card."
    Phase writes the permission as `PlayFromExile` with `Any` for its target, which only
    the exile before it can name, so any other link before it is rejected. A permission
    that lasts longer is read by its duration's reader in `PERMISSION_DURATIONS`."""
    permission = Node(code.take("permission"), "permission")
    kind = permission.take("type")
    if kind != "PlayFromExile":
        raise Unsupported(
            f"effect.permission: unsupported value {kind!r}",
            f"GrantCastingPermission.permission@{kind}",
        )
    until = permission.take("duration")
    if until != "UntilEndOfTurn" and until not in PERMISSION_DURATIONS:
        raise Unsupported(
            f"permission.duration: unsupported value {until!r}",
            "GrantCastingPermission.duration",
        )
    permission.expect("granted_to", 0)
    permission.finish()
    chosen = Node(code.take("target"), "target")
    target_kind = chosen.take("type")
    chosen.finish()
    if target_kind != "Any" or not build.links or build.links[-1][0] != "ExileTop":
        raise Unsupported(
            "effect.target: a permission whose cards no exile before it names",
            "GrantCastingPermission.target",
        )
    if build.scope.duration not in (None, until):
        raise Unsupported(
            "ability.duration: GrantCastingPermission",
            "GrantCastingPermission.duration",
        )
    if not PLAY_THOSE.search(build.description) or PLAY_OTHER.search(build.description):
        raise Unsupported(
            "effect: the sentence is not a plain permission to play the exiled cards",
            "GrantCastingPermission.wording",
        )
    if until != "UntilEndOfTurn":
        duration = PERMISSION_DURATIONS.reader(until)(until, build)
        return f"permit_cast(you(), those(), {duration}, CastTerms::PLAIN.played())"
    if not PLAY_THIS_TURN.search(build.description) or PLAY_NEXT.search(
        build.description
    ):
        raise Unsupported(
            "effect: the sentence is not a plain permission to play the exiled cards",
            "GrantCastingPermission.wording",
        )
    terms = "CastTerms::PLAIN.played()"
    # "Until end of turn, you may play that card" and "you may play that card this turn" are
    # the same permission in other words, which the flag records.
    if not PLAY_UNTIL.search(build.description):
        terms += ".worded_this_turn()"
    return f"permit_cast(you(), those(), Duration::EndOfTurn, {terms})"


EFFECTS.register("RevealTop", reveal_top)
EFFECTS.register("GrantCastingPermission", grant_casting_permission)
EFFECTS.register("CastFromZone", cast_from_zone)
for _kind in PLAYER_COUNTS:
    EFFECTS.register(_kind, player_count(_kind))
for _kind, _reader in (
    ("Sacrifice", sacrifice),
    ("Tap", object_action("Tap")),
    ("Untap", object_action("Untap")),
    ("Attach", attach),
    ("Shuffle", shuffle),
    ("PutAtLibraryPosition", put_at_library_position),
):
    EFFECTS.register(_kind, _reader)

"""How a card enters after a search, a return or a move from a hand.

The fields of `PutOnto` say these, so this module reads them around the readers of the
moves themselves. A move that another reader takes is left to it, and only a move that it
refuses is read again here:

- "under your control", which Phase writes as `enters_under`, and "tapped" and "with a
  [kind] counter on it", which are added to the instruction the other reader writes.
- "It's a Demon in addition to its other types", a later link that Phase marks
  `entry_onset: "WithEntry"`. The permanent enters with it (CR 614.12), so it is part of
  the move, and a token's quoted ability is part of the token.
- "Put any number of creature cards from your hand onto the battlefield" and "shuffle a
  card from your hand into your library", which are choices made on resolution.
- "Target land becomes an Island until end of turn."
"""

from __future__ import annotations

import re
from collections.abc import Callable
from typing import cast

from ..build import Build
from ..node import Json, Node, Unsupported, items, tag
from ..registry import (
    EFFECT_CHOICES,
    EFFECTS,
    MODIFICATIONS,
    TARGET_SETS,
    Reader,
)
from ..statics import modifications, union
from ..target_counts import TargetCounts
from ..targets import typed_filters
from . import b2_chosen, b13_choice

SetCounts = Callable[[Build, int, TargetCounts], None]
ENTRY = "ability.entry_onset@entering"
NUMBERS = {"a": 1, "an": 1, "one": 1, "two": 2, "three": 3, "four": 4, "five": 5}
# The entries of Phase's `enter_with_counters` that are read, and the words for each.
COUNTERS = {
    "P1P1": ("CounterKind::PlusOne", r"\+1/\+1"),
    "M1M1": ("CounterKind::MinusOne", r"-1/-1"),
    "finality": ("CounterKind::Finality", "finality"),
    "flying": ("CounterKind::Flying", "flying"),
}
MOVED = ("ParentTarget", "TrackedSet", "SelfRef", "TriggeringSource")
CALL = re.compile(r"\b(put_onto_battlefield|return_to_battlefield)\(")
FULL_FIELDS = ("tapped: false", "counters: &[]", "changed: &[]")


def refused(why: str, what: str) -> Unsupported:
    return Unsupported(f"entry: {why}", what)


def snapshot(build: Build) -> Json:
    return {
        key: value.copy() if isinstance(value, (list, set, dict)) else value
        for key, value in vars(build).items()
    }


def restore(build: Build, saved: Json) -> None:
    for key, value in saved.items():
        setattr(build, key, value)


# -- the link that says what the permanent is as it enters ---------------------------


def onset_link(build: Build) -> Json | None:
    following = build.chain_after
    if isinstance(following, dict) and following.get("entry_onset") == "WithEntry":
        return cast(Json, following)
    return None


def onset_static(link: Json) -> tuple[Json, object]:
    """The one static ability of the `WithEntry` link and the chain after the link."""
    node = Node(link, "ability")
    node.expect("kind", "Spell", required=True)
    node.take("entry_onset")
    body = Node(node.take("effect"), "effect")
    body.expect("type", "GenericEffect", required=True)
    statics = items(body.take("static_abilities"))
    duration = body.take("duration")
    target = body.take("target")
    body.finish()
    if len(statics) != 1 or node.take("duration") not in (None, duration):
        raise refused("the continuous effect", ENTRY)
    if duration not in (None, "Permanent"):
        raise refused(f"a duration {duration!r}", ENTRY)
    following = node.take("sub_ability")
    node.expect("sub_link", "SequentialSibling")
    for key in ("cost", "description", "target_prompt", "condition"):
        node.expect(key, None)
    for key in ("optional_targeting", "optional", "forward_result", "sorcery_speed"):
        node.expect(key, False)
    node.finish()
    static = Node(statics[0], "generic static")
    static.expect("mode", "Continuous", required=True)
    affected = static.take("affected")
    if target not in (None, affected) and affected != {"type": "ParentTarget"}:
        raise refused("two different objects", ENTRY)
    for key in ("condition", "affected_zone", "effect_zone"):
        static.expect(key, None)
    static.expect("active_zones", [])
    static.expect("characteristic_defining", False)
    static.take("description")
    found = {"affected": affected, "modifications": static.take("modifications")}
    static.finish()
    return found, following


def entering_changes(link: Json, moved: object, build: Build) -> tuple[list[str], object]:
    """The modifications a moved card enters with, and the chain after the link."""
    static, following = onset_static(link)
    subject = tag(static["affected"])
    if subject not in MOVED:
        raise refused(f"a change to {subject}", ENTRY)
    if subject == "SelfRef" and not (
        tag(moved) == "SelfRef"
        or (
            tag(moved) == "TriggeringSource"
            and tag(build.trigger_card) == "SelfRef"
        )
    ):
        raise refused("this permanent, which did not move", ENTRY)
    parts = modifications(items(static["modifications"]), build, build.description)
    if not parts or any("grant(" in part for part in parts):
        raise refused("the changes", ENTRY)
    return parts, following


def with_token_ability(previous: Reader) -> Reader:
    """ "Create a token. It has "..."": Phase writes the quoted ability as a later link,
    which is the token's own ability, so it is read as part of the token."""

    def read(code: Node, build: Build) -> str:
        link = onset_link(build)
        if link is None:
            return previous(code, build)
        static, following = onset_static(link)
        granted = items(static["modifications"])
        if tag(static["affected"]) != "LastCreated" or any(
            tag(entry) not in ("GrantAbility", "GrantTrigger") for entry in granted
        ):
            raise refused("a change to a token", ENTRY)
        code.fields["static_abilities"] = [
            *items(code.fields.get("static_abilities", [])),
            {
                "mode": "Continuous",
                "affected": {"type": "SelfRef"},
                "modifications": granted,
                "condition": None,
                "affected_zone": None,
                "effect_zone": None,
                "active_zones": [],
                "characteristic_defining": False,
                "description": None,
            },
        ]
        build.chain_after = following
        return previous(code, build)

    return read


# -- adding to the instruction another reader writes ---------------------------------


def arrival_counters(entries: object, build: Build) -> list[str]:
    said = build.description
    counters: list[str] = []
    for entry in items(entries):
        pair = items(entry)
        if len(pair) != 2 or str(pair[0]) not in COUNTERS:
            raise refused("the counters", "effect.enter_with_counters")
        count = Node(pair[1], "effect.enter_with_counters")
        count.expect("type", "Fixed", required=True)
        number = count.take("value")
        count.finish()
        kind, words = COUNTERS[str(pair[0])]
        written = re.findall(rf"\b(\w+) (?:additional )?{words} counters?", said)
        if number not in [NUMBERS.get(word.lower()) for word in written]:
            raise refused(
                "the text does not say the counters", "effect.enter_with_counters"
            )
        counters.append(f"({kind}, Amount::Fixed({number}))")
    return counters


def closing(text: str, start: int) -> int:
    """The index of the bracket that closes the one before `start`."""
    depth = 1
    for index in range(start, len(text)):
        depth += {"(": 1, ")": -1}.get(text[index], 0)
        if not depth:
            return index
    raise refused("an unbalanced instruction", ENTRY)


def arriving(
    expression: str,
    build: Build,
    under: bool,
    tapped: bool,
    counters: list[str],
    changes: list[str],
) -> str:
    """`expression` with its one move to the battlefield saying how the card arrives."""
    if not (under or tapped or counters or changes):
        return expression
    calls = list(CALL.finditer(expression))
    if len(calls) != 1:
        raise refused("no one move to the battlefield", ENTRY)
    call = calls[0]
    end = closing(expression, call.end())
    inside = expression[call.end() : end]
    added = []
    if tapped:
        added.append("tapped: true")
    if counters:
        added.append(f"counters: &[{', '.join(counters)}]")
    if changes:
        added.append(f"changed: &[{', '.join(changes)}]")
    if call[1] == "return_to_battlefield":
        inside = f"&onto_battlefield({inside})"
    if inside.startswith("&onto_battlefield("):
        if under:
            objects = inside.removeprefix("&onto_battlefield(")[:-1]
            inside = f"&onto_battlefield_under({objects}, you())"
        if not added:
            return (
                f"{expression[: call.start()]}put_onto_battlefield({inside})"
                f"{expression[end + 1 :]}"
            )
        inside = f"&PutOnto {{ {', '.join(added)}, ..{inside[1:]} }}"
    elif under:
        raise refused("a move that already says who controls", ENTRY)
    elif all(field in inside for field in FULL_FIELDS):
        for field in added:
            name = field.split(":")[0]
            old = next(f for f in FULL_FIELDS if f.startswith(f"{name}:"))
            inside = inside.replace(old, field)
    else:
        raise refused("a move that already says how it arrives", ENTRY)
    build.uses.add("use vellum_card::PutOnto;")
    return (
        f"{expression[: call.start()]}put_onto_battlefield({inside})"
        f"{expression[end + 1 :]}"
    )


def battlefield_move(
    previous: Reader, code: Node, build: Build, *, told: bool
) -> str:
    """A move to the battlefield with what `previous` does not read taken off it, and
    added to what it writes. With `told`, `previous` is told "under your control" in the
    field it reads; without it, that is added to what it writes."""
    code.expect("destination", "Battlefield", required=True)
    code.fields["destination"] = "Battlefield"
    link = onset_link(build)
    under = code.take("enters_under")
    if under not in (None, "You"):
        raise refused(f"under {under}", "effect.enters_under")
    said = re.search(r"\bunder your control\b", build.description) is not None
    if under == "You" and not said:
        raise refused("the text does not say whose", "effect.enters_under")
    if under == "You" and told:
        code.fields["under_your_control"] = True
    tapped = code.take("enter_tapped", False)
    if type(tapped) is not bool or (
        tapped and not re.search(r"\btapped\b", build.description)
    ):
        raise refused("the text does not say tapped", "effect.enter_tapped")
    counters = arrival_counters(code.take("enter_with_counters", []), build)
    changes: list[str] = []
    if link is not None:
        changes, build.chain_after = entering_changes(
            link, code.fields.get("target"), build
        )
    if not (under or tapped or counters or changes):
        raise refused("nothing to add", ENTRY)
    after = build.chain_after
    expression = previous(code, build)
    code.finish()
    build.chain_after = after
    return arriving(
        expression, build, under == "You" and not told, tapped, counters, changes
    )


# -- choices from a hand -------------------------------------------------------------

ONE_FROM_HAND = re.compile(
    r"\bput an? [^.]*?\bcard\b[^.]*? from your hand onto the battlefield", re.I
)
MANY_FROM_HAND = re.compile(
    r"\bput (?:any number of|up to (?P<most>\w+)) [^.]*?\bcards? from your hand "
    r"onto the battlefield",
    re.I,
)
SHUFFLED = re.compile(r"\bshuffle a card from your hand into your library\b", re.I)
HAND_FILTERS = ("Filter::Whose(&Players::You)", "Filter::InZone(Zone::Hand)")


def hand_filter(value: object, build: Build) -> str:
    chosen = Node(value, "target")
    chosen.expect("type", "Typed", required=True)
    if chosen.fields.get("controller") != "You":
        raise refused("not your hand", "effect:ChangeZone.controller")
    _, filters = typed_filters(chosen, build)
    chosen.finish()
    filters = [f for f in filters if f not in HAND_FILTERS]
    if len(filters) > 1:
        return f"Filter::All(&[{', '.join(filters)}])"
    return filters[0] if filters else "Filter::Any"


def hand_scope(code: Node, build: Build) -> None:
    scope = build.scope
    if scope.duration is not None or scope.all_players:
        raise refused("a duration or each player", "effect:ChangeZone.hand_scope")
    if re.search(r"\btarget\b", build.description, re.I):
        raise refused("a targeted move from a hand", "effect.target")
    code.expect("origin", "Hand", required=True)
    for flag in ("owner_library", "enter_transformed", "under_your_control"):
        code.expect(flag, False)


def from_hand(code: Node, build: Build) -> str:
    text = build.description
    hand_scope(code, build)
    code.expect("destination", "Battlefield", required=True)
    several = code.take("up_to", False) is True
    many = MANY_FROM_HAND.search(text)
    if several:
        if many is None:
            raise refused("the text does not say how many", "effect.up_to")
        word = many["most"]
        if word is None:
            pick = "any_number()"
            build.hand_most = None
        elif word.lower() in NUMBERS:
            pick = f"most({NUMBERS[word.lower()]})"
            build.hand_most = NUMBERS[word.lower()]
        else:
            raise refused("an unread number", "effect.up_to")
    elif build.optional and ONE_FROM_HAND.search(text) and not build.scope.up_to:
        pick = "most(1)"
    else:
        raise refused("only a choice of cards from the hand", "effect.optional")
    tapped = bool(code.take("enter_tapped", False))
    attacking = bool(code.take("enters_attacking", False))
    if attacking and "tapped and attacking" not in text:
        raise refused("not said to attack", "effect.enters_attacking")
    if tapped != bool(re.search(r"\bonto the battlefield tapped\b", text)):
        raise refused("the text and the flag disagree", "effect.enter_tapped")
    filter_ = hand_filter(code.take("target"), build)
    changes = "{ tapped: true" if tapped else "{"
    if attacking:
        build.uses.add("use vellum_card::Defenders;")
        changes += ", attacking: Some(Attacking::Players(Defenders::EachOpponent))"
    build.chose_itself = True
    put = "put_onto_battlefield(&onto_battlefield(those()))"
    if tapped or attacking:
        build.uses.add("use vellum_card::PutOnto;")
        put = (
            f"put_onto_battlefield(&PutOnto {changes}, ..onto_battlefield(those()) }})"
        )
    return (
        "sequence(&[may_choose_hidden(you(), "
        f"cards_in(Zone::Hand, &you(), {filter_}), "
        f"Prompt::new(Purpose::Look).{pick}.places(Place::Battlefield, Place::None)), "
        f"{put}])"
    )


def shuffled_from_hand(code: Node, build: Build) -> str:
    """ "Shuffle a card from your hand into your library": Phase writes the move and the
    shuffle as two links."""
    if not SHUFFLED.search(build.description) or build.optional:
        raise refused("not one card shuffled away", "effect:ChangeZone.shuffle")
    hand_scope(code, build)
    code.expect("destination", "Library", required=True)
    for flag in ("enter_tapped", "enters_attacking"):
        code.expect(flag, False)
    filter_ = hand_filter(code.take("target"), build)
    following = Node(build.chain_after, "ability")
    following.expect("kind", "Spell", required=True)
    following.expect(
        "effect", {"type": "Shuffle", "target": {"type": "Controller"}}, required=True
    )
    build.chain_after = following.take("sub_ability")
    following.expect("sub_link", "SequentialSibling")
    for key in ("cost", "duration", "description", "target_prompt", "condition"):
        following.expect(key, None)
    for key in ("optional_targeting", "optional", "forward_result", "sorcery_speed"):
        following.expect(key, False)
    following.finish()
    return (
        "sequence(&[Effect::Choose { player: you(), "
        f"among: cards_in(Zone::Hand, &you(), {filter_}), "
        "prompt: Prompt::new(Purpose::Choose).most(1), optional: false, hidden: true }, "
        "shuffle_into(you(), those())])"
    )


def from_your_hand(code: Node) -> Reader | None:
    if code.fields.get("origin") != "Hand":
        return None
    if code.fields.get("destination") == "Library":
        return shuffled_from_hand
    if code.fields.get("destination") == "Battlefield":
        return from_hand
    return None


def moves(previous: Reader) -> Reader:
    """`previous`, and where it refuses a move, the readers of this module."""

    def read(code: Node, build: Build) -> str:
        fields = dict(code.fields)
        saved = snapshot(build)
        to_battlefield = fields.get("destination") == "Battlefield"
        first: Unsupported | None = None

        def again() -> None:
            restore(build, saved)
            code.fields = dict(fields)

        # A move with a `WithEntry` link is never the other reader's alone: that link
        # would be refused after it.
        if not (to_battlefield and onset_link(build)):
            try:
                expression = previous(code, build)
                code.finish()
                return expression
            except Unsupported as error:
                first = error
                again()
        hand = from_your_hand(code)
        if hand is not None:
            return hand(code, build)
        if not to_battlefield:
            assert first is not None
            raise first
        failed: Unsupported | None = None
        for told in (True, False):
            try:
                return battlefield_move(previous, code, build, told=told)
            except Unsupported as error:
                failed = error
                again()
        assert failed is not None
        if first is None or failed.node_kind != ENTRY:
            raise failed
        raise first from failed

    return read


def hand_counts(previous: SetCounts) -> SetCounts:
    """A choice of several cards from a hand has no target for its counts to bound."""

    def counted(build: Build, before: int, counts: TargetCounts) -> None:
        if len(build.targets) == before and hasattr(build, "hand_most"):
            if counts.most != build.hand_most or counts.least:
                raise refused("the counts differ from the text", "effect.up_to")
            del build.hand_most
            return
        previous(build, before, counts)

    return counted


# -- land types -----------------------------------------------------------------------

BECOMES_LAND = re.compile(
    r"\bbecomes? (?:an? )?(Plains|Island|Swamp|Mountain|Forest)\b(?!\w| in addition)"
)
_set_land = MODIFICATIONS.reader("SetBasicLandType")


def set_land_type(node: Node, build: Build) -> str:
    """ "[A land] becomes an Island until end of turn" (CR 305.7)."""
    land = node.fields.get("land_type")
    said = BECOMES_LAND.findall(build.description)
    if said != [land] or "in addition" in build.description:
        return _set_land(node, build)
    node.take("land_type")
    return f"Modification::SetLandTypes(BasicLandTypes::{str(land).upper()})"


def chosen_land_type(node: Node, build: Build) -> str:
    """ "Enchanted land is the chosen type", chosen as the permanent entered. A type
    chosen as an ability resolves has no vocabulary."""
    if not re.search(r"\benchanted land is the chosen type\b", build.description, re.I):
        raise refused(
            "a type chosen on resolution",
            "modification:SetChosenBasicLandType@resolution",
        )
    return b2_chosen.add_chosen_subtype(node, build)


def add_color(node: Node, build: Build) -> str:
    """ "It's a black Zombie in addition to its other colors and types"."""
    color = node.take("color")
    if color not in ("White", "Blue", "Black", "Red", "Green") or not re.search(
        r"\bin addition to (?:its|their) other (?:colors|creature types and colors)"
        r"|\bother colors and\b",
        build.description,
    ):
        raise refused(f"a color {color!r}", "modification:AddColor")
    return f"Modification::AddColors({union([f'Colors::{str(color).upper()}'])})"


EFFECTS.readers["ChangeZone"] = moves(EFFECTS.reader("ChangeZone"))
EFFECTS.readers["Token"] = with_token_ability(EFFECTS.reader("Token"))
TARGET_SETS.readers["ChangeZone"] = hand_counts(TARGET_SETS.reader("ChangeZone"))


def chosen_moves(kind: str, code: Node, build: Build) -> Reader | None:
    found = b13_choice.choice(kind, code, build)
    if found is None or kind != "ChangeZone":
        return found
    return moves(found)


EFFECT_CHOICES.readers[EFFECT_CHOICES.readers.index(b13_choice.choice)] = chosen_moves
MODIFICATIONS.readers["SetBasicLandType"] = set_land_type
MODIFICATIONS.register("SetChosenBasicLandType", chosen_land_type)
MODIFICATIONS.register("AddColor", add_color)

"""What is revealed or exiled from a library, or revealed in a hand, where the older
readers stop.

- "Reveal the top N cards. Put all [filter] cards revealed this way into your hand and the
  rest [somewhere]", which Phase writes as a `RevealTop` or `Dig` and two `ChangeZoneAll`.
- A `Dig` of revealed cards, a counted look at any number of them, and "the other on the
  bottom", which needs no order.
- `RevealUntil` of another player, of several matches, or with its rest worded another way.
- `ExileTop` of another player's library, and "exile cards from the top until ... You may
  cast that card".
- "Reveals their hand. You choose a [quality] card from it. That player discards it."

Every shape is checked against the ability's Oracle text, since Phase writes different
instructions with the same fields.
"""

from __future__ import annotations

import re
from typing import cast

from ..amounts import amount
from ..build import Build
from ..node import Json, Node, Unsupported, fixed, items, node_kind, tag
from ..registry import EFFECT_CHOICES, FOLDS, PREFIX_FOLDS, Reader
from ..targets import filter_of, target
from .b1_library_put import REST_PHRASES, bottom_order, put_to
from .b13_players import CONTROLLED_MODES, that_player
from .b13_dig import (
    ANY_NUMBER,
    bare,
    chain_of,
    kinds_filter,
    looked,
    without_provenance,
)

NUMBERS: dict[str, int] = {"a": 1, "an": 1, "two": 2, "three": 3, "four": 4, "five": 5}
ALL_REVEALED = "Taken::ChooseRevealed"


def reject(kind: str) -> Unsupported:
    return Unsupported(f"{kind}: unsupported shape or wording", kind)


def stated(value: object) -> Json:
    """The fields of a node that say something."""
    node = cast(Json, value) if isinstance(value, dict) else {}
    return {k: v for k, v in node.items() if v is not None and v is not False}


def dig_effect(look: str, take: str, rest: str) -> str:
    return (
        f"Effect::Dig {{ player: you(), library: None, look: {look}, take: {take}, "
        f"top: 0, top_optional: false, rest: {rest} }}"
    )


def choose(count: str, up_to: bool, card: str, to: str) -> str:
    return (
        f"&Choose {{ count: {count}, up_to: {str(up_to).lower()}, filter: {card}, "
        f"to: {to}, different: None }}"
    )


# -- "Put all [filter] cards revealed this way into your hand and the rest ..." ----------

REVEAL_ALL: re.Pattern[str] = re.compile(
    r"\breveal the top (?:\w+) cards of your library\. put all (?P<what>[^.]+?) cards"
    r"(?: of the chosen type)? revealed this way (?P<to>into your hand|onto the battlefield"
    r"(?: tapped)?) and the rest (?P<rest>on the bottom of your library in "
    r"(?:any|a random) order|into your graveyard)\.",
    re.I,
)


def move_all(value: object, **wanted: object) -> Json | None:
    """The filter of a `ChangeZoneAll` of the revealed cards with exactly these fields."""
    effect = stated(value)
    chosen = stated(effect.pop("target", None))
    if chosen.get("id") == 0:
        del chosen["id"]
    if effect != {"type": "ChangeZoneAll", **wanted}:
        return None
    if set(chosen) != {"type", "filter"} or chosen["type"] != "TrackedSetFiltered":
        return None
    return cast(Json, chosen["filter"])


def reveal_all(
    body: Node, duration: object, child: object, build: Build, parent: bool
) -> tuple[str, object] | None:
    from .b7_effects_reveals_dice import description

    chain = chain_of(body, child)
    if len(chain) != 3 or duration is not None:
        return None
    head = stated(chain[0]["effect"])
    kind = head.pop("type", None)
    if kind == "Dig":
        if head.pop("reveal", None) is not True or head.pop("filter", None) != {
            "type": "Any"
        }:
            return None
        head.pop("keep_count", None)
        head.pop("up_to", None)
    elif kind != "RevealTop":
        return None
    # A reveal of your own library may no longer say whose it is.
    if head.pop("player", None) not in (None, {"type": "Controller"}) or set(head) != {
        "count"
    }:
        return None
    second = stated(chain[1].get("effect"))
    if tag(second.get("target")) != "TrackedSetFiltered":
        return None
    said = REVEAL_ALL.search(description(build))
    if said is None:
        raise reject("target:TrackedSetFiltered@wording")
    for link in chain[1:]:
        bare(link)
    links = [chain[1]["effect"], chain[2]["effect"]]
    to = said["to"].lower()
    tapped = to.endswith("tapped")
    if to == "into your hand":
        kept = move_all(links[0], destination="Hand")
        place = "PutTo::Hand { reveal: false }"
    else:
        extra = {"enter_tapped": True} if tapped else {}
        kept = move_all(links[0], destination="Battlefield", **extra)
        place = f"PutTo::Battlefield {{ tapped: {str(tapped).lower()} }}"
    where = said["rest"].lower()
    if where == "into your graveyard":
        others = move_all(links[1], destination="Graveyard")
        rest = "LibraryRest::Graveyard"
    else:
        random = "random" in where
        order = {"random_order": True} if random else {}
        others = move_all(
            links[1],
            destination="Library",
            library_position={"type": "Bottom"},
            **order,
        )
        name = "Random" if random else "Any"
        rest = f"LibraryRest::Bottom(LibraryOrder::{name})"
    if kept is None or others != {"type": "Not", "filter": kept}:
        raise reject("target:TrackedSetFiltered@move")
    card = kinds_filter(kept, build)
    raw = head["count"]
    look = amount({"type": "Fixed", "value": raw} if type(raw) is int else raw, build)
    take = f"{ALL_REVEALED}({choose('u8::MAX', False, card, place)})"
    build.links.append(("Dig", "", ""))
    return dig_effect(look, take, rest), None


# -- A `Dig` that the older readers refuse -----------------------------------------------

WHOLE_REVEAL: re.Pattern[str] = re.compile(
    r"\breveal (?:the top (?:\w+ )?cards? of your library|that many cards from the top)",
    re.I,
)
OTHER_BELOW = "and the other on the bottom of your library."


def other_below(effect: Json, build: Build) -> bool:
    """ "Put one of them into your hand and the other on the bottom of your library":
    one card is left, so it has no order."""
    count = effect.get("count")
    keep = effect.get("keep_count")
    return (
        OTHER_BELOW in build.description
        and isinstance(count, dict)
        and type(keep) is int
        and cast(Json, count).get("value") == keep + 1
        and not effect.get("reveal")
    )


def extra_dig(
    body: Node, duration: object, child: object, build: Build, parent: bool
) -> tuple[str, object] | None:
    effect = dict(body.fields)
    if effect.get("type") != "Dig" or duration is not None:
        return None
    if effect.get("destination") not in ("Hand", "Battlefield"):
        return None
    revealed = effect.get("reveal") is True and bool(
        WHOLE_REVEAL.search(build.description)
    )
    counted = tag(effect.get("count")) != "Fixed"
    stays = effect.get("rest_remainder") == "stay_in_library"
    single = other_below(effect, build)
    if not (
        revealed
        or single
        or stays
        or (counted and effect.get("keep_count") == ANY_NUMBER)
    ):
        return None
    node = Node(effect, "Dig")
    node.take("type")
    node.expect("player", {"type": "Controller"})
    raw = node.take("count")
    if tag(raw) == "Fixed":
        looked(raw)
    look = amount(raw, build)
    destination = node.take("destination")
    keep = node.take("keep_count")
    up_to = node.take("up_to", False)
    reveal = node.take("reveal", False)
    tapped = node.take("enter_tapped", False)
    value = node.take("filter")
    node.expect("enters_attacking", False)
    tail: object = child
    if stays:
        node.take("rest_remainder")
        link = stated(tail)
        shuffle = stated(link.get("effect"))
        if (
            shuffle != {"type": "Shuffle", "target": {"type": "Controller"}}
            or "Then shuffle" not in build.description
        ):
            raise reject("Dig.rest_remainder")
        rest = "LibraryRest::Shuffled"
        tail = link.get("sub_ability")
    else:
        where = node.take("rest_destination")
        if where == "Graveyard":
            rest = "LibraryRest::Graveyard"
        elif where == "Library" and single:
            rest = "LibraryRest::Bottom(LibraryOrder::Any)"
        elif where == "Library":
            order = bottom_order(build.description, "Dig")
            node.expect(
                "rest_order",
                "random" if order == "LibraryOrder::Random" else "player_choice",
            )
            rest = f"LibraryRest::Bottom({order})"
        else:
            raise Unsupported(
                f"Dig.rest_destination: unsupported value {where!r}",
                node_kind("Dig.rest_destination", where),
            )
    node.finish()
    if type(up_to) is not bool or type(reveal) is not bool or type(tapped) is not bool:
        raise reject("Dig.up_to")
    if keep == ANY_NUMBER:
        count = "u8::MAX"
    elif type(keep) is int and 1 <= keep < 255:
        count = str(keep)
    else:
        raise reject("Dig.keep_count")
    card = "Filter::Any" if value == {"type": "Any"} else kinds_filter(value, build)
    # A card revealed as it is taken is one of a look, not of a whole reveal.
    to = put_to(destination, tapped, reveal and not revealed)
    if revealed:
        take = f"{ALL_REVEALED}({choose(count, up_to, card, to)})"
    elif reveal:
        raise reject("Dig.reveal")
    elif single and count == "1" and card == "Filter::Any":
        take = "taken_into_hand(1)"
    else:
        take = f"Taken::Choose({choose(count, up_to, card, to)})"
    if tail is not None and "ParentTarget" in repr(tail):
        raise reject("sub_ability.effect:ParentTarget")
    build.links.append(("Dig", "", ""))
    return dig_effect(look, take, rest), without_provenance(tail)


# -- `RevealUntil` -----------------------------------------------------------------------

UNTIL: re.Pattern[str] = re.compile(
    r"\breveals? cards from the top of (?:your|their) library until (?:you|they) reveals? "
    r"(?P<number>a|an|two|three|four|five) [^.,]*?cards?(?: of that type)?[.,] "
    r"(?:(?:then )?puts those cards into (?:your|their) (?P<both>graveyard)"
    r"|(?:the player puts |that player puts |they put |put )that card "
    r"(?P<kept>into (?:your|their) hand|onto the battlefield(?: tapped)?)"
    r"(?: and (?:put )?(?:the rest|all other cards revealed this way) "
    r"(?P<rest>on the bottom of (?:your|their) library in (?:any|a random) order"
    r"|into (?:your|their) graveyard)"
    r"|(?P<shuffled>, then shuffles all other cards revealed this way into their library)))\.",
    re.I,
)


def library_player(value: object, build: Build) -> tuple[str, str]:
    """The `Players` of a library another instruction names, and its target's spec."""
    kind = tag(value)
    if value == {"type": "Controller"}:
        return "you()", ""
    text = build.description.lower()
    if value == {"type": "TriggeringPlayer"} and "that player" in text:
        # CR 608.2h: a land entering names no player, so "that player" of such a
        # trigger is its controller.
        if build.trigger_mode not in CONTROLLED_MODES:
            return "that_player()", ""
        subject = that_player(build)
        if subject is None or not subject.players:
            raise reject("ExileTop.player:TriggeringPlayer")
        return subject.players, ""
    if value == {"type": "DefendingPlayer"} and "defending player" in text:
        return "defending_player()", ""
    if value == {"type": "ParentTargetController"} and len(build.targets) == 1:
        return "its_controller()", ""
    if kind in ("Player", "Typed"):
        subject = target(value, build)
        if subject.players == "target_player()" and subject.spec:
            word = "opponent" if "opponent" in subject.spec else "player"
            if f"target {word}" in text:
                return subject.players, subject.spec
    raise reject(f"library.player:{kind}")


def reveal_until(code: Node, build: Build) -> str:
    from .b7_effects_reveals_dice import description

    said = UNTIL.search(description(build))
    assert said is not None
    player = code.fields.get("player")
    who, spec = library_player(code.take("player"), build)
    card = kinds_filter(code.take("filter"), build)
    number = NUMBERS[said["number"].lower()]
    code.expect("count", {"type": "Fixed", "value": number}, required=True)
    kept = code.take("kept_destination")
    tapped = code.take("enter_tapped", False)
    code.expect("enters_attacking", False)
    destination = code.take("rest_destination")
    order = code.take("rest_order", None)
    if said["both"]:
        wanted = ("Graveyard", False, "Graveyard", None)
        rest = "LibraryRest::Graveyard"
    else:
        words = said["kept"].lower()
        place = "Hand" if words.endswith("hand") else "Battlefield"
        below = (said["rest"] or "").lower()
        if said["shuffled"]:
            wanted = (place, words.endswith("tapped"), "Library", order)
            rest = "LibraryRest::Shuffled"
        elif below.startswith("into"):
            wanted = (place, words.endswith("tapped"), "Graveyard", None)
            rest = "LibraryRest::Graveyard"
        else:
            random = "random" in below
            choice = "random" if random else "player_choice"
            wanted = (place, words.endswith("tapped"), "Library", choice)
            name = "Random" if random else "Any"
            rest = f"LibraryRest::Bottom(LibraryOrder::{name})"
    if (kept, tapped, destination, order) != wanted:
        raise reject(f"RevealUntil.rest_destination:{tag(player)}")
    if spec:
        build.add_target(spec)
    found = put_to(kept, tapped is True, False)
    return (
        f"reveal_until_then({who}, {card}, "
        f"&Revealed {{ found: {found}, rest: {rest}, matches: {number} }})"
    )


# -- `ExileTop` of another player --------------------------------------------------------


def exile_top(node: Node, build: Build) -> str:
    """ "[That player] exiles the top N cards of their library"."""
    who, spec = library_player(node.take("player"), build)
    node.expect("position", {"type": "Top"})
    node.expect("actor", "LibraryPlayer")
    node.expect("face_down", False)
    counted = amount(node.take("count"), build)
    if spec:
        build.add_target(spec)
    number = re.fullmatch(r"Amount::Fixed\((\d+)\)", counted)
    if number and int(number[1]) <= 20:
        return f"exile(top_of_library(&{who}, {number[1]}))"
    return f"exile(top_of_library_amount(&{who}, &{counted}))"


# -- "Exile cards from the top until ..., you may cast that card" ------------------------

CAST_FOUND: re.Pattern[str] = re.compile(
    r"\bexiles? cards from the top of (?:your|their) library until (?:you|they) exile an? "
    r"[^.]*? card\. (?P<until>until end of turn, )?you may cast that card without paying "
    r"its mana cost\.(?P<rest> (?:then )?(?:that player puts|put) the exiled cards that "
    r"weren't cast this way on the bottom of (?:that|their|your) library in a random order\.)?"
    r"(?:$|\n)",
    re.I,
)


def exile_until_cast(chain: list[Node], build: Build) -> str | None:
    from .b7_effects_reveals_dice import description

    head = chain[0]
    effect = stated(head.fields.get("effect"))
    if effect.get("type") != "ExileFromTopUntil" or len(chain) not in (2, 3):
        return None
    said = CAST_FOUND.search(description(build))
    if said is None or (len(chain) == 3) != bool(said["rest"]):
        raise reject("effect:ExileFromTopUntil@wording")
    code = Node(head.take("effect"), "effect")
    head.expect("duration", None)
    head.finish()
    code.take("type")
    player = code.take("player")
    until = Node(code.take("until"), "effect:ExileFromTopUntil.until")
    code.finish()
    until.expect("type", "NextMatches", required=True)
    card = kinds_filter(until.take("filter"), build)
    until.finish()
    cast_link = Node(chain[1].fields.get("effect"), "effect")
    cast_link.expect("type", "CastFromZone", required=True)
    cast_link.expect("target", {"type": "ParentTarget"}, required=True)
    cast_link.expect("without_paying_mana_cost", True, required=True)
    cast_link.expect("mode", "Cast", required=True)
    link = stated(chain[1].fields)
    link.pop("effect", None)
    link.pop("sub_ability", None)
    link.pop("kind", None)
    link.pop("sub_link", None)
    link.pop("target_choice_timing", None)
    if said["until"]:
        cast_link.expect("duration", "UntilEndOfTurn")
        if link != {"duration": "UntilEndOfTurn"}:
            raise reject("effect:ExileFromTopUntil@link")
        found = (
            "permit_cast(you(), those(), Duration::EndOfTurn, CastTerms::PLAIN.free())"
        )
    else:
        cast_link.expect("driver", "DuringResolution", required=True)
        if link != {"optional": True}:
            raise reject("effect:ExileFromTopUntil@link")
        found = "may_cast_free(you(), those())"
    cast_link.finish()
    who, spec = library_player(player, build)
    if spec:
        build.add_target(spec)
    effects = [
        f"Effect::ExileUntil {{ player: {who}, matching: ExileMatch::Card "
        f"{{ filter: {card}, below: None }}, when_found: &{found} }}"
    ]
    if said["rest"]:
        back = stated(chain[2].fields.get("effect"))
        actor = back.pop("actor", None)
        if back != {
            "type": "ChangeZoneAll",
            "origin": "Exile",
            "destination": "Library",
            "target": {"type": "TrackedSet", "id": 0},
            "library_position": {"type": "Bottom"},
            "random_order": True,
        } or actor not in (None, {"Player": {"player": player}}):
            raise reject("effect:ExileFromTopUntil@rest")
        effects.append("put_into_library(those(), LibraryPosition::BottomRandom)")
    return effects[0] if len(effects) == 1 else f"sequence(&[{', '.join(effects)}])"


# -- "Reveals their hand. You choose a [quality] card from it." --------------------------

CHOSEN: re.Pattern[str] = re.compile(
    r"(?:\. you choose| and choose) (?P<article>an?) (?P<quality>[^.]*?)card from it"
    r"(?P<suffix> with mana value \d+ or (?:less|greater))?\."
    r"(?: (?:(?P<discard>(?:that player|the player) discards that card)"
    r"|(?P<top>put that card on top of that player's library))\.)",
    re.I,
)
# The comparison each spelling of a mana value property has, "" for one it says itself.
MANA_VALUE: dict[str, str] = {"Cmc": "", "CmcLE": "LE", "CmcGE": "GE"}
PLAIN_TYPES: tuple[list[object], ...] = (
    [],
    ["Land"],
    [{"Non": "Land"}],
    [{"Non": "Creature"}, {"Non": "Land"}],
)


def type_word(entry: object) -> str:
    if isinstance(entry, str):
        return entry.lower()
    node = cast(Json, entry) if isinstance(entry, dict) else {}
    if set(node) == {"Non"} and isinstance(node["Non"], str):
        return f"non{node['Non'].lower()}"
    raise reject("effect:RevealHand.chooser")


def quality_of(value: Json) -> tuple[str, str]:
    """The words before and after "card" that a chooser's filter says."""
    if value.get("type") == "Any":
        return "", ""
    if value.get("type") == "Or":
        words = [quality_of(cast(Json, member)) for member in items(value["filters"])]
        if any(after for _, after in words):
            raise reject("effect:RevealHand.chooser")
        befores = [before for before, _ in words]
        head = ", ".join(befores[:-1]) + ("," if len(befores) > 2 else "")
        return f"{head} or {befores[-1]}", ""
    if value.get("type") != "Typed" or value.get("controller") is not None:
        raise reject("effect:RevealHand.card_filter")
    types = [t for t in items(value.get("type_filters", [])) if t != "Card"]
    words = [type_word(entry) for entry in types]
    before = (
        ", ".join(words) if all(w.startswith("non") for w in words) else " ".join(words)
    )
    after = ""
    for prop in items(value.get("properties", [])):
        node = stated(prop)
        if node == {"type": "NotSupertype", "value": "Basic"}:
            before = f"nonbasic {before}"
        elif node.get("type") in MANA_VALUE and tag(node.get("value")) == "Fixed":
            compare = MANA_VALUE[str(node["type"])] or str(node.get("comparator"))
            word = {"LE": "less", "GE": "greater"}.get(compare)
            if word is None:
                raise reject("effect:RevealHand.chooser")
            after = f" with mana value {fixed(node['value'])} or {word}"
        else:
            raise reject("effect:RevealHand.chooser")
    return before, after


def card_of(value: Json, build: Build) -> str:
    if value.get("type") == "Or":
        parts = [card_of(cast(Json, m), build) for m in items(value["filters"])]
        return f"Filter::AnyOf(&[{', '.join(parts)}])"
    if value.get("type") == "Any":
        return "Filter::Any"
    node = Node(value, "effect:RevealHand.card_filter")
    node.take("type")
    node.fields["type_filters"] = [
        t for t in items(node.fields.get("type_filters", [])) if t != "Card"
    ]
    expression = filter_of(node, build)
    node.finish()
    return expression


def older_reads(chain: list[Node], build: Build) -> bool:
    """Whether `b7_effects_reveals_dice` reads this reveal and the link after it."""
    from .b7_effects_reveals_dice import CHOOSE_DISCARD, CHOOSE_EXILE, HAND, description

    value = stated(stated(chain[0].fields.get("effect")).get("card_filter"))
    kind = stated(chain[1].fields.get("effect")).get("type")
    plain = value.get("type") == "Any" or (
        value.get("type") == "Typed"
        and not value.get("properties")
        and [t for t in items(value.get("type_filters", [])) if t != "Card"]
        in PLAIN_TYPES
    )
    pattern = {"Discard": CHOOSE_DISCARD, "ChangeZone": CHOOSE_EXILE}.get(str(kind))
    text = description(build)
    match = HAND.search(text)
    return bool(plain and pattern and match and pattern.match(text, match.end()))


def choose_and_move(chain: list[Node], build: Build) -> str | None:
    from .b7_effects_reveals_dice import continuation, description, hand, plain_link

    if len(chain) < 2:
        return None
    head = chain[0]
    first = stated(head.fields.get("effect"))
    moved = stated(chain[1].fields.get("effect"))
    kind = moved.get("type")
    if first.get("type") != "RevealHand" or older_reads(chain, build):
        return None
    if kind not in ("DiscardCard", "Discard", "PutAtLibraryPosition"):
        return None
    text = description(build)
    code = Node(head.fields["effect"], "effect")
    code.take("type")
    match, subject, filtering = hand(code, build, text)
    chooser = CHOSEN.match(text, match.end())
    value = dict[str, object](type="Any")
    if filtering is not None:
        value = stated(filtering)
    if value.get("type") == "None":
        value = dict[str, object](type="Any")
    if chooser is None:
        raise reject("effect:RevealHand.chooser")
    before, after = quality_of(value)
    said = (chooser["quality"].strip().lower(), (chooser["suffix"] or "").lower())
    article = "an" if said[0][:1] in ("a", "e", "i", "o", "u") else "a"
    if said != (before, after) or chooser["article"].lower() != article:
        raise reject("effect:RevealHand.chooser")
    head.take("effect")
    head.expect("duration", None)
    head.finish()
    link_kind = chain[1].fields.get("kind")
    move, duration, child = plain_link(
        chain[1], "Activated" if link_kind == "Activated" else "Spell"
    )
    move.take("type")
    # Phase writes a discard with `Player` even for a target opponent.
    chosen = "Player" if kind == "Discard" else "ParentTarget"
    move.expect("target", {"type": chosen}, required=True)
    move.expect("count", 1 if kind == "DiscardCard" else {"type": "Fixed", "value": 1})
    if kind != "PutAtLibraryPosition":
        if not chooser["discard"]:
            raise reject("effect:RevealHand.chooser")
        movement = "discard_cards(those())"
    else:
        if not chooser["top"]:
            raise reject("effect:RevealHand.chooser")
        move.expect("position", {"type": "Top"}, required=True)
        movement = "put_into_library(those(), LibraryPosition::Top)"
    move.finish()
    if duration is not None:
        raise reject("effect:RevealHand.duration")
    card = card_of(value, build)
    if subject.spec:
        build.add_target(subject.spec)
    player = subject.players
    cards = f"hand_of(&{player})"
    shown = f"reveal({cards})" if match["reveal"] else f"look_at(you(), {cards})"
    following = continuation(child, build, text[chooser.end() :].strip())
    effects = (
        shown,
        f"choose(you(), cards_in(Zone::Hand, &{player}, {card}), "
        "Prompt::new(Purpose::Choose).most(1))",
        movement,
        *following,
    )
    return f"sequence(&[{', '.join(effects)}])"


def another_reader(kind: str, code: Node, build: Build) -> Reader | None:
    """The reader of a `RevealUntil` or `ExileTop` that the older one refuses."""
    player = code.fields.get("player")
    if kind == "ExileTop":
        return exile_top if player != {"type": "Controller"} else None
    if kind != "RevealUntil":
        return None
    from .b7_effects_reveals_dice import description

    if build.scope.duration is not None or build.scope.all_players:
        return None
    if UNTIL.search(description(build)) is None:
        return None
    # `b1_library_put` reads your own reveal of one card with these words.
    if player == {"type": "Controller"} and any(
        phrase in build.description for phrase, _ in REST_PHRASES
    ):
        return None
    return reveal_until


EFFECT_CHOICES.add(another_reader)
# Before the older folds, which refuse these shapes.
PREFIX_FOLDS.readers.insert(0, extra_dig)
PREFIX_FOLDS.readers.insert(0, reveal_all)
FOLDS.add(exile_until_cast)
FOLDS.readers.insert(0, choose_and_move)

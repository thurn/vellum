"""Looking at and choosing from the top of a library, where `b1_library_put.dig` stops.

`dig_prefix` reads the first links of a chain as one effect and hands back the rest:

- "Look at the top N cards of your library, then put them back in any order."
- "Look at the top card of [a] library", and the Kinship ability that goes on "If it shares
  a creature type with this creature, you may reveal it. If you do, ..".
- "Look at the top N cards. You may reveal a Knight, Aura, or Equipment card from among
  them", a choice among several kinds or of any number of cards.
- "Mill four cards, then you may return a permanent card from among them to your hand."

The words of each shape are matched in the ability's Oracle text, since Phase's `Dig`
writes several different instructions with the same fields.
"""

from __future__ import annotations

import copy
import json
import re
from typing import cast

from ..build import Build
from ..compose import ability
from ..node import Json, Node, Unsupported, node_kind, tag
from ..registry import PREFIX_FOLDS
from ..targets import target
from .b1_library_put import bottom_order, card_filter, put_to
from .search_alternatives import alternatives

# Phase's `keep_count` for "any number of".
ANY_NUMBER = 4294967295
TOP_CARD = "top_of_library(&you(), 1)"
CARD_TYPES = {
    "Land": "Types::LAND",
    "Creature": "Types::CREATURE",
}
MOVE_FLAGS = (
    "owner_library",
    "enter_transformed",
    "enters_attacking",
    "under_your_control",
)
# "You may reveal a Goblin card from among them", "reveal any number of creature cards".
REVEAL_CHOSEN: re.Pattern[str] = re.compile(
    r"\breveal (?:an?|up to \w+|any number of) [^.]*? from among them\b"
)


def reject(reason: str, kind: str) -> Unsupported:
    return Unsupported(reason, kind)


def chain_of(body: Node, child: object) -> list[Json]:
    """The body's effect and the links after it, each a copy to consume."""
    chain: list[Json] = [{"effect": copy.deepcopy(dict(body.fields))}]
    while isinstance(child, dict):
        chain.append(copy.deepcopy(cast(Json, child)))
        child = cast(Json, child).get("sub_ability")
    return chain


def effect_of(link: Json) -> Json:
    value = link.get("effect")
    return cast(Json, value) if isinstance(value, dict) else {}


def bare(link: Json, *allowed: str) -> None:
    """Rejects a field of a link that the shape does not read."""
    for key, value in link.items():
        if key in ("effect", "sub_ability", "description", *allowed):
            continue
        if key == "kind" and value in ("Spell", "Activated"):
            continue
        if key == "sub_link" and value == "SequentialSibling":
            continue
        if value is not None and value is not False:
            raise reject(f"sub_ability.{key}: unsupported", f"sub_ability.{key}")


def stated(effect: Json) -> Json:
    """The fields of an effect that say something."""
    return {k: v for k, v in effect.items() if v is not None and v is not False}


def kinds_filter(value: object, build: Build) -> str:
    """A `Filter`, of one kind of card or of any one of several."""
    if tag(value) != "Or":
        return card_filter(value, build)
    member = Node(value, "filter")
    member.take("type")
    result = alternatives(member, build)
    member.finish()
    return result


def looked(value: object) -> int:
    """The number of cards a look takes, which `top_of_library` can count."""
    node = value if isinstance(value, dict) else {}
    if type(value) is int:
        number = value
    elif node.get("type") == "Fixed" and type(node.get("value")) is int:
        number = cast(int, node["value"])
    else:
        raise reject("Dig.count: a counted number of cards", "Dig.count")
    if not 1 <= number <= 20:
        raise reject("Dig.count: more than 20 cards", "Dig.count")
    return number


def library_of(player: object, build: Build) -> str:
    """Whose library a look is at: yours, or "target player's"."""
    if player is None or player == {"type": "Controller"}:
        return "you()"
    subject = target(player, build)
    if not subject.players or not subject.spec:
        raise reject("Dig.player: expected a target player", "Dig.player")
    build.add_target(subject.spec)
    return subject.players


def put_back(chain: list[Json], build: Build) -> str:
    """ "Look at the top N cards of your library, then put them back in any order"."""
    effect = stated(effect_of(chain[0]))
    fields = {"type", "count", "destination", "filter", "rest_destination"}
    if set(effect) - {"player"} != fields or effect["filter"] != {"type": "Any"}:
        raise reject("Dig: cards put back with more said", "Dig.keep_count:none")
    if effect.get("player") not in (None, {"type": "Controller"}):
        raise reject("Dig.player: another player's cards put back", "Dig.player")
    if not re.search(r"then put them back in any order", build.description):
        raise reject("Dig: no order for the cards put back", "Dig.rest_destination")
    return f"reorder_top(you(), {looked(effect['count'])})"


def may_shuffle(chain: list[Json], build: Build) -> str | None:
    """ "You may shuffle." as its own sentence after cards put back."""
    if len(chain) < 2 or "you may shuffle." not in build.description.lower():
        return None
    link = dict(chain[1])
    link.pop("printed_clause", None)
    bare(link, "optional")
    effect = stated(effect_of(link))
    if (
        effect != {"type": "Shuffle", "target": {"type": "Controller"}}
        or link.get("optional") is not True
    ):
        return None
    return "may(you(), &shuffle(you()))"


def kinship(chain: list[Json], build: Build) -> str:
    """ "You may look at the top card of your library. If it shares a creature type with
    this creature, you may reveal it. If you do, [the rest of the ability]." """
    reveal = chain[1]
    bare(reveal, "condition", "optional", "sorcery_speed")
    effect = effect_of(reveal)
    if (
        len(chain) < 3
        or effect.get("player") != {"type": "Controller"}
        or effect.get("count") != 1
        or reveal.get("optional") is not True
        or "you may reveal it. If you do," not in build.description
    ):
        raise reject("RevealTop: an unsupported reveal", "Dig.keep_count:reveal")
    then = chain[2]
    condition = then.pop("condition", None)
    if condition != {"type": "IfYouDo"} and condition != {
        "type": "EffectOutcome",
        "signal": "OptionalEffectPerformed",
    }:
        raise reject(
            "Kinship: the last link does not follow the reveal",
            "sub_ability.condition",
        )
    if '"ParentTarget"' in json.dumps(then) and effect_of(then).get("type") not in (
        "CastFromZone",
    ):
        raise reject(
            "Kinship: a later link names the revealed card",
            "sub_ability.effect:ParentTarget",
        )
    then.pop("sub_link", None)
    following = ability(then, build, parent=True).effects
    inner = ", ".join((f"reveal({TOP_CARD})", *following))
    return (
        f"if_then(Condition::Is({TOP_CARD}, Filter::SharesCreatureTypeWithThis), "
        f"&may(you(), &sequence(&[{inner}])))"
    )


def shares_type(chain: list[Json]) -> bool:
    return (
        len(chain) > 1
        and effect_of(chain[1]).get("type") == "RevealTop"
        and chain[1].get("condition")
        == {
            "type": "ObjectsShareQuality",
            "subject": {"type": "LastRevealed"},
            "reference": {"type": "SelfRef"},
            "quality": "CreatureType",
        }
    )


def top_card(player: str) -> str:
    return f"top_of_library(&{player}, 1)"


def revealed_types(link: Json) -> str | None:
    """The `Types` of "if it's a [type] card", the condition of a link."""
    condition = link.get("condition")
    node = stated(cast(Json, condition)) if isinstance(condition, dict) else {}
    kinds = node.get("card_types")
    if (
        set(node) != {"type", "card_types"}
        or node["type"] != "RevealedHasCardType"
        or not isinstance(kinds, list)
        or len(cast(list[object], kinds)) != 1
        or str(cast(list[object], kinds)[0]) not in CARD_TYPES
    ):
        return None
    return CARD_TYPES[str(cast(list[object], kinds)[0])]


def parent_move(link: Json, kind: str) -> Json | None:
    """The stated fields of a link that moves the card looked at."""
    effect = stated(effect_of(link))
    if effect.pop("type", None) != kind or effect.pop("target", None) != {
        "type": "ParentTarget"
    }:
        return None
    return effect


def land_or_hand(chain: list[Json], build: Build) -> str | None:
    """ "If it's a land card, you may put it onto the battlefield [tapped]. If you don't
    put the card onto the battlefield, put it into your hand": one `Choose`."""
    if len(chain) != 3:
        return None
    first = parent_move(chain[1], "ChangeZone")
    second = parent_move(chain[2], "ChangeZone")
    types = revealed_types(chain[1])
    said = (
        r"if it's a land card, you may put it onto the battlefield( tapped)?\. if you "
        r"don't put (?:the|that) card onto the battlefield, put it into your hand"
    )
    found = re.search(said, build.description, re.I)
    if (
        found is None
        or types != CARD_TYPES["Land"]
        or second != {"destination": "Hand"}
        or first is None
        or chain[1].get("optional") is not True
    ):
        return None
    tapped = first.pop("enter_tapped", False)
    if first != {"destination": "Battlefield"} or tapped != bool(found[1]):
        return None
    otherwise = chain[2].get("condition")
    if not isinstance(otherwise, dict) or cast(Json, otherwise).get("type") != "Not":
        return None
    return (
        "dig_choose(you(), 1, &Choose { count: 1, up_to: false, filter: Filter::Any, "
        f"to: PutTo::BattlefieldOrHand {{ tapped: {str(tapped).lower()}, "
        f"only: {types}, your_turn: false }}, different: None }}, LibraryRest::Top)"
    )


def may_take(chain: list[Json], build: Build) -> str | None:
    """ "If it's a land card, you may reveal it and put it into your hand"."""
    if len(chain) != 3:
        return None
    reveal = stated(effect_of(chain[1]))
    types = revealed_types(chain[1])
    said = (
        r"if it's a (?:land|creature) card, you may reveal it and put it into your hand"
    )
    if (
        reveal != {"type": "RevealTop", "player": {"type": "Controller"}, "count": 1}
        or types is None
        or chain[1].get("optional") is not True
        or parent_move(chain[2], "ChangeZone") != {"destination": "Hand"}
        or not re.search(said, build.description, re.I)
    ):
        return None
    bare(chain[2], "sorcery_speed")
    return (
        "dig_choose(you(), 1, &Choose { count: 1, up_to: true, "
        f"filter: Filter::Types({types}), to: PutTo::Hand {{ reveal: true }}, "
        "different: None }, "
        "LibraryRest::Top)"
    )


def may_move(chain: list[Json], player: str, build: Build) -> str | None:
    """What "you may" do with the one card looked at, when it is the last instruction."""
    if len(chain) != 2 or chain[1].get("optional") is not True:
        return None
    link = chain[1]
    bare(link, "optional", "condition", "forward_result", "sorcery_speed")
    condition = link.get("condition")
    types = revealed_types(link)
    if condition is not None and types is None:
        return None
    text = build.description.lower()
    card = top_card(player)
    move = parent_move(link, "ChangeZone")
    bottom = parent_move(link, "PutAtLibraryPosition")
    if move == {"destination": "Graveyard"} and re.search(
        r"you may put (?:it|that card) into (?:your|their) graveyard", text
    ):
        action = f"put_into_graveyard({card})"
    elif (
        bottom is not None
        and bottom.get("position") == {"type": "Bottom"}
        and set(bottom) <= {"position", "count"}
        and condition is None
        and re.search(r"you may put (?:it|that card) on the bottom of ", text)
    ):
        return f"fateseal(you(), {player})"
    elif move is not None and move.get("destination") == "Battlefield":
        tapped = move.pop("enter_tapped", False)
        said = "you may put it onto the battlefield" + (" tapped" if tapped else "")
        if set(move) != {"destination"} or said not in text or player != "you()":
            return None
        action = (
            f"put_onto_battlefield(&PutOnto {{ objects: {card}, under: None, "
            f"tapped: {str(tapped).lower()}, linked: false, attacking: None, "
            "counters: &[], changed: &[], attacking_if: None })"
        )
    else:
        return None
    action = f"may(you(), &{action})"
    if types is None:
        return action
    return f"if_then(Condition::Is({card}, Filter::Types({types})), &{action})"


def look(chain: list[Json], build: Build) -> tuple[str, int]:
    """ "Look at the top card of [a] library", and how many links it took."""
    effect = stated(effect_of(chain[0]))
    fields = {"type", "count", "keep_count", "filter"}
    if set(effect) - {"player"} != fields or effect["filter"] != {"type": "Any"}:
        raise reject("Dig: a look with more said", "Dig.keep_count:0")
    number = looked(effect["count"])
    if not re.search(
        r"\blook at the top (?:card|\w+ cards) of ", build.description, re.I
    ):
        raise reject("Dig: not a look", "Dig.keep_count:0")
    player = library_of(effect.get("player"), build)
    seen = f"look_at(you(), top_of_library(&{player}, {number}))"
    if player == "you()" and number == 1 and shares_type(chain):
        return f"sequence(&[{seen}, {kinship(chain, build)}])", len(chain)
    if number == 1:
        if player == "you()" and (only := land_or_hand(chain, build)):
            return only, len(chain)
        if player == "you()" and (taken := may_take(chain, build)):
            return taken, len(chain)
        moved = may_move(chain, player, build)
        if moved is not None:
            if moved.startswith("fateseal"):
                return moved, len(chain)
            return f"sequence(&[{seen}, {moved}])", len(chain)
    if '"ParentTarget"' in json.dumps(chain[1:]):
        raise reject(
            "Dig: a later link names the card looked at",
            "sub_ability.effect:ParentTarget",
        )
    return seen, 1


def choose(chain: list[Json], build: Build) -> str:
    """ "Put [a card of one of several kinds, or any number of cards] from among them
    [somewhere] and the rest [somewhere]"."""
    node = Node(effect_of(chain[0]), "Dig")
    node.take("type")
    if node.take("player", {"type": "Controller"}) != {"type": "Controller"}:
        raise reject("Dig.player: another player chooses", "Dig.player")
    number = looked(node.take("count"))
    destination = node.take("destination")
    keep = node.take("keep_count")
    up_to = node.take("up_to", False)
    reveal = node.take("reveal", False)
    tapped = node.take("enter_tapped", False)
    value = node.take("filter")
    rest_destination = node.take("rest_destination")
    order = None
    if rest_destination == "Library":
        order = bottom_order(build.description, "Dig")
        node.expect(
            "rest_order",
            "random" if order == "LibraryOrder::Random" else "player_choice",
        )
        rest = f"LibraryRest::Bottom({order})"
    elif rest_destination == "Graveyard":
        rest = "LibraryRest::Graveyard"
    else:
        raise reject(
            f"Dig.rest_destination: unsupported value {rest_destination!r}",
            node_kind("Dig.rest_destination", rest_destination),
        )
    if node.take("enters_attacking", False) is not False:
        raise reject("Dig.enters_attacking: unsupported", "Dig.enters_attacking")
    node.finish()
    if type(up_to) is not bool or type(reveal) is not bool or type(tapped) is not bool:
        raise reject("Dig: expected a boolean", "Dig.up_to")
    if reveal and not REVEAL_CHOSEN.search(build.description):
        raise reject("Dig.reveal: every card revealed", "Dig.reveal")
    if keep == ANY_NUMBER and up_to and "any number of" in build.description:
        count = "u8::MAX"
    elif type(keep) is int and 1 <= keep < 255:
        count = str(keep)
    else:
        raise reject(f"Dig.keep_count: unsupported value {keep!r}", "Dig.keep_count")
    card = kinds_filter(value, build)
    to = put_to(destination, tapped, reveal)
    if order and count == "1" and up_to and reveal and destination == "Hand":
        taken = f"Taken::Choose(&may_reveal_into_hand({card}))"
        return f"dig(you(), {number}, {taken}, {order})"
    chosen = (
        f"&Choose {{ count: {count}, up_to: {str(up_to).lower()}, filter: {card}, "
        f"to: {to}, different: None }}"
    )
    return f"dig_choose(you(), {number}, {chosen}, {rest})"


def among_milled(chain: list[Json], build: Build) -> str:
    """ "Mill N cards, then you may return a [filter] card from among them to your hand"."""
    mill = Node(effect_of(chain[0]), "Mill")
    mill.take("type")
    number = looked(mill.take("count"))
    mill.expect("target", {"type": "Controller"}, required=True)
    mill.expect("destination", "Graveyard")
    mill.finish()
    move = chain[1]
    bare(move, "optional", "sorcery_speed")
    effect = Node(effect_of(move), "ChangeZone")
    effect.take("type")
    destination = effect.take("destination")
    if effect.take("origin") not in (None, "Graveyard"):
        raise reject("ChangeZone.origin: not the graveyard", "ChangeZone.origin")
    chosen = Node(effect.take("target"), "target")
    chosen.expect("type", "TrackedSetFiltered", required=True)
    chosen.expect("id", 0)
    if chosen.take("caused_by") not in (None, "Milled"):
        raise reject("target.caused_by: not the mill", "target.caused_by")
    card = kinds_filter(chosen.take("filter"), build)
    chosen.finish()
    up_to = effect.take("up_to", False)
    tapped = effect.take("enter_tapped", False)
    for flag in MOVE_FLAGS:
        if effect.take(flag, False) is not False:
            raise reject(f"ChangeZone.{flag}: unsupported", f"ChangeZone.{flag}")
    effect.finish()
    said = re.search(
        r"you may (?:put|return) an? [^.]*? (?:from among (?:them|those cards|the)|milled this way)",
        build.description,
        re.I,
    )
    if not said or not (up_to is True or move.get("optional") is True):
        raise reject(
            "Mill: not a choice of one milled card", "target:TrackedSetFiltered"
        )
    if destination == "Hand" and tapped is False:
        place, then = "Place::Hand", "return_to_hand(those())"
    elif destination == "Battlefield":
        place = "Place::Battlefield"
        then = (
            "put_onto_battlefield(&PutOnto { objects: those(), under: None, "
            f"tapped: {str(tapped is True).lower()}, linked: false, attacking: None, "
            "counters: &[], changed: &[], attacking_if: None })"
        )
    else:
        raise reject(
            f"ChangeZone.destination: unsupported value {destination!r}",
            node_kind("ChangeZone.destination", destination),
        )
    return (
        f"sequence(&[mill(you(), {number}), may_choose(you(), "
        f"Objects::Matching(&those(), {card}), "
        f"Prompt::new(Purpose::Look).most(1).places({place}, Place::None)), {then}])"
    )


def several_kinds(effect: Json) -> bool:
    """Whether a `Dig` is a choice that `b1_library_put.dig` does not read."""
    return effect.get("keep_count") == ANY_NUMBER or tag(effect.get("filter")) == "Or"


def without_provenance(value: object) -> object:
    """A chain without `printed_clause`, which only records where Phase read a link."""
    if not isinstance(value, dict):
        return value
    link = dict(cast(Json, value))
    link.pop("printed_clause", None)
    if "sub_ability" in link:
        link["sub_ability"] = without_provenance(link["sub_ability"])
    return link


def dig_prefix(
    body: Node, duration: object, child: object, build: Build, parent: bool
) -> tuple[str, object] | None:
    """The effect of the first links of a chain and the chain left after them, or None
    when another reader takes the body."""
    kind = body.fields.get("type")
    if kind not in ("Dig", "Mill") or duration is not None:
        return None
    chain = chain_of(body, child)
    effect = effect_of(chain[0])
    if kind == "Mill":
        if len(chain) < 2 or tag(effect_of(chain[1]).get("target")) != (
            "TrackedSetFiltered"
        ):
            return None
        expression, used = among_milled(chain, build), 2
    elif effect.get("keep_count") == 0 and effect.get("destination") is None:
        expression, used = look(chain, build)
    elif effect.get("keep_count") is None and effect.get("destination") == "Library":
        expression, used = put_back(chain, build), 1
        shuffled = may_shuffle(chain, build)
        if shuffled:
            expression, used = f"sequence(&[{expression}, {shuffled}])", 2
    elif several_kinds(effect):
        expression, used = choose(chain, build), 1
    else:
        return None
    tail: object = child
    for _ in range(used - 1):
        tail = cast(Json, tail).get("sub_ability") if isinstance(tail, dict) else None
    if tail is not None and '"ParentTarget"' in json.dumps(tail):
        raise reject(
            "Dig: a later link names a chosen card", "sub_ability.effect:ParentTarget"
        )
    build.links.append(("Dig", "", ""))
    return expression, without_provenance(tail)


PREFIX_FOLDS.add(dig_prefix)

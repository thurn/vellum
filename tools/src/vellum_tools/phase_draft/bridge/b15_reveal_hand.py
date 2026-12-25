"""Reveals of a hand, and looks at one, that the older readers refuse.

- "Reveals their hand. You choose a [quality] card from it" with an "or", a colour or a
  supertype in the quality, an exile until the source leaves, a discard at random after it,
  or a graveyard to choose from too.
- A card revealed or looked at at random, and damage or life for its mana value.
- A card drawn, life gained or damage dealt for each card of a kind in the hand.
- "Exile all [filter] cards from that player's hand and graveyard", "discards all [kind]
  cards", "you may cast a spell from among those cards", and a look at the defending
  player's hand.

Every shape is checked against the Oracle text of the whole instruction. Where an older
reader reads a chain, this one declines, so that its drafts stay as they are.
"""

from __future__ import annotations

import copy
import re
from typing import cast

from ..build import Build, Target
from ..node import Json, Node, Unsupported, items, tag
from ..registry import FOLDS, PREFIX_FOLDS
from ..targets import card_filter_of, filter_of, target
from . import b7_effects_reveals_dice as b7
from . import b14_looked as b14

SUBJECT = (
    r"(?P<who>target opponent|target player|that player)"
    r"(?: loses \d+ life, then)? reveals "
)
REVEAL_RANDOM: re.Pattern[str] = re.compile(
    SUBJECT + r"a card at random from their hand", re.I
)
LOOK_RANDOM: re.Pattern[str] = re.compile(
    r"\blook at a card at random in (?P<who>target opponent|target player)'s hand", re.I
)
LOOK_DEFENDER: re.Pattern[str] = re.compile(
    r"\blook at defending player's hand\.", re.I
)
HAND: re.Pattern[str] = re.compile(
    r"(?:(?P<reveal>target opponent|target player|that player) reveals their hand"
    r"|look at (?P<look>that player)'s hand)",
    re.I,
)
CHOOSE: re.Pattern[str] = re.compile(
    r"(?:\. you choose| and you choose) (?P<article>an?) (?P<quality>[^.]*?)card from it"
    r"(?P<suffix> with mana value \d+ or (?:less|greater))?"
    r"(?:(?P<and_exile> and exile that card)"
    r"|\. (?P<discard>(?:that player|they) discards? that card)"
    r"(?P<random>, then discards a card at random)?"
    r"|\. exile that card(?P<until> until this creature leaves the battlefield)?)"
    r"\.(?: |$)",
    re.I,
)
EITHER_ZONE: re.Pattern[str] = re.compile(
    r"\. you choose a nonland card from that player's graveyard or hand and exile it\.$",
    re.I,
)
EXILE_ALL: re.Pattern[str] = re.compile(
    r"\. exile all noncreature, nonland cards from that player's hand and graveyard\.$",
    re.I,
)
DISCARD_ALL: re.Pattern[str] = re.compile(
    r" and discards all (?P<kind>[A-Z][a-z]+) cards\.$"
)
CAST_AMONG: re.Pattern[str] = re.compile(
    r"\. you may cast a spell from among those cards without paying its mana cost\.$",
    re.I,
)
EACH_CARD: re.Pattern[str] = re.compile(
    r"\. you draw a card for each (?P<first>\w+) and (?P<second>\w+) card in it\.$",
    re.I,
)
HAND_SIZE: re.Pattern[str] = re.compile(
    r"\. you gain life equal to the number of cards in that player's hand\.$", re.I
)
PER_CARD: re.Pattern[str] = re.compile(
    r"\. .+? deals damage to that player equal to the number of (?P<colour>white|blue|"
    r"black|red|green) cards in their hand\.$",
    re.I,
)
THEIR_VALUE = "that card's mana value"
COLOURS = ("White", "Blue", "Black", "Red", "Green")


def reject(kind: str) -> Unsupported:
    return Unsupported(f"{kind}: unsupported shape or wording", kind)


def stated(value: object) -> Json:
    node = cast(Json, value) if isinstance(value, dict) else {}
    return {k: v for k, v in node.items() if v is not None and v is not False}


def deep(value: object) -> object:
    """A node without the fields that say nothing, at any depth."""
    if isinstance(value, dict):
        node = cast(Json, value)
        return {
            k: deep(v)
            for k, v in node.items()
            if v is not None and v is not False and v != []
        }
    if isinstance(value, list):
        return [deep(v) for v in cast(list[object], value)]
    return value


def player_of(who: str, value: object, build: Build) -> Target:
    """The player whose hand it is, matched to the words that name them."""
    kind = tag(value)
    word = who.lower()
    if word.startswith("target"):
        # "Target opponent loses 2 life, then reveals": the player is already a target.
        if kind in ("DeclaredPlayer", "ParentTargetController"):
            return declared(word, build)
        subject = target(value, build)
        expected = "opponent" if word == "target opponent" else "player"
        if subject != Target(
            f"TargetSpec::{expected}()", players="target_player()", kind="Player"
        ):
            raise reject(f"effect:RevealHand.target:{kind}")
        return subject
    if word == "that player" and kind == "ParentTargetController":
        return declared("", build)
    if word == "that player" and kind in ("TriggeringPlayer", "ScopedPlayer"):
        if stated(value) != {"type": kind} or not build.trigger_mode:
            raise reject(f"effect:RevealHand.target:{kind}")
        return Target(players="that_player()")
    raise reject(f"effect:RevealHand.target:{kind}")


def declared(word: str, build: Build) -> Target:
    specs = {"TargetSpec::player()", "TargetSpec::opponent()"}
    if word:
        specs = {f"TargetSpec::{word.removeprefix('target ')}()"}
    if len(build.targets) != 1 or build.targets[0] not in specs:
        raise reject("effect:RevealHand.target:ParentTargetController")
    return Target(players="target_player()")


def revealed_random(code: Node, build: Build, text: str) -> tuple[Target, str, int]:
    """The player, the instructions that show the card, and where their words end."""
    found = REVEAL_RANDOM.search(text)
    reveals = found is not None
    found = found or LOOK_RANDOM.search(text)
    if found is None:
        raise reject("effect:RevealHand.random")
    drop_unsaid(code)
    who = code.take("target")
    code.expect("card_filter", {"type": "None"})
    code.expect("count", {"type": "Fixed", "value": 1}, required=True)
    code.expect("random", True, required=True)
    code.expect("reveal", reveals)
    code.finish()
    subject = player_of(found["who"], who, build)
    shown = "reveal(those())" if reveals else "look_at(you(), those())"
    effects = f"choose_at_random(hand_of(&{subject.players})), {shown}"
    return subject, effects, found.end()


def drop_unsaid(code: Node) -> None:
    """Leaves out the fields that say nothing."""
    code.fields = dict(stated(code.fields))


def single(code: Node, build: Build) -> str:
    """One instruction: a card at random, or the defending player's hand."""
    drop_unsaid(code)
    text = b7.description(build)
    if code.fields.get("random") is True:
        subject, effects, end = revealed_random(code, build, text)
        if text[end:] != ".":
            raise reject("effect:RevealHand.description")
        if subject.spec:
            build.add_target(subject.spec)
        return f"sequence(&[{effects}])"
    if tag(code.fields.get("target")) != "DefendingPlayer":
        raise reject("effect:RevealHand.description")
    code.expect("target", {"type": "DefendingPlayer"})
    code.expect("card_filter", {"type": "None"})
    code.finish()
    if not LOOK_DEFENDER.search(text) or build.trigger_mode != "BecomesBlocked":
        raise reject("effect:RevealHand.description")
    return "look_at(you(), hand_of(&defending_player()))"


def lone_reveal(
    body: Node, duration: object, child: object, build: Build, parent: bool
) -> tuple[str, object] | None:
    """`single` as a fold of one link, which leaves every refusal to the older reader."""
    fields = body.fields
    if fields.get("type") != "RevealHand" or duration is not None:
        return None
    if build.scope.duration is not None:
        return None
    code = Node(dict(fields), body.path)
    code.take("type")
    try:
        single(Node(dict(code.fields), body.path), copy.deepcopy(build))
    except Unsupported:
        return None
    return single(code, build), child


# -- The chains -------------------------------------------------------------------------


def older_reads(nodes: list[Node], build: Build) -> bool:
    for older in (b14.choose_and_move, b7.reveal_then_discard, b7.reveal_then_exile):
        chain = [Node(copy.deepcopy(node.fields), node.path) for node in nodes]
        try:
            if older(chain, copy.deepcopy(build)) is not None:
                return True
        except Unsupported:
            continue
    return False


def link_of(node: Node, *allowed: str) -> Json:
    """A link's effect, when its envelope says nothing but `allowed`."""
    for key, value in node.fields.items():
        if key in ("kind", "effect", "sub_ability", "sub_link", *allowed):
            continue
        if value not in (None, False):
            raise reject(f"ability.{key}")
    return cast(Json, deep(node.fields.get("effect") or {}))


def quality(value: Json) -> str:
    """The words before "card" that a chooser's filter says."""
    if value.get("type") in ("Any", "None"):
        return ""
    if value.get("type") == "Or":
        members = [stated(m) for m in items(value.get("filters"))]
        colours = [found for m in members if (found := colour_of(m)) is not None]
        kinds = {kind for _, kind in colours}
        if len(colours) == len(members) and len(kinds) == 1:
            words = " or ".join(colour for colour, _ in colours)
            return f"{words} {colours[0][1]}"
        words = [quality(m) for m in members]
        head = ", ".join(words[:-1]) + ("," if len(words) > 2 else "")
        return f"{head} or {words[-1]}"
    if value.get("type") != "Typed" or value.get("controller") is not None:
        raise reject("effect:RevealHand.card_filter")
    words: list[str] = []
    legendary = ""
    for prop in items(value.get("properties", [])):
        if stated(prop) != {"type": "NotSupertype", "value": "Legendary"}:
            raise reject("effect:RevealHand.card_filter")
        legendary = "nonlegendary"
    for entry in items(value.get("type_filters", [])):
        if entry == "Card":
            continue
        node = cast(Json, entry) if isinstance(entry, dict) else {}
        if isinstance(entry, str):
            words.append(entry.lower())
        elif set(node) == {"Non"} and isinstance(node["Non"], str):
            words.append(f"non{node['Non'].lower()}")
        elif set(node) == {"Subtype"}:
            words.append(str(node["Subtype"]).lower())
        else:
            raise reject("effect:RevealHand.card_filter")
    nons = [w for w in words if w.startswith("non")]
    if legendary or (nons and len(nons) == len(words)):
        return ", ".join([legendary, *words] if legendary else words)
    return " ".join([*nons, *(w for w in words if not w.startswith("non"))])


def colour_of(value: Json) -> tuple[str, str] | None:
    """ "green creature" as its colour and type."""
    properties = items(value.get("properties", []))
    types = items(value.get("type_filters", []))
    kind = types[0] if len(types) == 1 else None
    if len(properties) != 1 or not isinstance(kind, str):
        return None
    prop = stated(properties[0])
    if set(prop) != {"type", "color"} or prop["type"] != "HasColor":
        return None
    return str(prop["color"]).lower(), kind.lower()


def card_filter(value: Json, build: Build) -> str:
    if value.get("type") in ("Any", "None"):
        return "Filter::Any"
    if value.get("type") == "Or":
        parts = [card_filter(stated(m), build) for m in items(value.get("filters"))]
        return f"Filter::AnyOf(&[{', '.join(parts)}])"
    properties = items(value.get("properties", []))
    if properties == [{"type": "NotSupertype", "value": "Legendary"}]:
        rest = {k: v for k, v in value.items() if k != "properties"}
        return (
            f"Filter::All(&[{b14.card_of(rest, build)}, "
            "Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY))])"
        )
    if "Permanent" in items(value.get("type_filters", [])):
        # `filter_of` alone reads "permanent" as anything on the battlefield.
        node = Node(value, "effect:RevealHand.card_filter")
        node.take("type")
        expression = card_filter_of(node, build)
        node.finish()
        return expression
    return b14.card_of(value, build)


def choose_one(player: str, cards: str) -> str:
    return f"choose(you(), {cards}, Prompt::new(Purpose::Choose).most(1))"


def in_zone(zone: str, player: str, card: str) -> str:
    return f"cards_in(Zone::{zone}, &{player}, {card})"


def chosen(nodes: list[Node], build: Build, head: Json, text: str) -> str | None:
    """Reveals or looks, chooses one card and discards or exiles it."""
    shown = HAND.search(text)
    if shown is None:
        return None
    found = CHOOSE.match(text, shown.end())
    if found is None or older_reads(nodes, build):
        return None
    move = link_of(nodes[1], "duration")
    duration = nodes[1].fields.get("duration")
    random = bool(found["random"])
    if found["discard"]:
        # Phase's `DiscardCard` may arrive rewritten as a `Discard` of one.
        written: tuple[Json, ...] = (
            {"type": "DiscardCard", "count": 1, "target": {"type": "ParentTarget"}},
            {
                "type": "Discard",
                "count": {"type": "Fixed", "value": 1},
                "target": {"type": "Player"},
            },
        )
        if move not in written or duration is not None:
            raise reject("effect:RevealHand.discard")
        movement = "discard_cards(those())"
    else:
        if move != {
            "type": "ChangeZone",
            "destination": "Exile",
            "target": {"type": "ParentTarget"},
        }:
            raise reject("effect:RevealHand.exile")
        until = bool(found["until"])
        if duration != ("UntilHostLeavesPlay" if until else None):
            raise reject("effect:RevealHand.exile_duration")
        movement = "exile_until_this_leaves(those())" if until else "exile(those())"
    value: Json = stated(head.get("card_filter")) or dict[str, object](type="Any")
    if value.get("type") == "None":
        value = dict[str, object](type="Any")
    said = found["quality"].strip().lower()
    suffix = (found["suffix"] or "").lower()
    if suffix or said != quality(value).lower():
        raise reject("effect:RevealHand.chooser")
    if found["article"].lower() != ("an" if said[:1] in "aeiou" and said else "a"):
        raise reject("effect:RevealHand.chooser")
    card = card_filter(value, build)
    subject, look = hand_shown(shown, head, build)
    player = subject.players
    effects = [look, choose_one(player, in_zone("Hand", player, card)), movement]
    child = nodes[1].fields.get("sub_ability")
    rest = text[found.end() :].strip()
    if random:
        # "then discards a card at random" is the next link.
        extra = Node(child, "ability")
        then = link_of(extra)
        if (
            then.get("type") != "Discard"
            or then.get("random") is not True
            or then.get("count") != {"type": "Fixed", "value": 1}
            or set(then) != {"type", "random", "count", "target"}
            or tag(then.get("target")) != "DeclaredPlayer"
            or extra.fields.get("sub_ability") is not None
            or rest
        ):
            raise reject("effect:RevealHand.discard")
        effects.append(f"discard_at_random({player}, Amount::Fixed(1))")
    else:
        effects.extend(b7.continuation(child, build, rest))
    return f"sequence(&[{', '.join(effects)}])"


def hand_shown(shown: re.Match[str], head: Json, build: Build) -> tuple[Target, str]:
    reveals = shown["reveal"] is not None
    if bool(head.get("reveal")) != reveals:
        raise reject("effect:RevealHand.reveal")
    extra = set(head) - {"type", "target", "card_filter", "reveal"}
    if extra:
        raise reject(f"effect:RevealHand.{sorted(extra)[0]}")
    subject = player_of(shown["reveal"] or shown["look"], head.get("target"), build)
    if subject.spec:
        build.add_target(subject.spec)
    cards = f"hand_of(&{subject.players})"
    return subject, f"reveal({cards})" if reveals else f"look_at(you(), {cards})"


def whole(head: Json, build: Build) -> None:
    if head.get("card_filter") not in (None, {"type": "None"}):
        raise reject("effect:RevealHand.card_filter")


def of_hand(value: Json, owner: str, build: Build) -> str:
    """A filter of the cards in the revealed hand."""
    if value.get("type") == "Or":
        parts = [of_hand(stated(m), owner, build) for m in items(value["filters"])]
        return f"Filter::AnyOf(&[{', '.join(parts)}])"
    properties = [stated(p) for p in items(value.get("properties", []))]
    held: list[Json] = [{"type": "InZone", "zone": "Hand"}]
    held.append({"type": "Owned", "controller": owner})
    if value.get("type") != "Typed" or any(p not in properties for p in held):
        raise reject("effect:RevealHand.counted")
    rest = [p for p in properties if p not in held]
    types = [t for t in items(value.get("type_filters", [])) if t != "Card"]
    if len(rest) == 1 and not types and set(rest[0]) == {"type", "color"}:
        if rest[0]["type"] != "HasColor" or rest[0]["color"] not in COLOURS:
            raise reject("effect:RevealHand.counted")
        coloured = Node(
            {"type": "Typed", "type_filters": [], "properties": rest}, "target"
        )
        return filter_of(coloured, build)
    if rest or len(types) != 1:
        raise reject("effect:RevealHand.counted")
    return filter_of(Node({"type": "Typed", "type_filters": types}, "target"), build)


def words_of(value: object) -> list[str]:
    """The colour or subtype word of each member of a counted `Or`."""
    words: list[str] = []
    for member in items(stated(value).get("filters")):
        node = stated(member)
        for entry in items(node.get("type_filters", [])):
            if isinstance(entry, dict):
                words.append(str(cast(Json, entry).get("Subtype")).lower())
        for prop in items(node.get("properties", [])):
            if stated(prop).get("type") == "HasColor":
                words.append(str(stated(prop)["color"]).lower())
    return words


def counted(nodes: list[Node], build: Build, head: Json, text: str) -> str | None:
    """A card, life or damage for each card in the revealed hand."""
    shown = HAND.search(text)
    if shown is None or len(nodes) != 2:
        return None
    rest = text[shown.end() :]
    each = EACH_CARD.fullmatch(rest)
    size = HAND_SIZE.fullmatch(rest)
    per = PER_CARD.fullmatch(rest)
    if not (each or size or per):
        return None
    move = link_of(nodes[1])
    whole(head, build)
    subject, look = hand_shown(shown, head, build)
    player = subject.players
    amount = stated(stated(move.get("amount", move.get("count"))).get("qty"))
    if size:
        if amount != {
            "type": "TargetZoneCardCount",
            "zone": "Hand",
            "scope": "TargetPlayer",
        } or set(move) != {"type", "amount"}:
            raise reject("effect:RevealHand.counted")
        total = f"Amount::Count(&hand_of(&{player}))"
        after = f"Effect::GainLife {{ player: you(), amount: {total} }}"
        expected = "GainLife"
    else:
        value = stated(amount.get("filter"))
        if set(amount) != {"type", "filter"} or amount["type"] != "ObjectCount":
            raise reject("effect:RevealHand.counted")
        owner = "TargetPlayer" if each else "ScopedPlayer"
        card = of_hand(value, owner, build)
        total = f"Amount::Count(&{in_zone('Hand', player, card)})"
        if each:
            said = [each["first"].lower(), each["second"].lower()]
            if words_of(value) != said or move.get("target") != {"type": "Controller"}:
                raise reject("effect:RevealHand.counted")
            after = f"Effect::Draw {{ player: you(), count: {total} }}"
            expected = "Draw"
        else:
            colour = cast(re.Match[str], per)["colour"].lower()
            named = words_of({"filters": [value]})
            if named != [colour] or tag(move.get("target")) != "DeclaredPlayer":
                raise reject("effect:RevealHand.counted")
            after = (
                f"Effect::DealDamage {{ to: Recipients::Players({player}), "
                f"amount: {total} }}"
            )
            expected = "DealDamage"
    if move.get("type") != expected or nodes[1].fields.get("sub_ability") is not None:
        raise reject("effect:RevealHand.counted")
    return f"sequence(&[{look}, {after}])"


def moved_all(nodes: list[Node], build: Build, head: Json, text: str) -> str | None:
    """Every card of a kind leaves the hand, or a chosen one the hand or graveyard."""
    shown = HAND.search(text)
    if shown is None:
        return None
    rest = text[shown.end() :]
    either, exiled = EITHER_ZONE.match(rest), EXILE_ALL.match(rest)
    discarded, cast_one = DISCARD_ALL.match(rest), CAST_AMONG.match(rest)
    if not (either or exiled or discarded or cast_one):
        return None
    whole(head, build)
    move = link_of(nodes[1], "optional", "target_choice_timing")
    child = nodes[1].fields.get("sub_ability")
    if either:
        then = link_of(Node(child, "ability"))
        if move != {
            "type": "ChooseFromZone",
            "count": 1,
            "zone": "Graveyard",
            "additional_zones": ["Hand"],
            "zone_owner": "TargetedPlayer",
            "filter": {"type": "Typed", "type_filters": ["Card", {"Non": "Land"}]},
            "chooser": "Controller",
            "candidate_source": "Direct",
        } or then != {
            "type": "ChangeZone",
            "destination": "Exile",
            "target": {"type": "ParentTarget"},
        }:
            raise reject("effect:RevealHand.chooser")
        if cast(Json, child).get("sub_ability") is not None or len(nodes) != 3:
            raise reject("effect:RevealHand.chooser")
    elif child is not None or len(nodes) != 2:
        raise reject("effect:RevealHand.sub_ability")
    subject, look = hand_shown(shown, head, build)
    player = subject.players
    if either:
        cards = (
            f"Objects::And(&{in_zone('Graveyard', player, 'nonland()')}, "
            f"&{in_zone('Hand', player, 'nonland()')})"
        )
        effects = [look, choose_one(player, cards), "exile(those())"]
    elif exiled:
        if move != {
            "type": "ChangeZoneAll",
            "destination": "Exile",
            "target": {
                "type": "Typed",
                "type_filters": ["Card", {"Non": "Creature"}, {"Non": "Land"}],
                "controller": "TargetPlayer",
                "properties": [{"type": "InAnyZone", "zones": ["Hand", "Graveyard"]}],
            },
        }:
            raise reject("effect:RevealHand.exile")
        card = "Filter::Not(&Filter::Types(Types::CREATURE.union(Types::LAND)))"
        cards = (
            f"Objects::And(&{in_zone('Hand', player, card)}, "
            f"&{in_zone('Graveyard', player, card)})"
        )
        effects = [look, f"exile({cards})"]
    elif discarded:
        kind = discarded["kind"]
        value = {"type": "Typed", "type_filters": [{"Subtype": kind}]}
        count = stated(stated(move.get("count")).get("qty"))
        if (
            move.get("type") != "Discard"
            or set(move) != {"type", "count", "target", "filter"}
            or move.get("filter") != value
            or count
            != {
                "type": "ZoneCardCount",
                "zone": "Hand",
                "filter": value,
                "scope": "ScopedPlayer",
            }
        ):
            raise reject("effect:RevealHand.discard")
        card = filter_of(Node(value, "target"), build)
        effects = [look, f"discard_cards({in_zone('Hand', player, card)})"]
    else:
        if (
            move.get("type") != "CastFromZone"
            or move.get("without_paying_mana_cost") is not True
            or move.get("mode") != "Cast"
            or set(move) != {"type", "target", "without_paying_mana_cost", "mode"}
            or nodes[1].fields.get("optional") is not True
        ):
            raise reject("effect:RevealHand.cast")
        effects = [look, f"may_cast_free(you(), hand_of(&{player}))"]
    return f"sequence(&[{', '.join(effects)}])"


def at_random(nodes: list[Node], build: Build, head: Json, text: str) -> str | None:
    """A card at random, and damage or life for its mana value."""
    if head.get("random") is not True:
        return None
    if THEIR_VALUE not in text:
        return None
    code = Node(dict(head), "effect")
    code.take("type")
    subject, shown, end = revealed_random(code, build, text)
    rest = text[end:]
    if not subject.players:
        raise reject("effect:RevealHand.target")
    move = link_of(nodes[1], "activation_restrictions")
    value = {
        "type": "Ref",
        "qty": {"type": "ObjectManaValue", "scope": {"type": "Demonstrative"}},
    }
    if len(nodes) != 2 or move.get("amount") != value:
        raise reject("effect:RevealHand.random")
    total = "Amount::ManaValue(those())"
    player = subject.players
    kind = move.get("type")
    damage = re.fullmatch(
        r"\. .+? deals damage (?:equal to that card's mana value to that player|"
        r"to that player equal to that card's mana value)\.(?:[^.]*\.)?",
        rest,
    )
    if kind == "DealDamage" and damage and tag(move.get("target")) == "DeclaredPlayer":
        after = (
            f"Effect::DealDamage {{ to: Recipients::Players({player}), "
            f"amount: {total} }}"
        )
    elif (
        kind == "GainLife"
        and set(move) == {"type", "amount"}
        and re.fullmatch(
            r"\. you gain life equal to that card's mana value\.", rest, re.I
        )
    ):
        after = f"Effect::GainLife {{ player: you(), amount: {total} }}"
    elif (
        kind == "LoseLife"
        and tag(move.get("target")) == "DeclaredPlayer"
        and re.fullmatch(
            r", then loses life equal to that card's mana value\.", rest, re.I
        )
    ):
        after = f"Effect::LoseLife {{ player: {player}, amount: {total} }}"
    else:
        raise reject("effect:RevealHand.random")
    if subject.spec:
        build.add_target(subject.spec)
    return f"sequence(&[{shown}, {after}])"


def reveal_chain(nodes: list[Node], build: Build) -> str | None:
    if len(nodes) < 2 or build.scope.duration is not None or build.scope.all_players:
        return None
    head = stated(nodes[0].fields.get("effect"))
    if head.get("type") != "RevealHand":
        return None
    for key in ("condition", "duration", "optional_targeting"):
        if nodes[0].fields.get(key):
            return None
    text = b7.description(build)
    for read in (at_random, chosen, counted, moved_all):
        try:
            # A shape this module does not read is left for the older folds to name.
            if read(nodes, copy.deepcopy(build), head, text) is None:
                continue
        except Unsupported:
            return None
        return read(nodes, build, head, text)
    return None


PREFIX_FOLDS.readers.insert(0, lone_reveal)
FOLDS.readers.insert(0, reveal_chain)

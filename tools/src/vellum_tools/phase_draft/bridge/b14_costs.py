"""The costs the older readers refuse: objects chosen by colour, supertype, "nontoken" or
alternatives, a number of them, X of them, the whole hand, the object itself returned to hand,
exert, and counters put on the object itself.

Each reader here runs only where the reader that was registered first refuses the node, so
the drafts those readers make do not change. The engine pays fewer costs than the
vocabulary says (`vellum_kernel`'s `payable`), so a shape it does not pay stays
`Unsupported`: a random discard, a revealed card, a sacrificed X, two sacrifices in one
activation cost and exert in a mana ability.

Phase drops words from costs, so each chosen object is accepted only where the Oracle text
says exactly the words that the filter accounts for, as `cost_words` requires.
"""

from __future__ import annotations

import re
from dataclasses import dataclass
from typing import cast

from .. import costs
from ..build import Build
from ..cost_words import COUNT_WORDS, NOUNS, SUBTYPE, plurals
from ..effects_players import counter_name
from ..node import TYPES, Json, Node, Unsupported, items, node_kind, tag
from ..registry import COSTS, PRODUCED, CostReader, ProducedReader
from ..targets import filter_of

NONE = "ManaCost::NONE"
NUMBER_WORDS: dict[str, int] = {
    **COUNT_WORDS,
    "eleven": 11,
    "twelve": 12,
    "thirteen": 13,
    "fourteen": 14,
    "fifteen": 15,
}
# The words that begin a new part of a cost, so that the list "an artifact, creature, or
# land" is not split at its commas.
PART_START: re.Pattern[str] = re.compile(
    r"\A(?:\{|Sacrifice |Tap |Untap |Exile |Discard |Return |Pay |Reveal |Put |Remove "
    r"|Exert |Mill |Collect |[+\u2212-]?\d)"
)
# The object the cost is on, as a cost names it: "this creature", or its name.
ITSELF: str = r"(?:this [\w ]+|[A-Z][\w' ,-]*)"
# "Threshold — {1}{B}: ..." begins with an ability word, which is no part of the cost.
ABILITY_WORD: re.Pattern[str] = re.compile(r"\A[A-Z][\w' ]* \u2014 ")
QUOTED: re.Pattern[str] = re.compile(r'"([^"]*)"')
# The card types no permanent has, which `NOUNS` does not spell.
CARD_TYPES: tuple[str, ...] = ("Instant", "Sorcery")
# A noun that the last alternative says for all of them: "a Spirit or Arcane card".
SHARED_NOUNS: frozenset[str] = (
    frozenset(NOUNS["Card"]) | frozenset(NOUNS["Permanent"]) | {"graveyard"}
)


@dataclass(frozen=True)
class Member:
    """One alternative of a filter: the sets of words of which the text must say one each,
    and the words it may say besides."""

    required: tuple[frozenset[str], ...]
    allowed: frozenset[str]


@dataclass(frozen=True)
class Read:
    code: str
    members: tuple[Member, ...]
    other: bool


def cost_texts(build: Build, verb: str) -> list[str]:
    """The words after `verb` in each cost of an activated ability of the face's text,
    quoted abilities included."""
    found: list[str] = []
    lines = build.oracle_lines or [build.description]
    for line in [*lines, *(q for line in lines for q in QUOTED.findall(line))]:
        head, colon, _ = line.partition(":")
        if not colon:
            continue
        head = ABILITY_WORD.sub("", head)
        parts: list[str] = []
        for piece in head.split(", "):
            if parts and not PART_START.match(piece):
                parts[-1] += f", {piece}"
            else:
                parts.append(piece)
        for part in parts:
            if part.lower().startswith(verb.lower() + " "):
                found.append(part[len(verb) + 1 :].strip())
    return found


def says(
    phrase: str, count: int | str, members: tuple[Member, ...], other: bool
) -> bool:
    """Whether `phrase` says `count` of exactly the objects `members` describe. `count` is
    "x" for an announced X."""
    words = [w.lower() for w in re.findall(r"[A-Za-z'-]+|,", phrase)]
    if not words:
        return False
    first, rest = words[0], words[1:]
    if count == "x":
        if first != "x":
            return False
    elif NUMBER_WORDS.get(first) != count:
        return False
    if first == "another":
        if not other:
            return False
    elif other:
        if rest[:1] != ["other"]:
            return False
        rest = rest[1:]
    segments: list[set[str]] = [set()]
    if len(members) == 1:
        segments[0] = set(rest)
    else:
        for word in " ".join(rest).replace("and or", "or").split():
            if word in (",", "or"):
                if segments[-1]:
                    segments.append(set())
            else:
                segments[-1].add(word)
    if len(segments) != len(members):
        return False
    for segment, member in zip(segments, members, strict=True):
        if not segment <= member.allowed:
            return False
        for options in member.required:
            shared = options <= SHARED_NOUNS and segments[-1] & options
            if not segment & options and not shared:
                return False
    return True


def confirm(build: Build, verb: str, count: int | str, read: Read, what: str) -> None:
    if any(
        says(phrase, count, read.members, read.other)
        for phrase in cost_texts(build, verb)
    ):
        return
    raise Unsupported(
        f"{what}: the Oracle text does not say the cost Phase gives",
        f"{what.replace(' ', '_')}@wording",
    )


def property_words(entry: object, what: str) -> list[str] | None:
    """The words a filter property is said with, or None for one not read in a cost."""
    if not isinstance(entry, dict):
        return None
    fields = cast(Json, entry)
    kind = fields.get("type")
    value = fields.get("value")
    if kind == "HasColor" and isinstance(fields.get("color"), str):
        return [str(fields["color"]).lower()]
    if kind == "HasSupertype" and isinstance(value, str):
        return [value.lower()]
    if kind == "NonToken":
        return ["nontoken"]
    if kind == "Untapped":
        return ["untapped"]
    if kind == "ColorCount" and fields.get("comparator") == "EQ":
        return ["colorless"] if fields.get("count") == 0 else None
    if kind == "WithKeyword" and isinstance(value, str):
        return ["with", value.lower()]
    if kind == "Named" and isinstance(fields.get("name"), str):
        names = re.findall(r"[A-Za-z'-]+", str(fields["name"]).lower())
        return ["named", *names]
    if kind == "IsChosenCreatureType":
        return ["of", "the", "chosen", "type"]
    return None


def noun_words(noun: str) -> frozenset[str]:
    return frozenset(NOUNS[noun])


def non_subtype(entry: Json) -> str | None:
    """The subtype of `{"Non": {"Subtype": ..}}`, "Token" apart."""
    inner = entry.get("Non")
    if not isinstance(inner, dict):
        return None
    subtype = cast(Json, inner).get("Subtype")
    if subtype == "Token" or not isinstance(subtype, str):
        return None
    return subtype if SUBTYPE.match(subtype) else None


def alternative(
    value: object, build: Build, zone: str | None, what: str, tail: tuple[str, ...]
) -> tuple[str, Member, bool]:
    """One `Typed` filter: its expression, the words it is said with and whether it says
    "another"."""
    slug = what.replace(" ", "_")
    node = Node(value, what)
    node.expect("type", "Typed", required=True)
    card = zone is not None
    required: list[frozenset[str]] = []
    allowed: set[str] = set(tail)
    kinds: list[object] = []
    nouns = 0

    def need(words: frozenset[str]) -> None:
        required.append(words)
        allowed.update(words)

    for entry in items(node.take("type_filters")):
        if isinstance(entry, str) and entry in CARD_TYPES:
            noun = frozenset({entry.lower(), f"{entry.lower()}s"})
            need(noun | {"sorceries"} if entry == "Sorcery" else noun)
            kinds.append(entry)
            nouns += 1
        elif isinstance(entry, str) and entry in TYPES:
            need(noun_words(entry))
            kinds.append(entry)
            nouns += 1
        elif entry == "Permanent" and not card:
            need(noun_words("Permanent"))
            nouns += 1
        elif entry == "Card" and card:
            continue
        elif isinstance(entry, dict) and set(cast(Json, entry)) == {"Subtype"}:
            subtype = cast(Json, entry)["Subtype"]
            if not isinstance(subtype, str) or not SUBTYPE.match(subtype):
                raise Unsupported(
                    f"{what}: subtype {subtype!r}", f"{slug}.type_filters"
                )
            need(frozenset(plurals(subtype)))
            kinds.append(entry)
            nouns += 1
        elif isinstance(entry, dict) and (word := non_subtype(cast(Json, entry))):
            need(frozenset({f"non-{word.lower()}"}))
            kinds.append(entry)
        elif entry == {"Non": "Land"} or entry == {"Non": "Creature"}:
            need(frozenset({f"non{str(cast(Json, entry)['Non']).lower()}"}))
            kinds.append(entry)
        elif entry == {"Non": {"Subtype": "Token"}}:
            need(frozenset({"nontoken"}))
            kinds.append(entry)
        else:
            raise Unsupported(
                f"{what}.type_filters: unsupported {entry!r}", f"{slug}.type_filters"
            )
    other = False
    token = False
    properties: list[object] = []
    for entry in items(node.take("properties", [])):
        kind = tag(entry)
        if kind == "Another":
            other = True
        elif kind == "Token" and not card:
            need(noun_words("Token"))
            properties.append(entry)
            token = True
        elif (
            kind == "InZone"
            and card
            and isinstance(entry, dict)
            and cast(Json, entry).get("zone") == zone
        ):
            continue
        else:
            words = property_words(entry, what)
            if words is None:
                raise Unsupported(
                    f"{what}.properties: unsupported {kind}", node_kind(slug, kind)
                )
            for word in words:
                need(frozenset({word}))
            properties.append(entry)
    controller = node.take("controller")
    if controller == "You":
        if not card:
            allowed.update({"you", "control"})
    elif controller is not None:
        raise Unsupported(
            f"{what}.controller: unsupported {controller!r}", f"{slug}.controller"
        )
    node.finish()
    if card:
        allowed.update(NOUNS["Card"])
        if not token:
            required.append(noun_words("Card"))
    elif not nouns and not token:
        need(noun_words("Permanent"))
    filtered = Node(
        {
            "type": "Typed",
            "type_filters": kinds,
            "controller": "You" if controller == "You" and not card else None,
            "properties": properties,
        },
        what,
    )
    filtered.take("type")
    code = filter_of(filtered, build)
    filtered.finish()
    return code, Member(tuple(required), frozenset(allowed)), other


def read_filter(
    value: object,
    build: Build,
    what: str,
    zone: str | None = None,
    tail: tuple[str, ...] = (),
) -> Read:
    """A `Typed` filter, or an `Or` of them read as `Filter::AnyOf`."""
    slug = what.replace(" ", "_")
    if value is None and zone is not None:
        cards = noun_words("Card")
        member = Member((cards,), cards | frozenset(tail))
        return Read("Filter::Any", (member,), False)
    branches = [value]
    if tag(value) == "Or":
        union = Node(value, what)
        union.take("type")
        branches = items(union.take("filters"))
        union.finish()
        if len(branches) < 2:
            raise Unsupported("cost: an Or of fewer than two", f"{slug}.filters")
    read = [alternative(branch, build, zone, what, tail) for branch in branches]
    others = {other for _, _, other in read}
    if len(others) != 1:
        raise Unsupported("cost: another of only some", f"{slug}.another")
    codes = [code for code, _, _ in read]
    code = codes[0] if len(codes) == 1 else f"Filter::AnyOf(&[{', '.join(codes)}])"
    return Read(code, tuple(member for _, member, _ in read), others == {True})


def chosen(build: Build, action: str, zone: str, read: Read, measure: str) -> str:
    build.uses.add(costs.CHOSEN_USE)
    return (
        f"CostPart::Chosen(CostAction::{action}, Chosen {{ zone: Zone::{zone}, "
        f"filter: {read.code}, other: {str(read.other).lower()}, "
        f"measure: Measure::{measure} }})"
    )


def sacrifice(node: Node, build: Build) -> tuple[str, list[str]]:
    count = costs.count_of(node)
    read = read_filter(node.take("target"), build, "cost target")
    confirm(build, "Sacrifice", count, read, "cost target")
    if count == 1:
        maker = "sacrifice_another" if read.other else "sacrifice"
        return NONE, [f"CostPart::{maker}({read.code})"]
    if read.other:
        return NONE, [
            chosen(build, "Sacrifice", "Battlefield", read, f"Count({count})")
        ]
    return NONE, [f"CostPart::sacrifice_n({read.code}, {count})"]


def tap_creatures(node: Node, build: Build) -> tuple[str, list[str]]:
    requirement = node.fields.get("requirement")
    if requirement is not None and requirement != {"requirement": "announced_x"}:
        data = Node(requirement, "cost.requirement")
        data.expect("requirement", "count", required=True)
        node.take("requirement")
        node.fields["count"] = data.take("count")
        data.finish()
    node.take("tap_display")
    announced = node.fields.get("requirement") is not None
    if announced:
        node.take("requirement")
    count: int | str = "x" if announced else costs.count_of(node)
    read = read_filter(node.take("filter"), build, "cost filter", tail=("untapped",))
    confirm(build, "Tap", count, read, "cost filter")
    if count == "x":
        if read.other:
            raise Unsupported("cost: tap X others", "TapCreatures.another")
        return NONE, [f"CostPart::tap_x({read.code})"]
    return NONE, [chosen(build, "Tap", "Battlefield", read, f"Count({count})")]


def may_tap(node: Node, build: Build) -> tuple[str, str]:
    """The cost and the words of "you may tap ..." as an effect resolves. The engine's
    optional tap takes a number of untapped permanents and can't exclude the object itself,
    so "another" is refused."""
    count = node.take("count")
    node.take("tap_display")
    read = read_filter(node.take("filter"), build, "PayCost filter", tail=("untapped",))
    node.finish()
    if type(count) is not int or read.other:
        raise Unsupported("PayCost: tap another", "PayCost.cost.another")
    for found in re.finditer(r"\b(?:may|unless you) tap ([^.]+?)\.", build.description):
        phrase = found.group(1)
        if says(phrase, count, read.members, False):
            build.uses.add(costs.CHOSEN_USE)
            part = chosen(build, "Tap", "Battlefield", read, f"Count({count})")
            return f"Cost::of(ManaCost::NONE, &[{part}])", f"tap {phrase}"
    raise Unsupported("PayCost: the text taps otherwise", "PayCost.cost@wording")


def discard(node: Node, build: Build) -> tuple[str, list[str]]:
    node.expect("random", False)
    node.expect("self_ref", False)
    if node.fields.get("count") == {"type": "Ref", "qty": {"type": "HandSize"}}:
        node.take("count")
        node.expect("filter", None)
        if "your hand" not in cost_texts(build, "Discard"):
            raise Unsupported("cost: not the whole hand", "Discard@wording")
        return NONE, ["CostPart::DiscardHand"]
    count = costs.count_of(node)
    value = node.take("filter")
    if value is None:
        if count != 1:
            raise Unsupported("cost: discard of several cards", "Discard.count")
        raise Unsupported(
            'cost: the Oracle text does not say "Discard a card"', "Discard@wording"
        )
    read = read_filter(value, build, "cost filter", "Hand")
    confirm(build, "Discard", count, read, "cost filter")
    if count == 1:
        return NONE, [f"CostPart::discard({read.code})"]
    return NONE, [chosen(build, "Discard", "Hand", read, f"Count({count})")]


def exile(node: Node, build: Build) -> tuple[str, list[str]]:
    zone = node.take("zone")
    # A card exiled from a hand is a spell's cost alone, which no activation pays.
    if zone not in (None, "Graveyard"):
        raise Unsupported(f"cost.zone: unsupported {zone!r}", f"Exile.zone:{zone}")
    announced = node.fields.get("count") == "X"
    if announced:
        node.take("count")
    count: int | str = "x" if announced else costs.count_of(node)
    tail = ("from", "your", "graveyard") if zone else ()
    read = read_filter(node.take("filter"), build, "cost filter", zone, tail)
    if zone:
        graveyard = frozenset({"graveyard"})
        read = Read(
            read.code,
            tuple(Member((*m.required, graveyard), m.allowed) for m in read.members),
            read.other,
        )
    confirm(build, "Exile", count, read, "cost filter")
    if count == "x":
        if zone is None or read.other:
            raise Unsupported("cost: exile X", "Exile.count")
        return NONE, [f"CostPart::exile_x_from_graveyard({read.code})"]
    maker = "exile_other" if read.other else "exile"
    place = f"Zone::{zone}" if zone else "Zone::Battlefield"
    return NONE, [f"CostPart::{maker}({count}, {place}, {read.code})"]


def activation_only(build: Build, what: str) -> None:
    if not build.cost_types:
        raise Unsupported(f"cost: {what} outside an activation", f"cost:{what}")
    build.non_graveyard_cost = True


def return_to_hand(node: Node, build: Build) -> tuple[str, list[str]]:
    count = costs.count_of(node)
    value = node.take("filter")
    if tag(value) == "SelfRef":
        node_of_self = Node(value, "cost filter")
        node_of_self.take("type")
        node_of_self.finish()
        activation_only(build, "ReturnToHand")
        if count != 1 or not any(
            re.fullmatch(rf"{ITSELF} to its owner's hand", phrase)
            for phrase in cost_texts(build, "Return")
        ):
            raise Unsupported("cost: return of itself", "ReturnToHand@wording")
        return NONE, ["CostPart::RETURN_THIS"]
    read = read_filter(
        value, build, "cost filter", tail=("to", "its", "owner's", "hand")
    )
    if count != 1 or read.other:
        raise Unsupported("cost: return of several or others", "ReturnToHand.count")
    confirm(build, "Return", 1, read, "cost filter")
    return NONE, [f"CostPart::return_to_hand({read.code})"]


def exert(node: Node, build: Build) -> tuple[str, list[str]]:
    """ "Exert [this creature]" as a cost of its own ability (CR 701.43a)."""
    activation_only(build, "Exert")
    if not any(
        re.fullmatch(r"(?:this [\w ]+|[A-Z][\w' ,-]+)", phrase)
        for phrase in cost_texts(build, "Exert")
    ):
        raise Unsupported("cost: the text exerts nothing", "Exert@wording")
    return NONE, ["CostPart::EXERT"]


def put_counter(node: Node, build: Build) -> tuple[str, list[str]] | None:
    """ "Put a -1/-1 counter on this creature" as a cost."""
    effect = node.fields.get("effect")
    if (
        tag(effect) != "PutCounter"
        or tag(cast(Json, effect).get("target")) != "SelfRef"
    ):
        return None
    body = Node(node.take("effect"), "cost.effect")
    body.take("type")
    body.expect("target", {"type": "SelfRef"}, required=True)
    body.expect("count", {"type": "Fixed", "value": 1}, required=True)
    kind = counter_name(body.take("counter_type"))
    body.finish()
    activation_only(build, "PutCounter")
    if not any(
        re.fullmatch(rf"an? [^ ]+ counter on {ITSELF}", phrase)
        for phrase in cost_texts(build, "Put")
    ):
        raise Unsupported("cost: counter wording", "EffectCost.PutCounter@wording")
    build.uses.add(costs.CHOSEN_USE)
    return NONE, [f"CostPart::This(CostAction::PutCounters({kind}, 1))"]


def two_sacrifices(parts: list[str]) -> bool:
    """Whether a sacrifice of a chosen permanent stands beside another part the engine can't
    pay with it: a second sacrifice, or the object itself leaving."""
    picked = [p for p in parts if p.startswith("CostPart::sacrifice")]
    leaving = ("CostPart::SACRIFICE", "CostPart::EXILE", "CostPart::RETURN_THIS")
    return len(picked) > 1 or bool(picked and any(p in leaving for p in parts))


def composite(reader: CostReader) -> CostReader:
    def read(node: Node, build: Build) -> tuple[str, list[str]]:
        mana, parts = reader(node, build)
        if build.cost_types and two_sacrifices(parts):
            raise Unsupported(
                "cost: two sacrifices in one activation", "cost:Sacrifice@two"
            )
        return mana, parts

    return read


def or_else(
    first: CostReader,
    then: CostReader | None,
) -> CostReader:
    """`first`, and `then` for a node that `first` refuses."""

    def read(node: Node, build: Build) -> tuple[str, list[str]]:
        fields = dict(node.fields)
        try:
            return first(node, build)
        except Unsupported:
            if then is None:
                raise
        node.fields = fields
        return then(node, build)

    return read


def effect_cost(reader: CostReader) -> CostReader:
    def read(node: Node, build: Build) -> tuple[str, list[str]]:
        found = put_counter(node, build)
        return reader(node, build) if found is None else found

    return read


def no_exert_mana(reader: ProducedReader) -> ProducedReader:
    """The mana solver pays no exert, so a mana ability with one is refused."""

    def read(node: Node, build: Build, payment: str) -> str:
        if "CostPart::EXERT" in payment:
            raise Unsupported("effect: exert for mana", "cost:Exert@mana")
        return reader(node, build, payment)

    return read


for _key, _new in (
    ("Sacrifice", sacrifice),
    ("TapCreatures", tap_creatures),
    ("Discard", discard),
    ("Exile", exile),
    ("ReturnToHand", return_to_hand),
):
    COSTS.readers[_key] = or_else(COSTS.readers[_key], _new)
COSTS.readers["Composite"] = composite(COSTS.readers["Composite"])
COSTS.readers["EffectCost"] = effect_cost(COSTS.readers["EffectCost"])
COSTS.register("Exert", exert)
for _key, _reader in list(PRODUCED.readers.items()):
    PRODUCED.readers[_key] = no_exert_mana(_reader)

"""Target nodes, and the filters of Phase's `Typed` targets."""

from __future__ import annotations

import re
from functools import cache
from typing import cast

from .. import card_store
from .build import Build, Target
from .node import COLORS, TYPES, Node, Unsupported, items, node_kind
from .registry import CONTROLLERS, PROPERTIES, TARGETS
from .subtypes import drop_implied_type, subtype_variants
from .target_counts import TargetCounts

STACK = {"type": "InZone", "zone": "Stack"}
ANOTHER = {"type": "Another"}
# The zones `Zone` names that a Phase `InZone` property may carry.
ZONES = ("Library", "Hand", "Battlefield", "Graveyard", "Exile", "Stack")
# The zone a targeted `InZone` property turns into a target kind. Vellum has no target kind
# for a card in a hand, a library or exile.
ZONE_KINDS = {
    "Stack": "Spell",
    "Graveyard": "GraveyardCard",
    "Battlefield": "Permanent",
}
CARD_TYPES: dict[str, str] = {
    **TYPES,
    "Instant": "Types::INSTANT",
    "Sorcery": "Types::SORCERY",
}
# "Enchanted creature" or "equipped permanent", singular: Phase's `EnchantedBy` and
# `EquippedBy` properties also stand for the plural "enchanted creatures you control", which
# `Objects::AttachedTo` does not say.
ATTACHED_WORDS: dict[str, re.Pattern[str]] = {
    word: re.compile(
        rf"\b{word} (?:creature|permanent|land|artifact|enchantment|planeswalker|battle)\b",
        re.IGNORECASE,
    )
    for word in ("enchanted", "equipped")
}
ATTACHMENTS = {"EnchantedBy": "enchanted", "EquippedBy": "equipped"}
# A triggered ability's Oracle text, after an ability word if it has one.
TRIGGER_OPENING: re.Pattern[str] = re.compile(
    r"^(?:[A-Z][^.—]*? — )?(?:When|Whenever|At)\b"
)


def generic_attachment(word: str, description: str) -> bool:
    """Whether the text speaks of any enchanted or equipped permanent ("target equipped
    creature", "equipped creatures"), not only the one the source is attached to."""
    found = re.findall(
        rf"(?:\b(target|an|a|each|all|another) )?\b{word} "
        r"(?:creature|permanent)(s)?\b",
        description,
        re.IGNORECASE,
    )
    return bool(found) and all(before or plural for before, plural in found)


def target(value: object, build: Build, up_to: TargetCounts | None = None) -> Target:
    """What a `target` field names. The caller adds `spec` to `build` once the effect
    that uses it is read."""
    if value is None and not up_to:
        return Target(players="you()")
    node = Node(value, "target")
    kind = node.take("type")
    if up_to and kind != "Typed":
        raise Unsupported(
            "ability.multi_target: expected a typed permanent target",
            "ability.multi_target@target",
        )
    if kind not in TARGETS:
        raise Unsupported(
            f"target.type: unsupported value {kind!r}", node_kind("target", kind)
        )
    result = TARGETS.reader(kind)(node, build, up_to)
    node.finish()
    return result


def objects_of(value: object, build: Build) -> str:
    """The `Objects` expression of a target field that names objects, adding its
    TargetSpec to the ability when it is targeted."""
    result = target(value, build)
    if not result.objects:
        raise Unsupported("target: expected objects")
    if result.spec:
        build.add_target(result.spec)
    return result.objects


def you(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    return Target(players="you()")


def player(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    return Target("TargetSpec::player()", players="target_player()", kind="Player")


def opponent(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    return Target("TargetSpec::opponent()", players="target_player()", kind="Player")


def any_target(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    return Target("TargetSpec::any_target()", kind="Any")


def this(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    return Target(objects="this()")


def permanent_ability(build: Build) -> bool:
    """Whether the ability being read is a triggered or activated one, from its Oracle text:
    "another target" there means a target other than its own source."""
    text = build.description
    return bool(text) and (TRIGGER_OPENING.match(text) is not None or ":" in text)


def attached(
    node: Node, build: Build, up_to: TargetCounts | None, properties: list[object]
) -> Target | None:
    """ "Enchanted creature" and "equipped creature" as a target: the permanent the source is
    attached to, which nothing targets."""
    kinds = [
        p["type"]
        for p in properties
        if isinstance(p, dict) and p.get("type") in ATTACHMENTS
    ]
    if not kinds:
        return None
    word = ATTACHMENTS[str(kinds[0])]
    if generic_attachment(word, build.description):
        return None
    if (
        len(properties) != 1
        or up_to
        or node.fields.get("controller") is not None
        or not ATTACHED_WORDS[word].search(build.description)
    ):
        raise Unsupported(
            f"target property: {kinds[0]} outside a singular {word} permanent",
            node_kind("target_property", kinds[0]),
        )
    types = items(node.take("type_filters"))
    if not types or any(t not in TYPES for t in types):
        raise Unsupported(
            f"target.type_filters: unsupported {types!r} beside {kinds[0]}",
            node_kind("target_property", kinds[0]),
        )
    node.take("properties")
    node.take("controller")
    return Target(objects="Objects::AttachedTo", kind="Permanent")


def untyped_target(node: Node, properties: list[object], build: Build) -> Target | None:
    """A `Typed` target that names no type and no controller: "target player" of a library
    search, and "any other target"."""
    text = build.description.lower()
    result: Target | None = None
    if not properties and "target player" in text:
        result = Target(
            "TargetSpec::player()", players="target_player()", kind="Player"
        )
    elif properties == [ANOTHER] and "any other target" in text:
        result = Target("TargetSpec::any_target().other()", "target()", kind="Any")
    if result is not None:
        for key in ("type_filters", "properties", "controller"):
            node.take(key)
    return result


def typed_target(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    types = items(node.fields.get("type_filters"))
    properties = items(node.fields.get("properties", []))
    controller = node.fields.get("controller")
    result = attached(node, build, up_to, properties)
    if result is not None:
        return result
    if not up_to and not types and not properties and controller == "Opponent":
        for key in ("type_filters", "properties", "controller"):
            node.take(key)
        return Target(
            "TargetSpec::opponent()", players="target_player()", kind="Player"
        )
    if not up_to and types == ["Creature"] and not properties and controller is None:
        for key in ("type_filters", "properties", "controller"):
            node.take(key)
        return Target("TargetSpec::creature()", "target()", kind="Permanent")
    if not up_to and not types and controller is None:
        special = untyped_target(node, properties, build)
        if special is not None:
            return special
    other = False
    # "Another target creature" of the ability's first target: its source can't be chosen.
    if ANOTHER in properties and permanent_ability(build) and not build.targets:
        node.fields["properties"] = [p for p in properties if p != ANOTHER]
        other = True
    kind, filters, typed = read_typed(node, build, targeted=True)
    # "Target token you control" names no card type: a token is a kind of its own.
    if (
        not typed
        and kind in ("Permanent", "GraveyardCard")
        and "Filter::Token" not in filters
    ):
        raise Unsupported(f"target.type_filters: no {kind} type")
    spec = target_spec(kind, filters, up_to)
    if other:
        spec += ".other()"
    return Target(spec, "target()", kind=kind)


def target_spec(kind: str, filters: list[str], up_to: TargetCounts | None) -> str:
    """The `TargetSpec` of a target kind and its filters."""
    filter_code = ", ".join(filters)
    if len(filters) > 1:
        filter_code = f"Filter::All(&[{filter_code}])"
    filter_code = filter_code or "Filter::Any"
    if up_to:
        if kind not in ("Permanent", "GraveyardCard"):
            raise Unsupported(
                "ability.multi_target: expected a permanent target",
                "ability.multi_target@target",
            )
        if up_to.least != 0 or up_to.most is None:
            raise Unsupported(
                'ability.multi_target: expected "up to" a number',
                "ability.multi_target@range",
            )
        if up_to.most == 1:
            return f"TargetSpec::up_to_one(TargetKind::{kind}, {filter_code})"
        return f"TargetSpec::up_to({up_to.most}, TargetKind::{kind}, {filter_code})"
    if kind == "Spell" and filter_code == "Filter::Any":
        return "TargetSpec::spell()"
    return f"TargetSpec::one(TargetKind::{kind}, {filter_code})"


def all_of(filters: list[str]) -> str:
    if len(filters) > 1:
        return f"Filter::All(&[{', '.join(filters)}])"
    return filters[0] if filters else "Filter::Any"


def any_of(options: list[list[str]]) -> str:
    """The filter that accepts what any one of `options` accepts, each a list of filters
    that must all hold. A term that reads a number or a target as the game runs ("with mana
    value X", "that targets a permanent you control") and that every option holds is written
    once, around the alternatives, since a definition may hold only one such term."""
    # "Creature or planeswalker an opponent controls that was dealt damage this turn": what
    # every alternative asks besides its type is said once.
    first, *others = options
    if (
        others
        and "Filter::DealtDamageThisTurn" in first[1:]
        and all(option[1:] == first[1:] for option in others)
        and all(option[0].startswith("Filter::Types(") for option in options)
    ):
        types = ", ".join(option[0] for option in options)
        return all_of([f"Filter::AnyOf(&[{types}])", *first[1:]])
    shared = [
        term
        for term in options[0]
        if (
            "_x()" in term
            or "StatValue::Amount" in term
            or term.startswith("Filter::Targets")
        )
        and all(term in other for other in options[1:])
    ]
    rest = [all_of([t for t in option if t not in shared]) for option in options]
    joined = f"Filter::AnyOf(&[{', '.join(rest)}])"
    return all_of([joined, *shared])


def read_typed(node: Node, build: Build, targeted: bool) -> tuple[str, list[str], bool]:
    """The target kind, the filters, and whether a card type narrowed them, of a `Typed`
    node's `type_filters`, `controller` and `properties`."""
    typed = bool(items(node.fields.get("type_filters")))
    kind, filters = typed_filters(node, build, targeted)
    return kind, filters, typed


def zone_of(properties: list[object]) -> tuple[str | None, list[object]]:
    """The zone of a `Typed` filter's `InZone` property, and its other properties."""
    zones: list[str] = []
    rest: list[object] = []
    for prop in properties:
        if isinstance(prop, dict) and prop.get("type") == "InZone":
            property_node = Node(prop, "target property")
            property_node.take("type")
            zone = property_node.take("zone")
            property_node.finish()
            if zone not in ZONES:
                raise Unsupported(
                    f"target property.zone: unsupported value {zone!r}",
                    "target_property:InZone",
                )
            zones.append(str(zone))
        else:
            rest.append(prop)
    if len(zones) > 1:
        raise Unsupported("target property: several zones", "target_property:InZone")
    return (zones[0] if zones else None), rest


def type_filter(
    entry: object, kind: str, zoned: bool, targeted: bool = True, cards: bool = False
) -> str:
    """The filter of one `type_filters` entry, or "" for one the target kind says:
    "Card" of a spell, a card in a zone, or any card an untargeted filter picks (its
    effect names the zone), "Permanent" of a permanent. With `cards`, the filter picks
    cards out of a library, where "Permanent" asks for a permanent card (CR 110.4a)."""
    if isinstance(entry, str):
        if entry in CARD_TYPES:
            return f"Filter::Types({CARD_TYPES[entry]})"
        if entry == "Card" and (
            kind in ("Spell", "GraveyardCard") or zoned or not targeted
        ):
            return ""
        if entry == "Permanent":
            if kind == "Permanent" and not zoned and not cards:
                return ""
            return "Filter::Types(Types::PERMANENT)"
    elif isinstance(entry, dict) and len(entry) == 1:
        ((key, value),) = entry.items()
        if key == "Non":
            inner = type_filter(value, "Permanent", True)
            if inner and value not in ("Card", "Permanent"):
                return f"Filter::Not(&{inner})"
        if key == "Subtype" and isinstance(value, str):
            return subtype_filter(value)
        if key == "AnyOf":
            # Imported here because the bridge module imports this one.
            from .bridge.b13_abilities import any_subtype

            return any_subtype(value, kind, zoned, targeted)
    raise Unsupported(
        f"target.type_filters: unsupported type {entry!r}",
        node_kind(
            "type_filters", next(iter(entry)) if isinstance(entry, dict) else entry
        ),
    )


def subtype_filter(name: str) -> str:
    """A `Subtype` entry. Phase also writes "Token" there, and "All Sliver" for every
    Sliver; any other word that is not a subtype is refused."""
    if name == "Token":
        return "Filter::Token"
    name = re.sub(r"^(?:All|Each) ", "", name)
    variants = subtype_variants()
    if name not in variants:
        raise Unsupported(
            f"target.type_filters: {name!r} is not a subtype", "type_filters:Subtype"
        )
    return f"Filter::Subtype(Subtype::{variants[name]})"


def typed_filters(
    node: Node, build: Build, targeted: bool = False, cards: bool = False
) -> tuple[str, list[str]]:
    """The target kind (`Spell`, `GraveyardCard` or `Permanent`) and the filters of a `Typed`
    node's `type_filters`, `controller` and `properties`. A targeted `InZone` property
    chooses the kind; an untargeted one is `Filter::InZone`."""
    drop_implied_type(node, build.description)
    types = items(node.take("type_filters"))
    zone, properties = zone_of(items(node.take("properties", [])))
    controller = node.take("controller")
    if "attacking or blocking" in build.description.lower():
        roles = [{"type": "Attacking"}, {"type": "Blocking"}]
        if sum(role in properties for role in roles) == 1:
            raise Unsupported(
                "Expected both combat roles on the same target",
                "properties:Attacking+Blocking",
            )
    kind = "Permanent"
    zone_filters: list[str] = []
    # Raised after the other properties are read, so a property that blocks the target for
    # its own reason is counted under that reason.
    refused: Unsupported | None = None
    if zone is not None:
        if targeted and zone not in ZONE_KINDS:
            refused = Unsupported(
                f"target property: a target in {zone}", f"target_property:InZone@{zone}"
            )
        elif targeted:
            kind = ZONE_KINDS[zone]
        elif zone == "Stack":
            kind = "Spell"
        else:
            zone_filters.append(f"Filter::InZone(Zone::{zone})")
    filters = [type_filter(t, kind, zone is not None, targeted, cards) for t in types]
    filters = [f for f in filters if f]
    if controller == "You":
        filters.append("Filter::Whose(&Players::You)")
    elif controller == "Opponent" and says_not_yours(build.description):
        # Phase writes "you don't control" as an opponent's. No player of Vellum has a
        # teammate, so both accept the same permanents, and this is the card's wording.
        filters.append("Filter::Not(&Filter::Whose(&Players::You))")
    elif controller == "Opponent":
        filters.append("Filter::Whose(&Players::EachOpponent)")
    elif controller in CONTROLLERS:
        # Empty where the reader says the controller on the `TargetSpec` instead.
        owner_filter = CONTROLLERS.reader(controller)(build, targeted)
        filters.extend([owner_filter] if owner_filter else [])
    elif controller is not None:
        raise Unsupported(f"target.controller: unsupported value {controller!r}")
    filters.extend(zone_filters)
    for prop in properties:
        property_node = Node(prop, "target property")
        key = property_node.take("type")
        if key not in PROPERTIES:
            raise Unsupported(
                f"target property.type: unsupported value {key!r}",
                node_kind("target_property", key),
            )
        expression = PROPERTIES.reader(key)(property_node, build)
        property_node.finish()
        if expression:
            filters.append(expression)
    if refused is not None:
        raise refused
    return kind, filters


def take_another(node: Node) -> bool:
    """Take `Another` off a `Typed` node's properties and say whether it was there: "another
    Dinosaur" is every Dinosaur but the object the ability belongs to, which the caller
    wraps in `Objects::Other`."""
    properties = items(node.fields.get("properties", []))
    if ANOTHER not in properties:
        return False
    node.fields["properties"] = [p for p in properties if p != ANOTHER]
    return True


def says_not_yours(description: str) -> bool:
    """Whether the text says "you don't control" and names no opponent."""
    text = description.lower()
    return "you don't control" in text and "opponent" not in text


def filter_of(node: Node, build: Build) -> str:
    """The `Filter` expression of a `Typed` node's `type_filters`, `controller` and
    `properties`."""
    _, filters = typed_filters(node, build)
    if len(filters) > 1:
        return f"Filter::All(&[{', '.join(filters)}])"
    return filters[0] if filters else "Filter::Any"


def card_filter_of(node: Node, build: Build) -> str:
    """`filter_of` for a filter of cards: a "permanent card" is one of a permanent type,
    where `filter_of` reads "permanent" as what every object on the battlefield is."""
    kinds = node.fields.get("type_filters")
    if not isinstance(kinds, list) or "Permanent" not in kinds:
        return filter_of(node, build)
    node.fields["type_filters"] = [
        k for k in cast(list[object], kinds) if k != "Permanent"
    ]
    rest = filter_of(node, build)
    permanent = "Filter::Types(Types::PERMANENT)"
    return (
        permanent if rest == "Filter::Any" else f"Filter::All(&[{permanent}, {rest}])"
    )


def bare_typed(member: object) -> str | None:
    """The one type of a `Typed` member that has no controller and no properties."""
    if (
        isinstance(member, dict)
        and member.get("type") == "Typed"
        and set(member) == {"type", "type_filters", "controller", "properties"}
        and member["controller"] is None
        and member["properties"] == []
        and isinstance(member["type_filters"], list)
        and len(member["type_filters"]) == 1
        and isinstance(member["type_filters"][0], str)
    ):
        return member["type_filters"][0]
    return None


def player_or_planeswalker(members: list[object]) -> Target | None:
    """ "Target player or planeswalker": `Or[Player, Typed Planeswalker]`."""
    if (
        len(members) == 2
        and members[0] == {"type": "Player"}
        and bare_typed(members[1]) == "Planeswalker"
    ):
        return Target(
            "TargetSpec::one(TargetKind::PermanentOrPlayer, "
            "Filter::Types(Types::PLANESWALKER))",
            "target()",
            kind="PermanentOrPlayer",
        )
    return None


def opponent_or_planeswalker(members: list[object]) -> Target | None:
    """ "Target opponent or planeswalker": `Or[Typed Opponent, Typed Planeswalker]`. The
    planeswalker may be anyone's, the caster's included."""
    opponent_only = {
        "type": "Typed",
        "type_filters": [],
        "controller": "Opponent",
        "properties": [],
    }
    if (
        len(members) == 2
        and members[0] == opponent_only
        and bare_typed(members[1]) == "Planeswalker"
    ):
        return Target(
            "TargetSpec::one(TargetKind::PermanentOrOpponent, "
            "Filter::Types(Types::PLANESWALKER))",
            "target()",
            kind="PermanentOrOpponent",
        )
    return None


def spell_or_permanent(members: list[object]) -> Target | None:
    """ "Target spell or permanent": `Or[Typed Card, Typed Permanent]`."""
    if (
        len(members) == 2
        and bare_typed(members[0]) == "Card"
        and bare_typed(members[1]) == "Permanent"
    ):
        return Target(
            "TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any)",
            "target()",
            kind="SpellOrPermanent",
        )
    return None


def stack_spell_or_permanent(members: list[object], build: Build) -> Target | None:
    """ "Target spell or permanent" where `shapes` has written Phase's `StackSpell` as a
    "Card" on the stack, with what both must pass ("with mana value 1 or greater")."""
    if len(members) != 2 or not all(isinstance(m, dict) for m in members):
        return None
    spell, permanent = cast(list[dict[str, object]], members)
    shared = items(permanent.get("properties", []))
    if (
        spell.get("type_filters") not in (["Card"], [])
        or permanent.get("type_filters") != ["Permanent"]
        or spell.get("controller") is not None
        or permanent.get("controller") is not None
        or spell.get("properties") != [STACK, *shared]
    ):
        return None
    node = Node(dict(permanent), "target")
    node.take("type")
    filter_code = filter_of(node, build)
    node.finish()
    return Target(
        f"TargetSpec::one(TargetKind::SpellOrPermanent, {filter_code})",
        "target()",
        kind="SpellOrPermanent",
    )


def or_target(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    """ "Target artifact or enchantment": one target of the members' shared kind, whose filter
    is any of the members' filters."""
    if up_to:
        raise Unsupported(
            "ability.multi_target: expected a typed permanent target",
            "ability.multi_target@target",
        )
    kinds: set[str] = set()
    options: list[list[str]] = []
    members = items(node.take("filters"))
    special = (
        player_or_planeswalker(members)
        or opponent_or_planeswalker(members)
        or spell_or_permanent(members)
        or stack_spell_or_permanent(members, build)
    )
    if special:
        return special
    # "Another target artifact or creature" of a permanent's first target: every member
    # says `Another`, and the source can't be chosen. Otherwise `Another` is left for the
    # property reader to reject.
    other = (
        bool(members)
        and permanent_ability(build)
        and not build.targets
        and all(
            isinstance(m, dict) and ANOTHER in items(m.get("properties", []))
            for m in members
        )
    )
    for member in members:
        part = Node(member, "target")
        tag = part.take("type")
        if tag != "Typed":
            raise Unsupported(
                f"target:Or member {tag!r}", node_kind("target:Or.filters", tag)
            )
        if other:
            take_another(part)
        kind, filters, typed = read_typed(part, build, targeted=True)
        part.finish()
        if not typed and kind != "Spell":
            raise Unsupported("target:Or member with no type", "target:Or.filters")
        kinds.add(kind)
        options.append(filters)
    if len(kinds) != 1 or len(options) < 2:
        raise Unsupported("target:Or of different kinds", "target:Or.kinds")
    (kind,) = kinds
    filter_code = any_of(options)
    spec = f"TargetSpec::one(TargetKind::{kind}, {filter_code})"
    return Target(spec + ".other()" if other else spec, "target()", kind=kind)


def controller_of_parent(
    node: Node, build: Build, up_to: TargetCounts | None
) -> Target:
    """ "Its controller", of the one object the ability targeted."""
    first = build.targets[0] if build.targets else ""
    if (
        len(build.targets) != 1
        or ".range(" in first
        or "controller" not in build.description.lower()
        or not first.startswith(
            ("TargetSpec::creature", "TargetSpec::one(TargetKind::Permanent")
        )
    ):
        raise Unsupported(
            "target: ParentTargetController without exactly one permanent target",
            "target:ParentTargetController",
        )
    spec = build.parent_target()
    return Target(
        players=f"controller_of({'target()' if spec == 0 else f'nth_target({spec})'})"
    )


def tapped(node: Node, build: Build) -> str:
    return "Filter::Tapped"


def untapped(node: Node, build: Build) -> str:
    return "Filter::Not(&Filter::Tapped)"


def token(node: Node, build: Build) -> str:
    return "Filter::Token"


def owned(node: Node, build: Build) -> str:
    players = {"You": "Players::You", "Opponent": "Players::EachOpponent"}
    who = node.take("controller")
    if not isinstance(who, str) or who not in players:
        raise Unsupported(
            f"target property.controller: unsupported value {who!r}",
            "target_property:Owned",
        )
    return f"Filter::Owned(&{players[str(who)]})"


@cache
def card_names() -> frozenset[str]:
    with card_store.Store() as store:
        return frozenset(store.names("card"))


def not_color(node: Node, build: Build) -> str:
    color = node.take("color")
    if not isinstance(color, str) or color not in COLORS or color == "Colorless":
        raise Unsupported(f"target property.color: unsupported value {color!r}")
    return f"Filter::Not(&Filter::Colors(Colors::{color.upper()}))"


for _key, _reader in (
    ("Controller", you),
    ("Player", player),
    ("Opponent", opponent),
    ("Any", any_target),
    ("SelfRef", this),
    ("Typed", typed_target),
    ("Or", or_target),
    ("ParentTargetController", controller_of_parent),
):
    TARGETS.register(_key, _reader)
for _key, _property in (
    ("Tapped", tapped),
    ("Untapped", untapped),
    ("Token", token),
    ("Owned", owned),
    ("NotColor", not_color),
):
    PROPERTIES.register(_key, _property)

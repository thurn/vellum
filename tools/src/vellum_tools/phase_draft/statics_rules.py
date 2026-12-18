"""Static abilities that change a rule rather than the objects they affect, and the
effects that change one for a while.

Phase writes "This creature can't block." as a static ability whose `mode` is
`CantBlock` and whose `affected` is `SelfRef`; Vellum says it as `Ability::rule_change` of
a `RuleChange` (`continuous/rule_change.rs`). Each mode here is read only for the subjects
the engine checks it of (`RuleKind::of` in `vellum_kernel`): blocking, being blocked,
attacking each combat and untapping as rules of the creature itself, and "can't attack"
also of the creatures a filter accepts.

A `GenericEffect` that grants one of these modes for a while ("Target creature can't be
blocked this turn") becomes `change_rule(&RuleChange { .. }, <duration>)`, and one that
grants a `Continuous` static ability becomes `modify(..)` (`statics.generic_effect`).
"Doesn't untap during its controller's next untap step" is `skip_next_untap(..)`.

`ReduceCost` is read for "[Quality] spells [you] cast cost {N} less to cast.", whose
generic reduction and spell filter Phase keeps; any other wording is refused, since
Phase writes "This spell costs {N} less" with the same fields.
"""

from __future__ import annotations

import re

from .build import Ability, Build
from .node import TYPES, Node, Unsupported, items, number, tag
from .registry import (
    GENERIC_EFFECT_MODES,
    PROPERTIES,
    STATIC_MODES,
    AbilityReader,
    Reader,
)
from .statics import (
    effect_objects,
    effect_until,
    generic_effect,
    static_objects,
    subtype_filter,
)

# The card types a spell filter names, with the two that are never permanents.
SPELL_TYPES: dict[str, str] = {
    **TYPES,
    "Instant": "Types::INSTANT",
    "Sorcery": "Types::SORCERY",
}
# Who casts the spells a cost reduction applies to, by the `controller` of its `affected`.
CASTERS: dict[object, str] = {
    "You": "Players::You",
    None: "Players::EachPlayer",
    "Opponent": "Players::EachOpponent",
}
# The words that name the permanent with the ability.
SELF: re.Pattern[str] = re.compile(r"^(?:~|This \w+\b|It\b)|^As long as .*, (?:~|it\b)")
REDUCTION: re.Pattern[str] = re.compile(
    r"(?:[A-Z][\w ,-]* )?[Ss]pells(?: you cast| your opponents cast)? cost \{(\d+)\} less "
    r"to cast\."
)


def rule(what: str, when: str) -> str:
    return f"RuleChange {{ players: Players::You, what: {what}, when: When::{when} }}"


def quiet(node: Node, kind: str) -> None:
    """The fields of a rule-changing static ability that name no zone or layer."""
    for key in ("affected_zone", "effect_zone"):
        node.expect(key, None)
    node.expect("active_zones", [])
    node.expect("characteristic_defining", False)
    node.expect("modifications", [])


def creature_rule(
    what: str, when: str, kind: str, subjects: frozenset[str]
) -> AbilityReader:
    """A static ability that changes `what` of its `affected`, `{objects}` in `what`,
    when that subject is one of `subjects` (`This`, `AttachedTo`, `All`)."""

    def read(node: Node, build: Build) -> Ability:
        quiet(node, kind)
        objects = static_objects(node.take("affected"), build)
        subject = (
            "This"
            if objects == "Objects::This"
            else (
                "AttachedTo"
                if objects == "Objects::AttachedTo"
                else "All" if objects.startswith("permanents(") else "Other"
            )
        )
        if subject not in subjects:
            raise Unsupported(
                f"{kind}: unsupported subject {objects}", f"{kind}.affected:{subject}"
            )
        # Phase writes some rules about other creatures ("Except for creatures named ~,
        # creatures you control can't attack.") with the subject `SelfRef`.
        if subject == "This" and not SELF.search(build.description):
            raise Unsupported(
                f"{kind}: the text names another subject", f"{kind}.affected@text"
            )
        return Ability(
            f"Ability::rule_change(&{rule(what.replace("{objects}", objects), when)})"
        )

    return read


def cant_attack_static(node: Node, build: Build) -> Ability:
    return creature_rule(
        "Governed::Attack { attackers: {objects}, unless_defender_controls: None }",
        "Never",
        "CantAttack",
        frozenset({"This", "All"}),
    )(node, build)


def spell_filter(value: object, build: Build) -> str:
    """The `Filter` of the spells a cost reduction applies to."""
    kind = "ReduceCost.spell_filter"
    if value is None:
        return "Filter::Any"
    node = Node(value, kind)
    shape = node.take("type")
    if shape == "Or":
        filters = [spell_filter(f, build) for f in items(node.take("filters"))]
        node.finish()
        plain = [re.fullmatch(r"Filter::Types\((.+)\)", f) for f in filters]
        if all(plain):
            return f"Filter::Types({'.union('.join(m.group(1) for m in plain if m)}{')' * (len(plain) - 1)})"
        return f"Filter::AnyOf(&[{', '.join(filters)}])"
    if shape != "Typed":
        raise Unsupported(f"{kind}: unsupported {shape!r}", f"{kind}:{shape}")
    node.expect("controller", None)
    parts: list[str] = []
    for entry in items(node.take("type_filters")):
        if entry == "Card":
            continue
        if isinstance(entry, str) and entry in SPELL_TYPES:
            parts.append(f"Filter::Types({SPELL_TYPES[entry]})")
        elif (
            isinstance(entry, dict)
            and set(entry) == {"Non"}
            and entry["Non"] in SPELL_TYPES
        ):
            parts.append(f"Filter::Not(&Filter::Types({SPELL_TYPES[entry['Non']]}))")
        elif isinstance(entry, dict) and set(entry) == {"Subtype"}:
            parts.append(subtype_filter(entry, kind))
        else:
            raise Unsupported(f"{kind}: unsupported type {entry!r}", f"{kind}.type")
    for prop in items(node.take("properties", [])):
        name = tag(prop)
        # A face-down spell has no qualities but those that make it face down, which
        # `Filter::FaceDown` reads of a permanent, not of a spell being cast.
        if name != "HasColor":
            raise Unsupported(
                f"{kind}: unsupported property {prop!r}",
                f"properties:{name}.spell_filter",
            )
        property_node = Node(prop, "target property")
        property_node.take("type")
        parts.append(PROPERTIES.reader(name)(property_node, build))
        property_node.finish()
    node.finish()
    if not parts:
        return "Filter::Any"
    return parts[0] if len(parts) == 1 else f"Filter::All(&[{', '.join(parts)}])"


COUNTER_SELF: re.Pattern[str] = re.compile(r"This spell can't be countered\.")
COUNTER_SPELLS: re.Pattern[str] = re.compile(
    r"(?:[A-Z][\w ,'-]* )?[Ss]pells you control can't be countered\."
)


def cant_be_countered(node: Node, build: Build) -> Ability:
    """ "This spell can't be countered." is `Governed::Counter(Objects::This)` and
    "[Quality] spells you control can't be countered." the same of the spells on the
    stack that the filter accepts, both `When::Never`."""
    kind = "CantBeCountered"
    quiet(node, kind)
    affected = Node(node.take("affected"), f"{kind}.affected")
    shape = affected.take("type")
    text = build.description.strip()
    if shape == "SelfRef":
        affected.finish()
        if COUNTER_SELF.fullmatch(text) is None:
            raise Unsupported(f"{kind}: unsupported wording", f"{kind}.wording")
        return Ability(
            "Ability::rule_change(&RuleChange { players: Players::EachPlayer, "
            "what: Governed::Counter(Objects::This), when: When::Never })"
        )
    if shape != "Typed":
        raise Unsupported(f"{kind}: unsupported {shape!r}", f"{kind}.affected:{shape}")
    # Only the spells their controller casts: the filter's own controller is the
    # player the rule is about, so it is moved to `players`.
    if affected.take("controller") != "You" or COUNTER_SPELLS.fullmatch(text) is None:
        raise Unsupported(f"{kind}: unsupported wording", f"{kind}.wording")
    spells = spell_filter(
        {
            "type": "Typed",
            "type_filters": affected.take("type_filters"),
            "controller": None,
            "properties": affected.take("properties", []),
        },
        build,
    )
    affected.finish()
    return Ability(
        "Ability::rule_change(&RuleChange { players: Players::You, what: "
        f"Governed::Counter(Objects::All {{ zone: Zone::Stack, filter: {spells} }}), "
        "when: When::Never })"
    )


def reduce_cost(node: Node, build: Build) -> Ability:
    """ "[Quality] spells you cast cost {N} less to cast.": `RuleChange::spell_costs` of
    `SpellCost::Less(N)` for the players who cast them."""
    kind = "ReduceCost"
    mode = Node(node.take("mode"), "static.mode")
    fields = Node(mode.take(kind), kind)
    mode.finish()
    wording = REDUCTION.fullmatch(build.description.strip())
    if wording is None or build.description.startswith("This spell"):
        raise Unsupported(f"{kind}: unsupported wording", f"{kind}.wording")
    amount = Node(fields.take("amount"), f"{kind}.amount")
    amount.expect("type", "Cost", required=True)
    amount.expect("shards", [])
    generic = number(amount.take("generic"), 1, 20)
    amount.finish()
    if generic != int(wording.group(1)):
        raise Unsupported(
            f"{kind}: the amount differs from the text", f"{kind}.wording"
        )
    fields.expect("dynamic_count", None)
    spells = spell_filter(fields.take("spell_filter"), build)
    fields.finish()
    affected = Node(node.take("affected"), f"{kind}.affected")
    affected.expect("type", "Typed", required=True)
    affected.expect("type_filters", ["Card"])
    affected.expect("properties", [])
    controller = affected.take("controller")
    affected.finish()
    if controller not in CASTERS:
        raise Unsupported(
            f"{kind}: unsupported caster {controller!r}", f"{kind}.affected"
        )
    quiet(node, kind)
    return Ability(
        "Ability::rule_change(&RuleChange::spell_costs("
        f"{CASTERS[controller]}, {spells}, SpellCost::Less({generic})))"
    )


def granted_rule(what: str, when: str, kind: str, subjects: frozenset[str]) -> Reader:
    """A `GenericEffect` that grants a rule-changing mode for a while, as
    `change_rule(..)` of the objects it names."""

    def read(code: Node, build: Build) -> str:
        if build.scope.all_players:
            raise Unsupported(f"{kind}: for each player", f"{kind}.player_scope")
        statics = items(code.take("static_abilities"))
        grant = Node(statics[0], "generic static")
        grant.expect("mode", kind, required=True)
        objects = effect_objects(code, grant, build)
        subject = (
            "This"
            if objects == "this()"
            else ("Target" if objects in ("target()", "Objects::Those") else "Other")
        )
        if subject not in subjects:
            raise Unsupported(
                f"{kind}: unsupported subject {objects}",
                f"GenericEffect:{kind}.{subject}",
            )
        grant.expect("condition", None)
        for key in ("affected_zone", "effect_zone"):
            grant.expect(key, None)
        grant.expect("active_zones", [])
        grant.expect("characteristic_defining", False)
        grant.expect("modifications", [{"type": "AddStaticMode", "mode": kind}])
        grant.take("description")
        grant.finish()
        until = effect_until(code, build)
        return (
            f"change_rule(&{rule(what.replace("{objects}", objects), when)}, {until})"
        )

    return read


def next_untap(code: Node, build: Build) -> str:
    """ "Doesn't untap during its controller's next untap step": `skip_next_untap`."""
    statics = items(code.take("static_abilities"))
    grant = Node(statics[0], "generic static")
    grant.expect("mode", "CantUntap", required=True)
    objects = effect_objects(code, grant, build)
    grant.expect("condition", None)
    for key in ("affected_zone", "effect_zone"):
        grant.expect(key, None)
    grant.expect("active_zones", [])
    grant.expect("characteristic_defining", False)
    grant.expect("modifications", [{"type": "AddStaticMode", "mode": "CantUntap"}])
    grant.take("description")
    grant.finish()
    duration = "UntilControllerNextUntapStep"
    if code.take("duration") != duration or build.scope.duration not in (
        None,
        duration,
    ):
        raise Unsupported(
            "CantUntap: another duration", "GenericEffect:CantUntap.duration"
        )
    return f"skip_next_untap({objects})"


def generic_continuous(code: Node, build: Build) -> str:
    return generic_effect(code, build)


THIS: frozenset[str] = frozenset({"This"})
_MODES: tuple[tuple[str, AbilityReader], ...] = (
    (
        "CantBlock",
        creature_rule("Governed::Block({objects})", "Never", "CantBlock", THIS),
    ),
    ("CantBeCountered", cant_be_countered),
    (
        "CantBeBlocked",
        creature_rule(
            "Governed::BeBlocked({objects})", "AsUsual", "CantBeBlocked", THIS
        ),
    ),
    (
        "CantUntap",
        creature_rule(
            "Governed::UntapInUntapStep({objects})",
            "Never",
            "CantUntap",
            frozenset({"This", "AttachedTo"}),
        ),
    ),
    (
        "MustAttack",
        creature_rule("Governed::MustAttack({objects})", "AsUsual", "MustAttack", THIS),
    ),
    ("CantAttack", cant_attack_static),
    ("ReduceCost", reduce_cost),
)
for _mode, _reader in _MODES:
    STATIC_MODES.register(_mode, _reader)

for _mode, _effect in (
    ("Continuous", generic_continuous),
    (
        "CantBlock",
        granted_rule(
            "Governed::Block({objects})",
            "Never",
            "CantBlock",
            frozenset({"This", "Target"}),
        ),
    ),
    (
        "CantBeBlocked",
        granted_rule(
            "Governed::BeBlocked({objects})",
            "AsUsual",
            "CantBeBlocked",
            frozenset({"This", "Target"}),
        ),
    ),
    (
        "CantAttack",
        granted_rule(
            "Governed::Attack { attackers: {objects}, unless_defender_controls: None }",
            "Never",
            "CantAttack",
            frozenset({"This", "Target"}),
        ),
    ),
    (
        "MustAttack",
        granted_rule(
            "Governed::MustAttack({objects})",
            "AsUsual",
            "MustAttack",
            frozenset({"This", "Target"}),
        ),
    ),
    ("CantUntap", next_untap),
):
    GENERIC_EFFECT_MODES.register(_mode, _effect)

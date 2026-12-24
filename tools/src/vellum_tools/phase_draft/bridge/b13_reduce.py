"""Cost changes: Phase's `ReduceCost` and `ModifyCost` static modes as
`Governed::SpellCosts` (CR 601.2f).

Phase's `shapes.py` renames a `ModifyCost` that reduces to `ReduceCost`, so `ReduceCost`
is every reduction and `ModifyCost` every increase. A static ability about the card itself
(`SelfRef`, "This spell costs ...") becomes a rule of the spell that works on the stack.
Any other is a rule about the spells its caster's side casts.

Phase drops clauses without saying so, so the Oracle text is checked against the node:
the amount and direction, who casts, whether a condition, a "for each" count or a target
is named, and which spell of the turn. What the vocabulary cannot say is refused:

- `ModifyCost.amount.shards`: an increase of colored mana;
- `ReduceCost.amount.colored_only`: a reduction of colored mana "only", which is not the
  reduction of CR 118.7c that takes the rest from generic mana;
- `ReduceCost.amount.per`: "costs {2} less for each", more than {1} for each thing.
"""

from __future__ import annotations

import re

from ..ability_conditions import gate, gated
from ..amounts import amount as read_amount
from ..amounts import condition as read_condition
from ..build import Ability, Build
from ..costs import mana_cost
from ..node import Node, Unsupported, items, number, tag
from ..registry import CONDITIONED_STATIC_MODES, GATES, PROPERTIES, QUANTITIES
from ..statics import unless
from ..statics_rules import CASTERS, quiet, spell_filter

# The zones Phase gives a spell's own cost change, which works wherever it is cast from.
SPELL_ZONES: list[str] = [
    "Hand",
    "Stack",
    "Command",
    "Graveyard",
    "Exile",
    "Library",
]
# An ability word, which the renderer prints from the card's store record.
WORD = r"(?:[A-Z][\w' !]* — )?"
MANA = r"(?P<mana>(?:\{[\dWUBRGCX]+\})+)"
OWN: re.Pattern[str] = re.compile(
    WORD + rf"This spell costs {MANA} (?P<way>less|more) to cast(?P<rest>[ ,].*)?\."
)
OWN_LEADING: re.Pattern[str] = re.compile(
    WORD + rf"(?P<if>If [^.]+), this spell costs {MANA} (?P<way>less|more) to cast\."
)
OTHERS: re.Pattern[str] = re.compile(
    WORD + rf"(?P<subject>[^.]*?[Ss]pells?\b[^.]*?) costs? {MANA} (?P<way>less|more) "
    r"to cast(?P<rest>[ ,][^.]*)?\."
)
# Words in a subject that limit when or from where, which no spell filter here keeps.
LIMITS: re.Pattern[str] = re.compile(
    r"\b(?:from|during|as long as|if|while|after|until)\b", re.IGNORECASE
)
ORDINALS: tuple[str, ...] = ("first", "second", "third", "fourth")
NTH: re.Pattern[str] = re.compile(
    rf"The (?P<nth>{'|'.join(ORDINALS)}) .*?spell .*?each turn"
)
# The properties of a spell filter that read a quality of the spell being cast.
SPELL_PROPERTIES: frozenset[str] = frozenset(
    {
        "HasColor",
        "Cmc",
        "PtComparison",
        "HasSupertype",
        "WithKeyword",
        "Multicolored",
        "CmcGE",
        "CmcLE",
        "PowerGE",
        "PowerLE",
        "AnyOf",
        "IsChosenCreatureType",
        "Targets",
    }
)


def refuse(kind: str, reason: str) -> Unsupported:
    return Unsupported(f"{kind}: {reason}", kind)


def spells_of(value: object, build: Build, kind: str) -> str:
    """The `Filter` of the spells a change applies to: `spell_filter`'s types, with any of
    `SPELL_PROPERTIES`, or an `And` of such."""
    if tag(value) == "And":
        node = Node(value, f"{kind}.spell_filter")
        node.take("type")
        parts = [spells_of(f, build, kind) for f in items(node.take("filters"))]
        node.finish()
        return f"Filter::All(&[{', '.join(parts)}])"
    if tag(value) != "Typed":
        return spell_filter(value, build)
    typed = Node(value, f"{kind}.spell_filter")
    properties = items(typed.take("properties", []))
    base = spell_filter({**typed.fields, "properties": []}, build)
    parts = [] if base == "Filter::Any" else [base]
    for entry in properties:
        node = Node(entry, "target property")
        name = node.take("type")
        if entry == {"type": "ColorCount", "comparator": "EQ", "count": 0}:
            parts.append("Filter::Colorless")
            continue
        if name not in SPELL_PROPERTIES or not isinstance(name, str):
            raise Unsupported(
                f"{kind}: unsupported property {entry!r}",
                f"properties:{name}.spell_filter",
            )
        parts.append(PROPERTIES.reader(name)(node, build))
        node.finish()
    parts = [part for part in parts if part]
    if not parts:
        return "Filter::Any"
    return parts[0] if len(parts) == 1 else f"Filter::All(&[{', '.join(parts)}])"


def is_every_spell(value: object) -> bool:
    """Whether a spell filter is absent or accepts every spell."""
    return value is None or value == {
        "type": "Typed",
        "type_filters": ["Card"],
        "controller": None,
        "properties": [],
    }


def nth_of(condition: object, spells: object) -> int | None:
    """Which spell of the turn a condition picks: "you've cast exactly N of the same
    spells this turn", as the spell being cast is counted, is the Nth plus one."""
    if not isinstance(condition, dict) or set(condition) != {
        "type",
        "lhs",
        "comparator",
        "rhs",
    }:
        return None
    lhs, rhs = condition["lhs"], condition["rhs"]
    if (
        condition["type"] != "QuantityComparison"
        or condition["comparator"] != "EQ"
        or tag(lhs) != "Ref"
        or tag(rhs) != "Fixed"
    ):
        return None
    counted = lhs["qty"]  # type: ignore[index]
    if not isinstance(counted, dict) or set(counted) != {"type", "scope", "filter"}:
        return None
    if counted["type"] != "SpellsCast" or counted["scope"] != "Controller":
        return None
    same = counted["filter"] == spells or (
        is_every_spell(counted["filter"]) and is_every_spell(spells)
    )
    return number(rhs["value"], 0, 3) + 1 if same else None  # type: ignore[index]


def change_of(
    fields: Node, build: Build, kind: str, printed: str, rest: str
) -> tuple[str, bool]:
    """The `SpellCost` of a node's amount, and whether it is counted. `printed` is the
    mana the text names and `rest` what the text says after "to cast"."""
    value = fields.take("amount")
    cost = Node(value, f"{kind}.amount")
    cost.expect("type", "Cost", required=True)
    shards = items(cost.take("shards", []))
    generic = number(cost.take("generic", 0), 0, 20)
    cost.finish()
    counted = fields.take("dynamic_count")
    per = rest.startswith(" for each ")
    where = rest.startswith(", where X is ")
    symbols = mana_cost(value)
    expected = "{X}" if where else symbols.removeprefix('mana("').removesuffix('")')
    if printed != expected or (where and (shards or generic != 1)):
        raise refuse(f"{kind}.wording", "the amount differs from the text")
    if (counted is not None) != (per or where):
        raise refuse(f"{kind}.wording", "the count differs from the text")
    reduces = kind == "ReduceCost"
    if counted is not None:
        if shards or generic != 1:
            raise refuse(f"{kind}.amount.per", "more than {1} for each")
        each = read_amount({"type": "Ref", "qty": counted}, build)
        return (f"SpellCost::{'LessBy' if reduces else 'MoreBy'}(&{each})", True)
    if shards:
        if not reduces:
            raise refuse(f"{kind}.amount.shards", "an increase of colored mana")
        return (f"SpellCost::LessMana(&{symbols})", False)
    if generic == 0:
        raise refuse(f"{kind}.wording", "no amount")
    return (f"SpellCost::{'Less' if reduces else 'More'}({generic})", False)


def own_cost(node: Node, fields: Node, build: Build, kind: str) -> str:
    """ "This spell costs ...": a rule of the spell itself, on the stack."""
    text = build.description.strip()
    wording = OWN.fullmatch(text) or OWN_LEADING.fullmatch(text)
    if wording is None or wording["way"] != (
        "less" if kind == "ReduceCost" else "more"
    ):
        raise refuse(f"{kind}.wording", "unsupported wording")
    groups = wording.groupdict()
    rest = groups.get("rest") or ""
    spells = fields.take("spell_filter")
    condition = node.take("condition")
    change, counted = change_of(fields, build, kind, wording["mana"], rest)
    targets = rest.startswith(" if it targets ")
    conditional = groups.get("if") is not None or (
        not targets and rest.startswith((" if ", " as long as "))
    )
    if targets == (spells is None) or conditional == (condition is None):
        raise refuse(f"{kind}.wording", "the condition differs from the text")
    if rest and not (targets or conditional or counted):
        raise refuse(f"{kind}.wording", "unsupported ending")
    accepted = "Filter::Any"
    if spells is not None:
        accepted = spells_of(spells, build, kind)
        # The renderer says only what such a spell targets.
        if not accepted.startswith(("Filter::Targets ", "targets_this()")):
            raise refuse(f"{kind}.wording", "a quality of the spell itself")
    node.expect("active_zones", SPELL_ZONES)
    quiet(node, kind)
    rule = (
        "Ability::rule_change(&RuleChange::spell_costs("
        f"Players::You, {accepted}, {change})).on_the_stack()"
    )
    return conditioned(rule, condition, build)


def conditioned(rule: str, condition: object, build: Build) -> str:
    """`rule` with the ability's own condition, as `statics.static` adds it."""
    if condition is None:
        return rule
    if tag(condition) in GATES:
        gate(condition, "static")
        return gated(condition, build, rule)
    unless(build.description)
    return f"{rule}.only_if(&{read_condition(condition, build)})"


def others_cost(node: Node, fields: Node, build: Build, kind: str) -> str:
    """ "[Quality] spells you cast cost ...": a rule about the spells a player casts."""
    text = build.description.strip()
    wording = OTHERS.fullmatch(text)
    way = "less" if kind == "ReduceCost" else "more"
    if wording is None or wording["way"] != way or "This spell" in wording["subject"]:
        if "reduces only the amount of colored mana" in text:
            raise refuse(f"{kind}.amount.colored_only", "colored mana only")
        raise refuse(f"{kind}.wording", "unsupported wording")
    subject, rest = wording["subject"], wording["rest"] or ""
    if LIMITS.search(subject):
        raise refuse(f"{kind}.wording", "a limit on when or from where")
    affected = Node(node.take("affected"), f"{kind}.affected")
    affected.expect("type", "Typed", required=True)
    affected.expect("type_filters", ["Card"])
    affected.expect("properties", [])
    controller = affected.take("controller")
    affected.finish()
    caster = (
        "You"
        if "you cast" in subject
        else "Opponent" if "your opponents cast" in subject else None
    )
    if controller != caster:
        raise refuse(f"{kind}.affected", "the caster differs from the text")
    spells = fields.take("spell_filter")
    condition = node.take("condition")
    nth = NTH.match(subject)
    change, counted = change_of(fields, build, kind, wording["mana"], rest)
    if rest and not counted:
        raise refuse(f"{kind}.wording", "unsupported ending")
    if ("that target" in subject) != ('"Targets"' in repr(spells).replace("'", '"')):
        raise refuse(f"{kind}.wording", "the target differs from the text")
    accepted = "Filter::Any" if spells is None else spells_of(spells, build, kind)
    if nth is not None:
        if caster != "You" or nth_of(condition, spells) != (
            ORDINALS.index(nth["nth"]) + 1
        ):
            raise refuse(f"{kind}.wording", "which spell of the turn")
        quiet(node, kind)
        return (
            "Ability::rule_change(&RuleChange::nth_spell_costs("
            f"{ORDINALS.index(nth['nth']) + 1}, Players::You, {accepted}, {change}))"
        )
    quiet(node, kind)
    rule = (
        "Ability::rule_change(&RuleChange::spell_costs("
        f"{CASTERS[controller]}, {accepted}, {change}))"
    )
    # "Max speed" is a gate the text states as its ability word.
    if condition is not None and tag(condition) not in GATES:
        raise refuse(f"{kind}.wording", "a condition the text does not state")
    return conditioned(rule, condition, build)


def cost_change(kind: str):  # type: ignore[no-untyped-def]
    def read(node: Node, build: Build) -> Ability:
        mode = Node(node.take("mode"), "static.mode")
        fields = Node(mode.take(kind), kind)
        mode.finish()
        if kind == "ModifyCost":
            fields.expect("mode", "Raise", required=True)
        if tag(node.fields.get("affected")) == "SelfRef":
            node.take("affected")
            rule = own_cost(node, fields, build, kind)
        else:
            rule = others_cost(node, fields, build, kind)
        fields.finish()
        return Ability(rule)

    return read


def party_size(node: Node, build: Build) -> str:
    """ "[for each] creature in your party" (CR 700.8)."""
    node.expect("player", {"type": "Controller"}, required=True)
    return "Amount::Party(Players::You)"


QUANTITIES.register("PartySize", party_size)
for _kind in ("ReduceCost", "ModifyCost"):
    CONDITIONED_STATIC_MODES.register(_kind, cost_change(_kind))

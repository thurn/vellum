"""Replacement effects of counters, moves and damage: "enters with X +1/+1 counters on it",
"You may have this creature enter as a copy of ...", "If this land would enter, sacrifice a
Forest instead", "that many plus one +1/+1 counters are put on it instead" and "Prevent all
damage that would be dealt to ...".

Each wraps the reader registered before it for its event and takes only the shapes it reads.
"""

from __future__ import annotations

import json
import re
from typing import cast

from ..amounts import amount
from ..build import Ability, Build
from ..costs import cost_parts
from ..node import Json, Node, Unsupported, items, node_kind, number
from ..registry import COPY_CHANGES, REPLACEMENTS

# Imported for their registrations, whose readers this module wraps.
from . import b3_damage_replacement as _damage, b7_statics as _counters  # noqa: F401
from .b5_arrival import SIMPLE_KEYWORDS
from .b7_conditions_state import single_word_subtypes
from .b13_replcond import (
    PRINTED,
    TAP_SELF,
    body,
    counter_variant,
    effect_type,
    filtered,
    said,
)

COUNT = "replacement.execute.effect.count"
COPY = "replacement.execute.effect.additional_modifications"
# The amounts `vellum_card`'s definition check accepts as a permanent enters.
COUNTED: tuple[str, ...] = (
    "Amount::Count(&permanents(",
    "Amount::Count(&Objects::Other(&permanents(",
    "Amount::Tally(Players::You, Tally::LandsEntered, Span::ThisTurn)",
)
TIMES: re.Pattern[str] = re.compile(r"^Amount::Times\(\d+, &(?=Amount::Count\()")
PREVENT: re.Pattern[str] = re.compile(
    r"Prevent all (?:combat |noncombat )?damage that would be dealt to "
    r"(?:~|[^,.]+?)(?: by [^,.]+)?\.",
    re.IGNORECASE,
)
COMBAT: dict[object, str] = {
    None: "None",
    "CombatOnly": "Some(true)",
    "NoncombatOnly": "Some(false)",
}
ADDED: re.Pattern[str] = re.compile(
    r"If one or more (?P<kind>\S+ )??counters would be put on [^.]+?, that many plus "
    r"one (?P<again>\S+ )??counters are put on (?:it|that \w+) instead\.",
    re.IGNORECASE,
)


AS_COPY: re.Pattern[str] = re.compile(
    r"you may have [^,.]+? enter as a copy of ", re.IGNORECASE
)
WOULD_ENTER: re.Pattern[str] = re.compile(
    r"if [^,.]+? would enter, (?P<may>you may )?(?P<cost>[^,.]+?) instead\.",
    re.IGNORECASE,
)


EXILED: re.Pattern[str] = re.compile(
    r"If (?P<name>[^.]+?) would be put into a graveyard from anywhere, exile it instead\."
)


def reject(what: str, why: str) -> Unsupported:
    return Unsupported(f"{what}: {why}", what)


def entry_amount(value: object, build: Build) -> str:
    """The number of counters a permanent enters with, one the engine can count then."""
    node = cast(Json, value) if isinstance(value, dict) else {}
    qty = node.get("qty")
    kind = cast(Json, qty).get("type") if isinstance(qty, dict) else None
    if node.get("type") == "Fixed":
        fixed = Node(value, COUNT)
        fixed.take("type")
        n = number(fixed.take("value"), 1, 255)
        fixed.finish()
        return f"Amount::Fixed({n})"
    if kind == "CostXPaid" and qty == {"type": "CostXPaid"}:
        if not build.has_x:
            raise reject(COUNT, "X without {X} in the cost")
        return "Amount::X"
    found = amount(value, build)
    # "Two +1/+1 counters on it for each [permanent]" is a multiple of a count.
    counted = TIMES.sub("", found)
    if not counted.startswith(COUNTED) or "Zone::Graveyard" in found:
        raise reject(COUNT, "an amount the engine does not count as a permanent enters")
    return found


def with_counters(node: Node, build: Build) -> Ability:
    node.expect("mode", {"type": "Mandatory"})
    node.expect("valid_card", {"type": "SelfRef"})
    node.expect("condition", None)
    node.expect("destination_zone", None)
    said(node, build)
    code = body(node.take("execute"))
    code.expect("type", "PutCounter", required=True)
    code.expect("target", {"type": "SelfRef"}, required=True)
    counter = code.take("counter_type")
    if counter == "lore":
        # CR 715.3a gives every Saga without read ahead the intrinsic ability "This Saga enters
        # with a lore counter on it." The engine does this, so no ability of the card says it.
        raise reject(
            "replacement:saga-entry", "the rules put a Saga's lore counter on it"
        )
    kind = counter_variant(counter)
    n = entry_amount(code.take("count"), build)
    code.finish()
    build.description = ""
    return Ability(
        f"Ability::replacing(&Replacement::enters_with_counters({kind}, &{n}))"
    )


def exiled_instead(node: Node, build: Build) -> Ability:
    """A disturb back face's "If [its name] would be put into a graveyard from anywhere,
    exile it instead" (CR 614.1a). The face is named, so a spell cast with disturb keeps
    the replacement while it is on the stack."""
    node.expect("mode", {"type": "Mandatory"})
    node.expect("valid_card", {"type": "SelfRef"})
    node.expect("condition", None)
    node.expect("destination_zone", "Graveyard")
    node.take("active_zones")
    text = said(node, build)
    code = body(node.take("execute"))
    code.expect("type", "ChangeZone", required=True)
    code.expect("origin", None)
    code.expect("destination", "Exile", required=True)
    code.expect("target", {"type": "SelfRef"}, required=True)
    for key in ("owner_library", "enter_transformed", "enter_tapped"):
        code.expect(key, False)
    code.expect("enters_attacking", False)
    code.finish()
    match = EXILED.fullmatch(text)
    faces = build.card_name.split(" // ")
    if match is None or match["name"] not in faces[1:]:
        raise reject("replacement.description", "not this face exiling itself by name")
    build.description = ""
    name = json.dumps(match["name"], ensure_ascii=False)
    return Ability(
        "Ability::replacing(&Replacement::put_into("
        f"&Filter::Named({name}), Zone::Graveyard, Zone::Exile))"
    )


def moves_to_exile(node: Node) -> bool:
    execute = node.fields.get("execute")
    effect = cast(Json, execute).get("effect") if isinstance(execute, dict) else None
    return (
        isinstance(effect, dict)
        and cast(Json, effect).get("destination") == "Exile"
        and node.fields.get("valid_card") == {"type": "SelfRef"}
    )


def copy_changes(values: object, build: Build, clause: object = None) -> list[str]:
    """The `CopyChange`s of "except ...", in Phase's order, keywords together. `clause` is
    every modification of the clause, where `values` is only some of them."""
    changes: list[str] = []
    keywords: list[str] = []
    for value in items(values if values is not None else []):
        node = Node(value, COPY)
        kind = node.take("type")
        if kind in COPY_CHANGES:
            every = items(values if clause is None else clause)
            change = COPY_CHANGES.reader(kind)(node, build, every)
            if change is not None:
                changes.append(change)
        elif kind == "AddSubtype":
            name = node.take("subtype")
            variant = (
                single_word_subtypes().get(name.casefold())
                if isinstance(name, str)
                else None
            )
            if variant is None:
                raise reject(COPY, f"subtype {name!r}")
            changes.append(f"CopyChange::AddSubtype(Subtype::{variant})")
        elif kind in ("RemoveSupertype", "AddSupertype"):
            node.expect("supertype", "Legendary", required=True)
            which = "Without" if kind == "RemoveSupertype" else "With"
            changes.append(f"CopyChange::{which}Supertypes(Supertypes::LEGENDARY)")
        elif kind == "AddKeyword":
            word = node.take("keyword")
            spelled = re.sub(r"(?<!^)(?=[A-Z])", " ", str(word)).lower()
            if not isinstance(word, str) or spelled not in SIMPLE_KEYWORDS:
                raise reject(COPY, f"keyword {word!r}")
            keywords.append(f"Keywords::{SIMPLE_KEYWORDS[spelled]}")
        else:
            raise Unsupported(f"{COPY}: {kind!r}", node_kind(COPY, kind))
        node.finish()
    if keywords:
        first, *rest = keywords
        union = first + "".join(f".union({k})" for k in rest)
        changes.append(f"CopyChange::AddKeywords({union})")
    return changes


def as_copy(node: Node, build: Build) -> Ability:
    """ "You may have this enter as a copy of any creature on the battlefield" (CR 707.9)."""
    node.expect("mode", {"type": "Optional", "decline": None})
    node.expect("valid_card", {"type": "SelfRef"})
    node.expect("condition", None)
    node.expect("destination_zone", None)
    text = said(node, build)
    if not AS_COPY.match(text):
        raise reject("replacement.description", "not 'enter as a copy of'")
    execute = Node(node.take("execute"), "replacement.execute")
    execute.expect("kind", "Spell")
    execute.take("description")
    for key in ("cost", "sub_ability", "duration", "target_prompt", "condition"):
        execute.expect(key, None)
    for key in ("sorcery_speed", "optional_targeting", "optional", "forward_result"):
        execute.expect(key, False)
    code = Node(execute.take("effect"), "replacement.execute.effect")
    execute.finish()
    code.expect("type", "BecomeCopy", required=True)
    target = code.take("target")
    subject = dict(cast(Json, target)) if isinstance(target, dict) else {}
    properties = items(subject.get("properties", []))
    buried = {"type": "InZone", "zone": "Graveyard"}
    if buried in properties:
        subject["properties"] = [p for p in properties if p != buried]
    changes = copy_changes(code.take("additional_modifications"), build)
    code.finish()
    of = filtered(subject, build, other=False)
    exception = "None"
    if changes:
        exception = f"Some(ExceptIx::new({len(build.excepts)}))"
        build.excepts.append(f"CopyException(&[{', '.join(changes)}])")
    build.description = ""
    if buried in properties:
        if " card in a graveyard" not in text:
            raise reject("replacement.description", "not 'a card in a graveyard'")
        return Ability(
            "Ability::replacing(&Replacement::enter_as_copy_of_card("
            f"&{of}, {exception}, None))"
        )
    return Ability(
        f"Ability::replacing(&Replacement::enter_as_copy(&{of}, {exception}))"
    )


def unless_paid(node: Node, build: Build) -> Ability:
    """ "If this land would enter, sacrifice a Forest instead. If you do, ..." """
    mode = Node(node.take("mode"), "replacement.mode")
    mode.expect("type", "MayCost", required=True)
    cost = mode.take("cost")
    move = body(mode.take("decline"))
    mode.finish()
    pays_life = move.fields == TAP_SELF
    if not pays_life:
        move.expect("type", "ChangeZone", required=True)
        move.expect("origin", None)
        move.expect("destination", "Graveyard", required=True)
        move.expect("target", {"type": "SelfRef"}, required=True)
        for key in ("owner_library", "enter_transformed", "enter_tapped"):
            move.expect(key, False)
        move.expect("enters_attacking", False)
        move.finish()
    node.expect("valid_card", {"type": "SelfRef"})
    node.expect("condition", None)
    node.expect("destination_zone", None)
    node.expect("execute", None)
    text = said(node, build)
    if pays_life:
        return tapped_unless_paid_life(cost, text, build)
    worded = WOULD_ENTER.match(text)
    if worded is None:
        raise reject("replacement.mode:MayCost", "not 'if this would enter'")
    # A cost's wording is checked against the face's costs, which are read from the part of
    # a line before a colon.
    lines = build.oracle_lines
    build.oracle_lines = [f"{worded['cost']}: "]
    mana, parts = cost_parts(cost, build)
    build.oracle_lines = lines
    if mana != "ManaCost::NONE" or len(parts) != 1:
        raise reject("replacement.mode:MayCost", "not one cost part")
    may = "_you_may" if worded["may"] else ""
    build.description = ""
    return Ability(f"Ability::replacing(&Replacement::enters_unless{may}(&{parts[0]}))")


def tapped_unless_paid_life(cost: object, text: str, build: Build) -> Ability:
    """ "As this land enters, you may pay 3 life. If you don't, it enters tapped." """
    paid = Node(cost, "replacement.mode.cost")
    paid.expect("type", "PayLife", required=True)
    amount_node = Node(paid.take("amount"), "replacement.mode.cost.amount")
    amount_node.expect("type", "Fixed", required=True)
    n = number(amount_node.take("value"), 1, 255)
    amount_node.finish()
    paid.finish()
    if f"you may pay {n} life" not in text:
        raise reject("replacement.mode:MayCost", "the life paid differs")
    build.description = ""
    return Ability(
        f"Ability::replacing(&Replacement::enters_tapped_unless_pay_life({n}))"
    )


def added_counter(node: Node, build: Build) -> Ability:
    """ "That many plus one +1/+1 counters are put on it instead" (CR 614.1a)."""
    node.expect("mode", {"type": "Mandatory"})
    node.expect("condition", None)
    node.expect("execute", None)
    node.expect("quantity_modification", {"type": "Plus", "value": 1}, required=True)
    text = said(node, build)
    match = ADDED.fullmatch(text)
    if match is None or match["kind"] != match["again"]:
        raise reject("replacement.description", "not 'that many plus one'")
    counter = node.take("counter_match")
    if match["kind"]:
        if counter is None:
            raise reject(
                "replacement.counter_match", "no kind, though the text names one"
            )
        matched = Node(counter, "replacement.counter_match")
        matched.expect("type", "OfType", required=True)
        data = matched.take("data")
        matched.finish()
        if (
            not isinstance(data, str)
            or PRINTED.get(data, data) != match["kind"].strip()
        ):
            raise reject("replacement.counter_match", "not the kind the text names")
        kind = f"Some({counter_variant(data)})"
    elif counter is None:
        kind = "None"
    else:
        raise reject("replacement.counter_match", "a kind the text does not name")
    objects = filtered(node.take("valid_card"), build, other=False)
    build.description = ""
    return Ability(
        "Ability::replacing(&Replacement::counters_put("
        f"&{objects}, {kind}, false, Rewrite::Plus(1)))"
    )


def prevention(node: Node, build: Build) -> Ability:
    """ "Prevent all damage that would be dealt to this creature by artifacts"
    (CR 615.1)."""
    node.expect("mode", {"type": "Mandatory"})
    for key in ("condition", "execute", "damage_modification", "redirect_target"):
        node.expect(key, None)
    node.expect("shield_kind", {"Prevention": {"amount": "All"}}, required=True)
    node.expect("damage_target_filter", None)
    text = said(node, build)
    if not PREVENT.fullmatch(text):
        raise reject("replacement.description", "not 'prevent all damage'")
    target = node.take("valid_card")
    if target == {"type": "SelfRef"}:
        to = "Objects::This"
    else:
        to = f"permanents({filtered(target, build, other=False)})"
    scope = node.take("combat_scope")
    if scope not in COMBAT:
        raise reject("replacement.combat_scope", f"{scope!r}")
    source = node.take("damage_source_filter")
    if (source is None) == (" by " in text):
        raise reject("replacement.damage_source_filter", "the text names a source")
    by = "Filter::Any" if source is None else filtered(source, build, other=False)
    build.description = ""
    build.uses.add("use vellum_card::Replaced;")
    return Ability(
        "Ability::replacing(&Replacement { replaces: Replaced::Damage(&DamageMatch { "
        f"source: {by}, to: Some(Recipients::Permanents({to})), combat: "
        f"{COMBAT[scope]} }}), rewrite: Rewrite::PreventAll }})"
    )


def moved(previous: object) -> object:
    def read(node: Node, build: Build) -> Ability:
        mode = node.fields.get("mode")
        how = cast(Json, mode).get("type") if isinstance(mode, dict) else None
        if how == "MayCost":
            return unless_paid(node, build)
        if node.fields.get("condition") is None:
            if effect_type(node) == "PutCounter":
                return with_counters(node, build)
            if effect_type(node) == "BecomeCopy":
                return as_copy(node, build)
            if effect_type(node) == "ChangeZone" and moves_to_exile(node):
                return exiled_instead(node, build)
        return previous(node, build)  # type: ignore[operator]

    return read


def counters(previous: object) -> object:
    def read(node: Node, build: Build) -> Ability:
        change = node.fields.get("quantity_modification")
        if change == {"type": "Plus", "value": 1}:
            saved, targets = dict(node.fields), list(build.targets)
            try:
                return previous(node, build)  # type: ignore[operator]
            except Unsupported:
                node.fields.clear()
                node.fields.update(saved)
                build.targets = targets
                return added_counter(node, build)
        return previous(node, build)  # type: ignore[operator]

    return read


def damage(previous: object) -> object:
    def read(node: Node, build: Build) -> Ability:
        if node.fields.get("shield_kind") is not None:
            return prevention(node, build)
        return previous(node, build)  # type: ignore[operator]

    return read


REPLACEMENTS.readers["Moved"] = moved(REPLACEMENTS.readers["Moved"])  # type: ignore[assignment]
REPLACEMENTS.readers["AddCounter"] = counters(REPLACEMENTS.readers["AddCounter"])  # type: ignore[assignment]
REPLACEMENTS.readers["DamageDone"] = damage(REPLACEMENTS.readers["DamageDone"])  # type: ignore[assignment]

"""Phase's `PreventDamage` with amount `All`: a shield against all matching damage this turn
(`Prevention::All`), or against the next damage event of a chosen source
(`Prevention::NextTime`). Phase writes both with `All`, so the Oracle words and
`damage_source_filter` together tell them apart. `prevent_damage` keeps "the next N damage".

Phase drops many source filters ("by a source of your choice", "by attacking creatures"),
so each shape is read only when the ability's Oracle text holds exactly the clause the
expression says. A shield goes on the players and permanents there are when the effect
resolves, so damage to or from a group ("to creatures you control", or a fog's "all combat
damage that would be dealt this turn") has no vocabulary: CR 611.2c keeps the group of
such an effect open. These stay `PreventDamage@recipients`.

A pair of links, "to" a permanent and "by" it, is one `PreventSide::ToAndBy` shield.
"""

from __future__ import annotations

import re

from ..build import Build, Target
from ..effects import effect
from ..effects_players import recipients
from ..node import COLORS, Node, Unsupported, tag
from ..registry import EFFECTS, FOLDS, Reader
from ..targets import filter_of, target

# The words for the permanent with the ability, or for one an earlier sentence named.
IT = r"(?:~|it|him|her|them|this [a-z]+|that creature)"
# A follow-up that reads the damage prevented, which no `Amount` carries.
THIS_WAY: re.Pattern[str] = re.compile(r"\bthis way\b", re.I)
DAMAGE: dict[str, tuple[bool, str]] = {
    "AllDamage": (False, "damage"),
    "CombatDamage": (True, "combat damage"),
}
# The card types a chosen source may be limited to.
SOURCE_TYPES: tuple[list[str], ...] = ([], ["Artifact"], ["Creature"])


def refuse(detail: str) -> Unsupported:
    label = f"effect:PreventDamage@{detail}"
    return Unsupported(f"{label}: unsupported", label)


def says(build: Build, clause: str) -> None:
    """Require `clause` as a whole clause of the ability's Oracle text, so that nothing
    Phase dropped follows it, and no follow-up that reads what it prevented."""
    text = build.description
    if THIS_WAY.search(text):
        raise refuse("this_way")
    if not re.search(rf"(?<![\w-]){clause}(?:\.|$)", text, re.I):
        raise refuse("description")


def scoped(build: Build) -> None:
    scope = build.scope
    if (
        scope.all_players
        or scope.distribute is not None
        or scope.duration not in (None, "UntilEndOfTurn")
    ):
        raise refuse("scope")


def shield(to: str, prevention: str, side: str, combat: bool, source: str = "") -> str:
    return (
        f"Effect::PreventDamage {{ to: {to}, prevention: Prevention::{prevention}, "
        f"from: {f'Some(&{source})' if source else 'None'}, side: PreventSide::{side}, "
        f"combat_only: {'true' if combat else 'false'} }}"
    )


def recipient(raw: object, build: Build) -> tuple[str, str]:
    """The `Recipients` of a shield, adding its target, and the pattern of its words."""
    name = tag(raw)
    if name not in ("SelfRef", "ParentTarget", "Controller", "Typed", "Any"):
        raise refuse("recipients")
    # "Prevent all combat damage that would be dealt this turn." has no recipient at all.
    if name == "Any" and "any target" not in build.description.lower():
        raise refuse("recipients")
    words = {"SelfRef": IT, "ParentTarget": IT, "Controller": "you"}.get(name)
    if name == "Typed":
        node = Node(raw, "PreventDamage.target")
        if node.fields.get("type_filters") != ["Creature"]:
            raise refuse("recipients")
        words = r"target (?:[\w-]+ )*?creature(?: you control)?"
    subject: Target = target(raw, build, build.scope.up_to)
    build.subject = subject
    if subject.spec or subject.players:
        return recipients(subject, build), words or "any target"
    if not subject.objects:
        raise refuse("recipients")
    return f"Recipients::Permanents({subject.objects})", words or "any target"


def chosen_source(value: object, build: Build) -> tuple[str, str]:
    """The filter of "a [white] source of your choice" and its words."""
    node = Node(value, "damage_source_filter")
    node.expect("type", "ChosenDamageSource", required=True)
    limit = node.take("filter")
    node.finish()
    if limit is None:
        return "Filter::Any", "a source"
    typed = Node(limit, "damage_source_filter.filter")
    types = typed.fields.get("type_filters")
    properties = typed.fields.get("properties")
    if (
        typed.fields.get("type") != "Typed"
        or typed.fields.get("controller") is not None
        or types not in SOURCE_TYPES
        or not isinstance(properties, list)
        or len(properties) + len(types) != 1
    ):
        raise refuse("source")
    if types:
        word = str(types[0]).lower()
    else:
        color = Node(properties[0], "damage_source_filter.filter.property")
        color.expect("type", "HasColor", required=True)
        name = color.take("color")
        color.finish()
        if not isinstance(name, str) or name not in COLORS or name == "Colorless":
            raise refuse("source")
        word = name.lower()
    article = "an" if word[0] in "aeiou" else "a"
    return filter_of(typed, build), f"{article} {word} source"


def prevent_all(code: Node, build: Build) -> str:
    scoped(build)
    code.expect("amount", "All", required=True)
    if "recipient_scope" in code.fields:
        raise refuse("recipients")
    if code.take("prevention_duration") not in (None, "UntilEndOfTurn"):
        raise refuse("scope")
    scope = code.take("scope")
    if scope not in DAMAGE:
        raise refuse("scope")
    combat, damage = DAMAGE[str(scope)]
    source = code.take("damage_source_filter")
    raw = code.take("target")
    start = f"prevent all {damage} that would be dealt"
    if source is None:
        to, words = recipient(raw, build)
        says(build, f"{start} to {words} this turn")
        return shield(to, "All", "To", combat)
    if tag(source) == "ChosenDamageSource":
        if combat:
            raise refuse("source")
        expression, named = chosen_source(source, build)
        to, words = recipient(raw, build)
        says(
            build,
            f"the next time {named} of your choice would deal damage to {words} this "
            "turn, prevent that damage",
        )
        return shield(to, "NextTime", "To", False, expression)
    # Damage dealt by a permanent: Phase names no recipient.
    if raw != {"type": "Any"}:
        raise refuse("source")
    if source == {"type": "SelfRef"}:
        says(build, f"{start} by {IT} this turn")
        return shield("Recipients::Permanents(this())", "All", "By", combat)
    both = Node(source, "damage_source_filter")
    both.expect("type", "And", required=True)
    filters = both.take("filters")
    both.finish()
    if not (
        isinstance(filters, list)
        and len(filters) == 2
        and filters[0] == {"type": "ParentTargetSlot", "index": 0}
        and tag(filters[1]) == "Typed"
    ):
        raise refuse("source")
    to, words = recipient(filters[1], build)
    says(build, f"{start} by {words} this turn")
    return shield(to, "All", "By", combat)


def amount_all(fallback: Reader) -> Reader:
    def read(code: Node, build: Build) -> str:
        if code.fields.get("amount") != "All":
            return fallback(code, build)
        return prevent_all(code, build)

    return read


def plain(link: Node) -> dict[str, object] | None:
    """The effect of a sub-ability that does nothing but follow the link before it."""
    fields = dict(link.fields)
    body = fields.pop("effect", None)
    fields.pop("sub_ability", None)
    fields.pop("sub_link", None)
    kind = fields.pop("kind", None)
    duration = fields.pop("duration", None)
    if (
        kind != "Spell"
        or duration not in (None, "UntilEndOfTurn")
        or any(value not in (None, False) for value in fields.values())
    ):
        return None
    return body if isinstance(body, dict) else None


def pair(first: object, second: object) -> bool:
    """Whether `second` prevents the damage dealt by the permanent `first` shields."""
    if not isinstance(first, dict) or not isinstance(second, dict):
        return False
    name = tag(first.get("target"))
    return (
        name in ("SelfRef", "ParentTarget")
        and first.get("type") == "PreventDamage"
        and first.get("amount") == "All"
        and "damage_source_filter" not in first
        and second
        == {**first, "target": {"type": "Any"}, "damage_source_filter": {"type": name}}
    )


def to_and_by(chain: list[Node], build: Build) -> str | None:
    """ "[Untap target attacking creature.] Prevent all combat damage that would be dealt to
    and dealt by [it] this turn."."""
    if len(chain) not in (2, 3):
        return None
    head = chain[0].fields.get("effect")
    links = [head if len(chain) == 2 else plain(chain[1]), plain(chain[-1])]
    first, second = links
    if not pair(first, second):
        return None
    assert isinstance(first, dict)
    name = tag(first.get("target"))
    if (name == "SelfRef") != (len(chain) == 2) or first.get("scope") not in DAMAGE:
        return None
    combat, damage = DAMAGE[str(first["scope"])]
    duration = chain[0].fields.get("duration")
    before = ""
    if len(chain) == 3:
        if tag(head) != "Untap":
            return None
        before = effect(Node(head, "effect"), build, None)
        duration = None
    if duration not in (None, "UntilEndOfTurn"):
        raise refuse("scope")
    says(
        build,
        f"prevent all {damage} that would be dealt to and dealt by {IT} this turn",
    )
    objects = "this()" if name == "SelfRef" else "target()"
    both = shield(f"Recipients::Permanents({objects})", "All", "ToAndBy", combat)
    return f"sequence(&[{before}, {both}])" if before else both


EFFECTS.readers["PreventDamage"] = amount_all(EFFECTS.reader("PreventDamage"))
FOLDS.add(to_and_by)

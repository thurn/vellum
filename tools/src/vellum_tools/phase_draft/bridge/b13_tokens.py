"""Tokens that b5_arrival's `Token` reader cannot say: ones attached to something, ones
with a size the effect settles, and ones whose ability is in the next sentence.

- A Role is one of the shared statics of `crate::tokens`, created attached to a permanent
  (`create_role`, CR 303.4f). The Royal Role has no static yet, so it is refused.
- "an X/X green Treefolk": `Effect::CreateSizedTokens`, for a creature token whose power
  and toughness are the same amount (CR 111.3) and whose store record says `*`/`*`.
- "Create two Devils. They have "..."" says the same as "with "..."", which b9 reads.
- "attach this Equipment to it" or "to target creature": Phase's `Attach` names only the
  host, so the text must say that the permanent with the ability is what is attached.
"""

from __future__ import annotations

import re
from typing import cast

from ..amounts import amount
from ..build import Build
from ..effects_zones import ATTACHES_THIS, affected, targeted
from ..node import Json, Node, Unsupported, fixed, tag
from ..registry import EFFECTS, TOKEN_ABILITIES, Reader, TokenAbilities
from ..targets import target
from . import b5_arrival

ROLES: dict[str, str] = {
    "Cursed Role": "CURSED_ROLE",
    "Monster Role": "MONSTER_ROLE",
    "Sorcerer Role": "SORCERER_ROLE",
    "Virtuous Role": "VIRTUOUS_ROLE",
    "Wicked Role": "WICKED_ROLE",
    "Young Hero Role": "YOUNG_HERO_ROLE",
}
ROLE_TYPES = ["Enchantment", "Aura", "Role"]
ATTACHED_TO_TARGET: re.Pattern[str] = re.compile(
    r"\battached to (?:up to one )?(?:another )?target\b", re.I
)
# 'token. It has "..."' and 'tokens. They have "..."'.
NEXT_SENTENCE: re.Pattern[str] = re.compile(
    r'(\btokens?\b[^."“]*)\. (?:It has|They have) (?=["“])'
)
ATTACH: re.Pattern[str] = re.compile(
    r"\battach (?:~|this (?:equipment|aura|artifact|enchantment)) to "
    r"(?P<host>it|that creature|that token|that permanent"
    r"|(?:up to one )?(?:another )?target [^.,;]+)",
    re.I,
)
# Phase's targets for "it" or "that creature" that the text can name as a host.
PRONOUN_HOSTS: frozenset[str] = frozenset(
    {"LastCreated", "TriggeringSource", "ParentTarget"}
)


def reject_role(reason: str) -> Unsupported:
    return Unsupported(f"Token: a Role {reason}", "effect:Token.role")


def role(code: Node, name: str, build: Build) -> str:
    """ "Create a Monster Role token attached to target creature you control." """
    static = ROLES[name]
    code.take("name")
    for key, expected in (
        ("power", b5_arrival.ZERO),
        ("toughness", b5_arrival.ZERO),
        ("types", ROLE_TYPES),
        ("colors", []),
        ("keywords", []),
        ("count", {"type": "Fixed", "value": 1}),
        ("owner", {"type": "Controller"}),
    ):
        code.expect(key, expected, required=True)
    if b5_arrival.flag(code, "tapped") or b5_arrival.flag(code, "enters_attacking"):
        raise reject_role("that arrives tapped or attacking")
    host = code.take("attach_to")
    if tag(host) == "Typed" and not ATTACHED_TO_TARGET.search(build.description):
        raise reject_role("on a permanent that the text does not target")
    if build.scope.duration is not None or build.scope.all_players:
        raise reject_role("with a duration or for each player")
    subject = target(host, build)
    if not subject.objects:
        raise reject_role("on a player")
    build.uses.add(f"use crate::tokens::{{{static}, create_role}};")
    if f"&{static}" not in build.creating:
        build.creating.append(f"&{static}")
    return targeted(
        build,
        subject,
        f"Effect::Keyword(&create_role(&{static}, {subject.objects}))",
    )


def is_sized(code: Node) -> bool:
    return tag(code.fields.get("power")) == "Quantity"


def sized(code: Node, build: Build) -> str:
    """ "Create an X/X green Ooze creature token, where X is ..." """
    name = code.take("name")
    if not isinstance(name, str):
        raise Unsupported(f"Token.name: {name!r}", "effect:Token.name")
    power = code.fields.get("power")
    if power != code.fields.get("toughness") or "X/X" not in build.description:
        raise Unsupported(
            "Token: power and toughness are not one X", "effect:Token.power"
        )
    stat = Node(power, "Token.power")
    stat.take("type")
    size = amount(stat.take("value"), build)
    stat.finish()
    code.fields["power"] = code.fields["toughness"] = "*"
    static = b5_arrival.named_static(code, name, build)
    count = amount(code.take("count"), build)
    if b5_arrival.flag(code, "tapped") or b5_arrival.flag(code, "enters_attacking"):
        raise Unsupported(
            "Token: a sized token that arrives tapped or attacking",
            "effect:Token.power@arrival",
        )
    player = b5_arrival.owner(code.take("owner"), build)
    declaration = (
        f"static SIZED_{static}: SizedTokens = SizedTokens {{ player: {player}, "
        f"token: &{static}, count: {count}, size: {size} }};"
    )
    if declaration not in build.statics:
        if any(d.startswith(f"static SIZED_{static}:") for d in build.statics):
            raise Unsupported(
                "Token: two sizes of one token", "effect:Token.power@twice"
            )
        build.statics.append(declaration)
    build.uses.add("use vellum_card::SizedTokens;")
    return f"Effect::CreateSizedTokens(&SIZED_{static})"


def sized_by_x(code: Node, build: Build) -> TokenAbilities | None:
    """The ability of an X/X token, whose record may print only keywords."""
    if code.fields.get("power") != "*":
        return None
    if code.fields.get("static_abilities") or b5_arrival.unaccounted_clause(build):
        raise Unsupported(
            "Token: a sized token with another ability", "effect:Token.power@ability"
        )

    def check(record: Json) -> None:
        faces = cast(list[Json], record["faces"])
        listed = record.get("keywords")
        keywords = {str(k).casefold() for k in cast(list[object], listed or [])}
        for line in str(faces[0].get("oracle_text") or "").splitlines():
            if not {word.strip().casefold() for word in line.split(",")} <= keywords:
                raise b5_arrival.reject_record("a sized token with rules text")

    return ["Ability::sized_by_x()"], check


def undescribed(entry: object) -> object:
    """A granting entry without the 'have "..."' that Phase repeats in its
    `description`, which b9 compares with the quoted ability from the card's text."""
    if not isinstance(entry, dict):
        return entry
    node = cast(dict[str, object], entry)
    said = node.get("description")
    if node.get("mode") == "Continuous" and str(said).startswith('have "'):
        return {**node, "description": None}
    return node


token_before: Reader = EFFECTS.reader("Token")


def token(code: Node, build: Build) -> str:
    name = code.fields.get("name")
    if isinstance(name, str) and name in ROLES:
        return role(code, name, build)
    entries = code.fields.get("static_abilities")
    if isinstance(entries, list):
        code.fields["static_abilities"] = [
            undescribed(e) for e in cast(list[object], entries)
        ]
    kinds = code.fields.get("types")
    if entries and isinstance(kinds, list) and "Creature" not in kinds:
        for key in ("power", "toughness"):
            if code.fields.get(key) == b5_arrival.ZERO:
                code.fields[key] = None
    printed = build.description
    build.description = NEXT_SENTENCE.sub(r"\1 with ", printed)
    try:
        return sized(code, build) if is_sized(code) else token_before(code, build)
    finally:
        build.description = printed


attach_before: Reader = EFFECTS.reader("Attach")


def attach(code: Node, build: Build) -> str:
    """`attach(this(), <host>)`, for the wordings the zone readers do not take."""
    text = build.description
    said = ATTACH.findall(text)
    host = code.fields.get("target")
    if (
        ATTACHES_THIS.match(text)
        or len(said) != 1
        or len(re.findall(r"\battach", text, re.I)) != 1
        or ("target " in said[0].lower()) != (tag(host) == "Typed")
        or (tag(host) != "Typed" and tag(host) not in PRONOUN_HOSTS)
    ):
        return attach_before(code, build)
    code.expect("selection", {"at_resolution": {}})
    subject = affected(code, build, "Attach")
    if not subject.objects or subject.kind == "Player":
        raise Unsupported(
            "effect.target: Attach needs a permanent", code.field_kind("target")
        )
    return targeted(build, subject, f"attach(this(), {subject.objects})")


TOKEN_ABILITIES.add(sized_by_x)
EFFECTS.readers["Token"] = token
EFFECTS.readers["Attach"] = attach

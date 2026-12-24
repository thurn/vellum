"""`GenericEffect`s that put a rule on a creature or a player for a while, and the
sentences that say "it" of this permanent.

Phase marks "it gains menace" as `SelfRef` wherever "it" stands, including where it means
another object, so `statics.effect_objects` accepts `SelfRef` only where the text shows
that this permanent is meant: it is the subject, or the only object named before the
pronoun.

The rules read here are "must be blocked", "all creatures able to block [this] do so",
"can't be blocked by" and "except by", additional land plays, "You gain shroud (or
hexproof)" and "You may cast spells this turn as though they had flash." Each uses a rule
change the engine already asks of a resolved effect.
"""

from __future__ import annotations

import re

from ..build import Build
from ..node import Node, Unsupported, items, number
from ..registry import GENERIC_EFFECT_MODES, GENERIC_EFFECT_HEADS, SELF_SUBJECTS
from ..statics import effect_objects, effect_until, generic_effect
from ..statics_rules import rule
from .b13_blocks import except_by, quality, tag_of

PRONOUN = r"(?:[Ii]t|[Hh]e|[Ss]he)"
# How a description names this permanent: "~", "this creature", or the card's own name.
SELF = (
    r"(?:~|\b[Tt]his (?:creature|artifact|enchantment|land|permanent|Vehicle)"
    r"|\b(?!(?:It|He|She|They|Each|All|Other|Creatures|Whenever|When|At|Then)\b)"
    r"[A-Z][\w'-]*(?:,? (?:of |the )?[A-Z][\w'-]*)*)"
)
NAMES_SELF: tuple[re.Pattern[str], ...] = tuple(
    re.compile(pattern)
    for pattern in (
        rf"{SELF} (?:gets|gains|becomes|must|can|loses)\b",
        rf"\bhave {SELF}(?: become|'s base)",
        rf"{SELF}'s base (?:power|toughness)\b",
        rf"\bblock {SELF} this turn\b",
        rf"\b(?:on|Tap|Untap) {SELF}\. (?:Then you may have )?{PRONOUN} ",
        rf"\bon {SELF} and {PRONOUN} ",
        rf"\bfrom {SELF}: {PRONOUN} ",
        rf"^(?:When|Whenever) {SELF} (?:blocks|attacks(?: alone)?|enters|is turned face up), "
        rf"(?:if [^,]*, )?{PRONOUN} ",
        rf"\bexert {SELF} as {PRONOUN} attacks\. When you do, {PRONOUN} ",
    )
)
# Words that name another object, which a later "it" could mean.
ANOTHER_OBJECT: re.Pattern[str] = re.compile(r"\b(?:target|that (?!turn))", re.I)
PLAYER_KEYWORDS: dict[str, str] = {"Shroud": "SHROUD", "Hexproof": "HEXPROOF"}


def names_self(description: str) -> bool:
    return not ANOTHER_OBJECT.search(description) and any(
        pattern.search(description) for pattern in NAMES_SELF
    )


def only_grant(code: Node, kind: str) -> tuple[Node, object]:
    """The one static ability of the effect and its `mode`, with the fields that a rule
    for a while leaves empty checked."""
    statics = items(code.take("static_abilities"))
    if len(statics) != 1:
        raise Unsupported(f"{kind}: more than one static", f"{kind}.static_abilities")
    grant = Node(statics[0], "generic static")
    mode = grant.take("mode")
    for key in ("condition", "affected_zone", "effect_zone"):
        grant.expect(key, None)
    grant.expect("active_zones", [])
    grant.expect("characteristic_defining", False)
    grant.take("description")
    return grant, mode


def finish_grant(grant: Node, mode: object) -> None:
    grant.expect("modifications", [{"type": "AddStaticMode", "mode": mode}])
    grant.finish()


def objects_grant(code: Node, build: Build, kind: str) -> tuple[str, object, str]:
    """The creature the rule is about (this one or the target), the mode and the
    duration."""
    if build.scope.all_players:
        raise Unsupported(f"{kind}: for each player", f"{kind}.player_scope")
    grant, mode = only_grant(code, kind)
    if code.fields.get("target") == {"type": "SelfRef"} and grant.fields.get(
        "affected"
    ) == {"type": "SelfRef"}:
        code.take("target")
    # "If able" is the requirement itself (CR 509.1c), not a condition that would leave
    # the `ParentTarget` reader unsure which object "it" is.
    description = build.description
    build.description = description.replace(" if able", "")
    try:
        objects = effect_objects(code, grant, build)
    finally:
        build.description = description
    if objects not in ("this()", "target()", "Objects::Those"):
        raise Unsupported(
            f"{kind}: unsupported subject {objects}", f"{kind}.affected:Other"
        )
    finish_grant(grant, mode)
    return objects, mode, effect_until(code, build)


def fields_of(mode: object, kind: str) -> Node:
    if tag_of(mode) != kind or not isinstance(mode, dict):
        raise Unsupported(f"{kind}: mode {mode!r}", f"{kind}.mode")
    return Node(mode[kind], kind)


def changed(what: str, when: str, until: str) -> str:
    return f"change_rule(&{rule(what, when)}, {until})"


def must_be_blocked(code: Node, build: Build) -> str:
    kind = "MustBeBlocked"
    objects, mode, until = objects_grant(code, build, kind)
    fields = fields_of(mode, kind)
    fields.expect("by", None)
    fields.finish()
    return changed(f"Governed::MustBeBlocked({objects})", "AsUsual", until)


def must_be_blocked_by_all(code: Node, build: Build) -> str:
    """The engine asks "all creatures able to block" only of the creature with the
    ability, not of a target."""
    kind = "MustBeBlockedByAll"
    objects, mode, until = objects_grant(code, build, kind)
    fields_of(mode, kind).finish()
    if objects != "this()":
        raise Unsupported(f"{kind}: of a target", f"{kind}.affected:Target")
    return changed(f"Governed::MustBlock({objects})", "AsUsual", until)


def cant_be_blocked_by(code: Node, build: Build) -> str:
    kind = "CantBeBlockedBy"
    objects, mode, until = objects_grant(code, build, kind)
    fields = fields_of(mode, kind)
    by = quality(fields.take("filter"), build, kind)
    fields.finish()
    return f"change_rule(&blocked_by({objects}, BlockedBy::Matching(&{by})), {until})"


def cant_be_blocked_except_by(code: Node, build: Build) -> str:
    kind = "CantBeBlockedExceptBy"
    objects, mode, until = objects_grant(code, build, kind)
    fields = fields_of(mode, kind)
    by = except_by(fields.take("kind"), build)
    fields.finish()
    return f"change_rule(&blocked_by({objects}, {by}), {until})"


def land_plays(code: Node, build: Build) -> str:
    kind = "AdditionalLandDrop"
    if build.scope.all_players:
        raise Unsupported(f"{kind}: for each player", f"{kind}.player_scope")
    grant, mode = only_grant(code, kind)
    grant.expect("affected", {"type": "Controller"}, required=True)
    finish_grant(grant, mode)
    code.expect("target", None)
    count = 1
    if mode != "MayPlayAdditionalLand":
        fields = fields_of(mode, kind)
        count = number(fields.take("count"), 1, 20)
        fields.finish()
    return changed(
        f"Governed::ExtraLandPlays({count})", "AsUsual", effect_until(code, build)
    )


# The static ability Phase grants for "cast spells as though they had flash".
FLASH: dict[str, object] = {
    "mode": "CastWithFlash",
    "affected": {"type": "Any"},
    "modifications": [],
    "description": None,
    "origin": "Resolution",
}


def grants_flash(value: object) -> bool:
    """Whether a modification grants `FLASH` and says nothing more: every other field of
    the definition is empty."""
    if not isinstance(value, dict) or set(value) != {"type", "definition"}:
        return False
    definition = value["definition"]
    return (
        value["type"] == "GrantStaticAbility"
        and isinstance(definition, dict)
        and all(definition.get(key) == expected for key, expected in FLASH.items())
        and not any(field for key, field in definition.items() if key not in FLASH)
    )


def player_grant(code: Node, build: Build) -> str | None:
    """ "You gain shroud" and "You may cast spells this turn as though they had flash.":
    Phase writes each as a `Continuous` static ability aimed at its controller."""
    if code.fields.get("target") != {"type": "Controller"} or build.scope.all_players:
        return None
    statics = code.fields.get("static_abilities")
    if not isinstance(statics, list) or len(statics) != 1:
        return None
    static = statics[0]
    if not isinstance(static, dict) or static.get("mode") != "Continuous":
        return None
    mods = static.get("modifications")
    if not isinstance(mods, list) or len(mods) != 1:
        return None
    what = when = None
    if static.get("affected") == {"type": "Controller"}:
        for keyword, flag in PLAYER_KEYWORDS.items():
            if mods[0] == {"type": "AddKeyword", "keyword": keyword}:
                what, when = f"Governed::Player(PlayerRules::{flag})", "AsUsual"
    elif static.get("affected") is None and grants_flash(mods[0]):
        what, when = "Governed::CastSpells(Filter::Any)", "AsInstant"
    if what is None or when is None:
        return None
    grant, _ = only_grant(code, "Continuous")
    grant.take("affected")
    grant.take("modifications")
    grant.finish()
    code.take("target")
    return changed(what, when, effect_until(code, build))


def lasting_self(code: Node, build: Build) -> str | None:
    """ "When this creature blocks, it loses defender.": a change to this permanent whose
    text states no duration lasts for good (CR 611.2a), which Phase writes as no duration.
    """
    statics = code.fields.get("static_abilities")
    if (
        code.fields.get("duration") is not None
        or build.scope.duration is not None
        or code.fields.get("target") is not None
        or not isinstance(statics, list)
        or len(statics) != 1
        or not isinstance(statics[0], dict)
        or statics[0].get("mode") != "Continuous"
        or statics[0].get("affected") != {"type": "SelfRef"}
        or not names_self(build.description)
    ):
        return None
    code.fields.pop("duration", None)
    return generic_effect(code, build, "Permanent")


SELF_SUBJECTS.add(names_self)
GENERIC_EFFECT_HEADS.add(player_grant)
GENERIC_EFFECT_HEADS.add(lasting_self)
for _mode, _reader in (
    ("MustBeBlocked", must_be_blocked),
    ("MustBeBlockedByAll", must_be_blocked_by_all),
    ("CantBeBlockedBy", cant_be_blocked_by),
    ("CantBeBlockedExceptBy", cant_be_blocked_except_by),
    ("MayPlayAdditionalLand", land_plays),
    ("AdditionalLandDrop", land_plays),
):
    GENERIC_EFFECT_MODES.register(_mode, _reader)

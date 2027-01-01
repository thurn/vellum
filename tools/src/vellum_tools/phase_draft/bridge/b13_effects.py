"""Coin flips, power and toughness switches, forced blocks and extra turns.

Phase nests what a flip's result does in `win_effect` and `lose_effect`, each an ability,
so Vellum says the flip and then one `if_then` for each result the card names. A
`ForceBlock` node says which creature blocks but, without its `attacker` field, not what it
blocks: the reader accepts that field, or a trigger of the permanent itself whose text says
the creature blocks "it", and rejects every other wording.
"""

from __future__ import annotations

import re

from ..build import Build
from ..compose import ability
from ..effects import affected, targeted
from ..node import Node, Unsupported, fixed
from ..registry import DURATIONS, EFFECTS, duration_key
from ..targets import target

# The permanent with the ability, as the card names itself.
THIS: str = r"(?:~|this creature)"
NAMES_THIS: re.Pattern[str] = re.compile(rf"\bblocks? {THIS} this ", re.IGNORECASE)
# A trigger of the permanent itself, in which "it" can only be that permanent.
BLOCKS_IT: re.Pattern[str] = re.compile(
    rf"^(?:when|whenever) {THIS} (?:enters|attacks), (?:you may have )?target creature"
    r"(?: defending player controls)? blocks? it this (?:combat|turn) if able\.$",
    re.IGNORECASE,
)


def refuse(kind: str, field: str, detail: str) -> Unsupported:
    return Unsupported(f"effect.{field}: {detail}", f"effect:{kind}.{field}")


def plain_scope(build: Build, kind: str) -> None:
    if build.scope.all_players or build.scope.up_to is not None:
        raise refuse(kind, "scope", "unsupported player scope or target count")


def flip_coins(code: Node, build: Build) -> str:
    plain_scope(build, "FlipCoins")
    if build.scope.duration is not None:
        raise refuse("FlipCoins", "duration", "a flip has none")
    flips = Node(code.take("flips"), "flips")
    flips.expect("type", "Exactly", required=True)
    count = fixed(flips.take("count"))
    flips.finish()
    if count != 1:
        raise refuse("FlipCoins", "flips", "more than one coin")
    results = (
        ("if_you_win_the_flip()", code.take("win_effect")),
        ("if_you_lose_the_flip()", code.take("lose_effect")),
    )
    steps = ["flip_coin(you())"]
    bodies: list[str] = []
    # The nested abilities are read with this effect's own "may" and text put back after.
    saved = (build.description, build.optional, build.chose_itself)
    for test, node in results:
        if node is None:
            continue
        effects = ability(node, build, parent=True).effects
        body = effects[0] if len(effects) == 1 else f"sequence(&[{', '.join(effects)}])"
        steps.append(f"if_then({test}, &{body})")
        bodies.append(body)
        build.description, build.optional, build.chose_itself = saved
    if len(bodies) == 2:
        # Both results read the flip, so the definition check takes them only as one
        # instruction right after it.
        steps[1:] = [f"if_else({results[0][0]}, &{bodies[0]}, &{bodies[1]})"]
    if len(steps) == 1:
        return steps[0]
    return f"sequence(&[{', '.join(steps)}])"


def switch_pt(code: Node, build: Build) -> str:
    plain_scope(build, "SwitchPT")
    duration = build.scope.duration
    if duration != "UntilEndOfTurn":
        raise refuse("SwitchPT", "duration", f"unsupported {duration!r}")
    subject = target(code.take("target"), build, None)
    build.subject = subject
    if not subject.objects:
        raise refuse("SwitchPT", "target", "expected a creature")
    until = DURATIONS.reader(duration_key(duration))(duration, build)
    return targeted(
        build,
        subject,
        f"modify({subject.objects}, &[Modification::SwitchPt], {until})",
    )


def blocked_attacker(code: Node, build: Build) -> None:
    """Checks that the creature blocked is the permanent with the ability."""
    attacker = code.take("attacker")
    if attacker == {"type": "Source"}:
        if NAMES_THIS.search(build.description):
            return
    elif attacker is None and BLOCKS_IT.match(build.description):
        return
    raise refuse("ForceBlock", "attacker", "the creature blocked is not known")


def force_block(code: Node, build: Build) -> str:
    plain_scope(build, "ForceBlock")
    duration = code.take("duration")
    if build.scope.duration not in (None, duration):
        raise refuse("ForceBlock", "duration", "differs from the ability's")
    if duration not in ("UntilEndOfTurn", "UntilEndOfCombat"):
        raise refuse("ForceBlock", "duration", f"unsupported {duration!r}")
    blocked_attacker(code, build)
    subject = target(code.take("target"), build, None)
    build.subject = subject
    if not (subject.spec and subject.objects):
        raise refuse("ForceBlock", "target", "expected a target creature")
    until = DURATIONS.reader(duration_key(duration))(duration, build)
    rule = (
        "RuleChange { players: Players::You, what: Governed::BlocksIfAble { "
        f"blockers: {subject.objects}, attackers: this() }}, when: When::AsUsual }}"
    )
    return targeted(build, subject, f"change_rule(&{rule}, {until})")


def extra_turn(code: Node, build: Build) -> str:
    plain_scope(build, "ExtraTurn")
    subject = affected(code, build, "ExtraTurn")
    if not subject.players:
        raise refuse("ExtraTurn", "target", "expected a player")
    # `TurnEffect::ExtraTurn` is one turn, and Vellum has no "two extra turns".
    code.expect("count", None)
    return targeted(build, subject, f"extra_turn({subject.players})")


for _kind, _reader in (
    ("FlipCoins", flip_coins),
    ("SwitchPT", switch_pt),
    ("ForceBlock", force_block),
    ("ExtraTurn", extra_turn),
):
    EFFECTS.register(_kind, _reader)

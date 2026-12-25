"""Pairs a clause of Oracle text with the description Phase gives an ability when the two
differ only in wording (`draft.match_clause`).

Phase reads such an ability completely, but its `description` can differ from the card's
sentence by a word. Both texts have already been through `render_diff.normalize`. A word
that Phase's description lacks, or has in excess, is accepted only where the Phase node
itself proves what the card says.
"""

from __future__ import annotations

import re
from collections.abc import Iterator, Sequence
from typing import cast

from . import card_store

Json = card_store.Json

# What Phase appends to a mana ability that does more than make mana. No card prints it.
AS_INSTANT = " Activate only as an instant."
# Words with which a card leaves itself out of a group.
EXCLUDES_SELF: re.Pattern[str] = re.compile(r"\b(?:other|another|except)\b", re.I)


def description(raw: object, text: str, said: Sequence[str] = ()) -> str:
    """`text` without the sentence Phase adds for the node's `AsInstant` restriction,
    unless a line `said` by the card has it."""
    if isinstance(raw, dict) and not any(AS_INSTANT.strip() in line for line in said):
        restrictions = cast(Json, raw).get("activation_restrictions")
        if restrictions == [{"type": "AsInstant"}]:
            return text.removesuffix(AS_INSTANT)
    return text


def _has_another(value: object) -> bool:
    if isinstance(value, dict):
        node = cast(Json, value)
        return node == {"type": "Another"} or any(map(_has_another, node.values()))
    if isinstance(value, list):
        return any(map(_has_another, cast(list[object], value)))
    return False


def excludes_self(field_name: str, raw: object) -> bool:
    """Whether a static ability's node leaves its own object out of the group it affects,
    with the property `Another`."""
    return (
        field_name == "static_abilities"
        and isinstance(raw, dict)
        and _has_another(cast(Json, raw).get("affected"))
    )


def _spelling(part: str) -> str:
    """One spelling of what Oracle and Phase space or capitalise differently."""
    # Phase writes "{E}{E} ." with a space before the punctuation.
    part = re.sub(r"(\}) +(?=[.,])", r"\1", part)
    part = re.sub(r"\bthe Ring\b", "the ring", part)
    # A quoted ability's "this token" or "this emblem" is what has the ability
    # (CR 201.5a).
    return re.sub(
        r'"[^"]*"',
        lambda quoted: re.sub(r"(?i)\bthis (?:token|emblem)\b", "~", quoted[0]),
        part,
    )


def _short_names(name: str) -> list[str]:
    """The ways a card may shorten its name: its first words ("Kaervek", "King Darien"),
    or a title and one later word ("Lieutenant Sulu")."""
    words = name.split(" // ")[0].replace(",", "").split()
    found = [" ".join(words[:n]) for n in range(1, len(words))]
    found += [f"{words[0]} {later}" for later in words[2:]]
    return [form for form in found if form.lower() not in ("a", "an", "the")]


def _names_self(oracle: str, phase: str, name: str) -> bool:
    """Whether the two agree once each `~` of Phase's text may stand for a short name."""
    forms = _short_names(name)
    if "~" not in phase or not forms:
        return False
    alternatives = "|".join(re.escape(f) for f in sorted(forms, key=len, reverse=True))
    pattern = rf"(?:~|(?:{alternatives})(?![\w-]))".join(
        re.escape(piece) for piece in phase.split("~")
    )
    return re.fullmatch(pattern, oracle, flags=re.I) is not None


def _without_other(oracle: str) -> Iterator[str]:
    for match in re.finditer(r"\bother ", oracle, flags=re.I):
        yield oracle[: match.start()] + oracle[match.end() :]


def same(oracle: str, phase: str, name: str, another: bool) -> bool:
    """Whether the Oracle clause `oracle` and Phase's clause `phase` say the same, for the
    card `name`. `another` is `excludes_self` of the ability's node: it lets Phase omit
    "other", and it refuses a clause that never leaves the card itself out."""
    if another and not EXCLUDES_SELF.search(oracle):
        return False
    oracle, phase = _spelling(oracle), _spelling(phase)
    if oracle == phase or _names_self(oracle, phase, name):
        return True
    if not another or EXCLUDES_SELF.search(phase):
        return False
    # Removing the word can leave a capital where Phase's sentence starts in lower case.
    return any(
        shorter.casefold() == phase.casefold() for shorter in _without_other(oracle)
    )


OUTSIDE_SPELL = (".on_the_stack()", ".in_graveyard()", "Trigger::CYCLED")


def spell_static(expression: str) -> bool:
    """Whether the ability is a rule about the spell itself, which sits beside an instant's
    or sorcery's spell ability and is no part of it: "This spell can't be countered."
    or "This spell costs {1} less to cast if ...", or a trigger of the card from another
    zone, as "When you cycle this card".
    """
    if expression.startswith("Ability::when_cycled(") or (
        # A triggered ability that works elsewhere than the battlefield.
        expression.startswith("Ability::triggered(")
        and any(zone in expression for zone in OUTSIDE_SPELL)
    ):
        return True
    return expression.startswith("Ability::rule_change(") and (
        "what: Governed::Counter(Objects::This), when: When::Never" in expression
        or ".on_the_stack()" in expression
    )

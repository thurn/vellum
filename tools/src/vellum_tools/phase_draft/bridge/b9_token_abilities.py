"""The quoted abilities of a creature token (CR 111.3: the effect that creates a token
defines its characteristics, among them its abilities): 'create a ... token with "When
this token dies, you gain 1 life."'.

Phase reports each ability as an entry of the token's `static_abilities`. A triggered or
activated ability is a `Continuous` entry that grants it to the token itself
(`GrantTrigger`, `GrantAbility`); any other entry is the static ability itself. The token's
definition states them with `.abilities(&[..])`.

The reader takes a token only when the description and Phase both give it abilities, one
quotation for each entry, and nothing else is said about the token. The caller then matches
the token to one record of the card store and hands it to the returned check, which compares
the quoted text with the record's rules text.
"""

from __future__ import annotations

import re
from typing import cast

from .. import compose, statics, triggers
from ..build import Ability, Build
from ..node import Json, Node, Unsupported
from ..registry import TOKEN_ABILITIES, TokenAbilities

KIND = "effect:Token.static_abilities"
RECORD = "effect:Token.record"
QUOTED: re.Pattern[str] = re.compile(r'["“]([^"“”]*)["”]')
# What stands for a quotation while the sentence around it is read.
MARK = "\x00"
WORD = r"[a-z]+(?: strike)?"
KEYWORD = (
    "(?:flying|first strike|double strike|deathtouch|defender|haste|hexproof"
    "|indestructible|lifelink|menace|reach|trample|vigilance|flash)"
)
# 'with <keywords>', which the caller checks against Phase's and the record's keywords.
TOKEN_KEYWORDS: re.Pattern[str] = re.compile(
    rf"\bwith {KEYWORD}(?:(?:, | and |, and ){KEYWORD})*", re.I
)
# 'with "..." and "..."', after any keywords: "with flying and "..."".
WITH_QUOTES: re.Pattern[str] = re.compile(
    rf"\bwith (?P<keywords>(?:{WORD}(?:, | and |, and ))*)"
    rf"(?P<quotes>{MARK}(?:(?:, | and |, and ){MARK})*)",
    re.I,
)
SELF: re.Pattern[str] = re.compile(
    r"~|\bthis (?:token|creature|artifact|enchantment|land|permanent)\b", re.I
)


def reject(reason: str, kind: str = KIND) -> Unsupported:
    return Unsupported(f"Token: {reason}", kind)


def said(text: str) -> str:
    """An ability's text as one comparable line: without reminder text, and with the
    token's ways of naming itself spelled alike."""
    text = re.sub(r"\([^)]*\)", "", text).replace("’", "'")
    return SELF.sub("~", " ".join(text.split())).casefold().rstrip(".,")


def quotations(description: str) -> list[str]:
    """The quoted abilities of the sentence that creates the token, which must say nothing
    else about it."""
    quoted = QUOTED.findall(description)
    # A period inside a quotation also ends the sentence around it.
    marked = QUOTED.sub(
        lambda m: MARK + ("." if m[1].endswith(".") else ""), description
    )
    sentences = [s for s in re.split(r"(?<=\.)\s+", marked) if MARK in s]
    if len(sentences) != 1 or sentences[0].count(MARK) != len(quoted):
        raise reject("quotations in more than one sentence", RECORD)
    created = re.search(r"\bcreates?\b.*", sentences[0], re.I)
    if created is None:
        raise reject("a quotation outside the creating sentence", RECORD)
    found = list(WITH_QUOTES.finditer(created[0]))
    if len(found) != 1 or found[0]["quotes"].count(MARK) != len(quoted):
        raise reject("a quotation the token is not created with", RECORD)
    # The keywords stay for the keyword reader's check.
    rest = WITH_QUOTES.sub(
        lambda m: f"with {m['keywords']}" if m["keywords"] else "", created[0]
    )
    rest = TOKEN_KEYWORDS.sub("", rest)
    if re.search(r"\b(?:with|has|have|gains?|gets?)\b", rest, re.I):
        raise reject("the description has a clause Phase's fields do not", RECORD)
    return quoted


def token_build(code: Node, build: Build) -> Build:
    """A translation of the token's own: its abilities share no targets, wording or
    hoisted parts with the card's ability that creates it."""
    types = code.fields.get("types")
    core = [t for t in cast(list[object], types or []) if t in ("Artifact", "Creature")]
    return Build(card_type={"supertypes": [], "core_types": core, "subtypes": []})


def one_ability(value: object, build: Build) -> Ability:
    """The ability one `static_abilities` entry of a token gives it."""
    node = Node(value, "Token.static_abilities")
    modifications = node.fields.get("modifications")
    granted = [
        m
        for m in cast(list[object], modifications or [])
        if isinstance(m, dict) and m.get("type") in ("GrantTrigger", "GrantAbility")
    ]
    if not granted:
        return statics.static(value, build)
    if len(cast(list[object], modifications)) != 1:
        raise reject("an entry that grants more than one thing")
    node.expect("mode", "Continuous", required=True)
    node.expect("affected", {"type": "SelfRef"}, required=True)
    node.expect("condition", None)
    node.expect("affected_zone", None)
    node.expect("effect_zone", None)
    node.expect("active_zones", [])
    node.expect("characteristic_defining", False)
    node.expect("description", None)
    node.take("modifications")
    node.finish()
    grant = Node(granted[0], "Token.static_abilities.modifications")
    if grant.take("type") == "GrantTrigger":
        trigger = grant.take("trigger")
        grant.finish()
        return triggers.triggered(trigger, build)
    definition = grant.take("definition")
    grant.finish()
    return compose.ability(definition, build)


def token_abilities(code: Node, build: Build) -> TokenAbilities | None:
    """The token's abilities as `Ability` expressions and the check of its store record,
    or None for a token that neither Phase nor the description gives any."""
    entries = code.take("static_abilities", [])
    quoted = QUOTED.findall(build.description)
    if not entries and not quoted:
        return None
    if not isinstance(entries, list) or not entries:
        raise reject("a quoted ability Phase does not report", RECORD)
    if not quoted:
        raise reject("an ability the description does not quote")
    spoken: list[str] = quotations(build.description)
    if len(entries) != len(spoken):
        raise reject("Phase's abilities differ in number from the quoted ones")
    # Phase can drop how the token arrives, which the card's ability must not.
    arrives = QUOTED.sub("", build.description).casefold()
    for flag, word in (("tapped", "tapped"), ("enters_attacking", "attacking")):
        if not code.fields.get(flag) and re.search(
            rf"\bcreates?\b.*\b{word}\b", arrives
        ):
            raise reject(f"the description says {word} and Phase does not", RECORD)
    expressions: list[str] = []
    for entry in entries:
        own = token_build(code, build)
        ability = one_ability(entry, own)
        if any(own.mark()) or ability.relative_index is not None:
            raise reject("an ability that needs more than its own expression")
        build.uses |= own.uses
        expressions.append(ability.expression())

    def check(record: Json) -> None:
        faces = cast(list[Json], record["faces"])
        listed = record.get("keywords")
        keywords = {str(k).casefold() for k in cast(list[object], listed or [])}
        printed = [
            said(line)
            for line in str(faces[0].get("oracle_text") or "").splitlines()
            # A keyword line is matched with the keywords.
            if not {word.strip().casefold() for word in line.split(",")} <= keywords
        ]
        if [line for line in printed if line] != [said(text) for text in spoken]:
            raise reject("the quoted ability differs from the record's text", RECORD)

    return expressions, check


TOKEN_ABILITIES.add(token_abilities)

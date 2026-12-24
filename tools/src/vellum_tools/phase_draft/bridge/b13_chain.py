"""A condition or a "you may" that covers more than one link of a sub-ability chain.

Phase marks the first link alone, or repeats a condition on some of the links it covers, so
the sentences of the Oracle text decide what is covered:

- links that repeat the same condition are covered by it, and when every link after
  them states a condition of its own, nothing else is;
- a sentence with one instruction covers one link: "If you control a Wizard, draw a card."
- a sentence with several covers every link after it only when it is the last sentence of
  the ability: "Then if ..., sacrifice it, it deals 2 damage, and you gain 2 life." A "you
  may" sentence may also be followed by "If you do", which ends what it covers.

Anything else is `Unsupported`: `sub_ability.condition@chain` or `ability.optional@chain`.
"""

from __future__ import annotations

import re
from typing import cast

from ..build import Build, Link
from ..node import Json, Unsupported, tag
from ..registry import ABILITY_FIELDS, CHAIN_SPANS

SENTENCES: re.Pattern[str] = re.compile(r"(?<=[.!])\s+|\n+")
REMINDER: re.Pattern[str] = re.compile(r"\s*\([^()]*\)")
MAY: re.Pattern[str] = re.compile(r"\byou may\b", re.IGNORECASE)
IF: re.Pattern[str] = re.compile(r"\bif\b", re.IGNORECASE)
ABILITY_WORD: re.Pattern[str] = re.compile(r"^[A-Z][\w' ]* — ")
LEADING_IF: re.Pattern[str] = re.compile(r"(?:Then,? )?If [^,]*, (?P<rest>.*)")
# "[Instruction] if [condition].", with nothing joined after the condition.
TRAILING_IF: re.Pattern[str] = re.compile(
    r"(?:Then,? )?(?P<rest>.+?) if (?!.*(?:,|\bthen\b)).*"
)
# What joins two instructions of one sentence.
JOINED: re.Pattern[str] = re.compile(r",|;|\band\b|\bthen\b")
FOLLOWING: re.Pattern[str] = re.compile(r"(?:If|When) (?:you|they|that player) do\b")
# Conditions that say a link follows from the instructions before it.
FOLLOW_TAGS = ("IfYouDo", "WhenYouDo", "EffectOutcome")


def links_of(child: object) -> list[Json]:
    links: list[Json] = []
    while isinstance(child, dict):
        links.append(cast(Json, child))
        child = cast(Json, child).get("sub_ability")
    return links


def sentences_of(text: str) -> list[str]:
    return [part for part in SENTENCES.split(REMINDER.sub("", text).strip()) if part]


def one_instruction(clause: str) -> bool:
    return JOINED.search(clause) is None


def instructions_of(sentence: str) -> str:
    """The words of a conditional sentence other than its condition, or "," for a
    sentence whose condition cannot be told apart from them."""
    words = ABILITY_WORD.sub("", sentence.rstrip("."))
    found = LEADING_IF.fullmatch(words) or TRAILING_IF.fullmatch(words)
    return found["rest"] if found else ","


def refuse_condition() -> Unsupported:
    return Unsupported(
        "sub_ability.condition: a condition over a chain",
        "sub_ability.condition@chain",
    )


def refuse_may() -> Unsupported:
    return Unsupported(
        "ability.optional: the chain after an optional effect",
        "ability.optional@chain",
    )


def condition_span(text: str, condition: object, child: object) -> int:
    """How many links of `child` the condition of the link before them covers."""
    links = links_of(child)
    same = 0
    while same < len(links) and links[same].get("condition") == condition:
        same += 1
    rest = links[same:]
    if not rest or all(link.get("condition") is not None for link in rest):
        return same
    sentences = sentences_of(text)
    if re.search(r"\binstead\b|\botherwise\b", text, re.IGNORECASE):
        raise refuse_condition()
    conditional = [s for s in sentences if IF.search(s)]
    if not conditional:
        raise refuse_condition()
    if all(map(one_instruction, map(instructions_of, conditional))):
        return same
    if (
        len(conditional) == 1
        and conditional[0] == sentences[-1]
        and LEADING_IF.fullmatch(sentences[-1].rstrip("."))
        and all(link.get("condition") in (None, condition) for link in rest)
        and not any(link.get("optional") for link in links)
    ):
        return len(links)
    raise refuse_condition()


def may_span(text: str, child: object) -> int:
    """How many links of `child` the "you may" of the link before them covers."""
    links = links_of(child)
    if not links:
        return 0
    sentences = sentences_of(text)
    if len(MAY.findall(text)) != 1 or re.search(r"\binstead\b", text):
        raise refuse_may()
    at = next(index for index, s in enumerate(sentences) if MAY.search(s))
    clause = MAY.split(sentences[at])[1].rstrip(".")
    follow = next(
        (i for i, link in enumerate(links) if follows(link)),
        None,
    )
    if follow is not None:
        # "You may X. If you do, Y."
        if at + 1 < len(sentences) and FOLLOWING.match(sentences[at + 1]):
            if follow == 0 or not one_instruction(clause):
                return follow
        raise refuse_may()
    if any(link.get("optional") for link in links):
        raise refuse_may()
    if one_instruction(clause):
        if at + 1 == len(sentences):
            raise refuse_may()
        if any(tag(link.get("effect")) == "" for link in links):
            raise refuse_may()
        return 0
    if at + 1 == len(sentences) and all(not link.get("condition") for link in links):
        return len(links)
    raise refuse_may()


def follows(link: Json) -> bool:
    condition = link.get("condition")
    return condition is not None and tag(condition) in FOLLOW_TAGS


def sibling_condition(value: object, build: Build, link: Link) -> None:
    """`sibling_condition`: `ReplicatedOrBranch` marks a link of "X if {R} was spent and Y
    if {G} was spent", where each link states its own condition and covers only itself. It
    changes nothing that the condition does not say."""
    own = cast(Json, link.raw).get("condition")
    if value != "ReplicatedOrBranch" or own is None:
        raise Unsupported(
            "ability.sibling_condition: unsupported value",
            "ability.sibling_condition",
        )


ABILITY_FIELDS.register("sibling_condition", sibling_condition)
CHAIN_SPANS.register("condition", condition_span)
CHAIN_SPANS.register("optional", may_span)

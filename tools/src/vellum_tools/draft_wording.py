"""The marks that make a drafted ability word a clause as its card does, where Oracle text
words one definition in two ways."""

from __future__ import annotations

import re
from collections.abc import Sequence
from dataclasses import replace

from . import render_diff
from .draft_borrow import SPELL
from .phase_draft.build import JOIN_MARK, Ability

# Oracle paragraph breaks also delimit abilities on permanents. On spells Phase
# may return a builder for each sentence, even within a single paragraph.
SENTENCE: re.Pattern[str] = re.compile(r"(?<=[.!?])\s+|\n+")


def clauses(text: str, context: render_diff.Context) -> tuple[str, ...]:
    normalized = render_diff.normalize(text, context)
    if context.spell:
        return tuple(part for part in SENTENCE.split(normalized) if part)
    return tuple(normalized.splitlines())


# "Deals damage to target creature equal to ...": what is dealt damage comes first.
RECIPIENT_FIRST: re.Pattern[str] = re.compile(r"damage to .+ equal to ", re.IGNORECASE)


# What starts an instruction: a verb, after its subject if the text names one.
SUBJECT = r"(?:(?:you|that player|they|it|its controller|~) )?(?:may )?"
VERB = (
    r"(?:draws?|discards?|loses?|gains? (?=[^.]{0,40}?life\b)|gain control|puts?|creates?|scry|surveil|mills?|returns?|exiles?|"
    r"destroys?|sacrifices?|untaps?|taps?|shuffles?|attach|deals?|investigate|proliferate|"
    r"amass|venture|adds?|search|reveals?|chooses?|activate|transform|counters?|removes?|"
    r"(?:\d+|X) damage)\b"
)
# The first words of a sentence that carries out a further instruction.
NEXT = rf"(?:{SUBJECT}{VERB}|[^.]{{0,40}}? deals\b|you\b|that player\b|target\b|it\b|if\b|when\b)"
JOIN: re.Pattern[str] = re.compile(
    rf"(?P<stop_then>\. Then )"
    rf"|(?P<stop>\.\n?(?=[ \n]*(?!Activate){NEXT}) |\.\n(?={NEXT}))"
    rf"|(?P<then>,? then (?={SUBJECT}{VERB}))"
    # An item inside a list that "and" ends.
    rf"|(?P<item>, (?={SUBJECT}{VERB}[^.]*, and {SUBJECT}{VERB}))"
    rf"|(?P<and>,? and (?={SUBJECT}{VERB})"
    # "Put it into your hand" ends the instruction that found the card.
    rf"(?!put (?:it|them|that card|the rest)\b))",
    re.IGNORECASE,
)
# The joins `Ability::joined` can record.
MOST_JOINS = 2
# Sentences that the renderer would run on with "and" or ", then", so that a full stop
# between them needs recording: a life change, damage or a counter, then what it brings.
RUN_ON: re.Pattern[str] = re.compile(
    r"(?:\blife\b|\bdamage\b|\bcounters? on\b)[^.]*\.[ \n](?:you )?(?:gain|draw|create|scry|untap)",
    re.IGNORECASE,
)
# "You draw", starting an instruction.
YOU_SAID: re.Pattern[str] = re.compile(
    r"(?:^|\. |Then |, |and |: )[Yy]ou (?:draw|discard|create|mill|lose|scry|surveil|"
    r"sacrifice)\b"
)
# The same instructions said of you without naming you.
YOU_UNSAID: re.Pattern[str] = re.compile(
    r"(?:^|\. |Then |then |and |, |: )(?:draw|discard|create|mill|lose|scry|surveil|"
    r"sacrifice|gain|put|destroy|exile|return|search|look|regenerate|tap|untap|choose|"
    r"shuffle|reveal)\b",
    re.IGNORECASE,
)


def same_but_for_joins(one: str, other: str) -> bool:
    """Whether two card files' definitions differ only in the marks of `join_marks` and in
    how they are laid out. The marks change only the text, which the `card-text` check reads,
    so a draft that already renders its card stays as it is without them."""

    def bare(code: str) -> str:
        code = re.sub(r"\s+", "", JOIN_MARK.sub("", code))
        return re.sub(r",(?=[)\]}])", "", code)

    return bare(one) == bare(other)


def body(line: str) -> str:
    """What `line` has carried out: without its reminder text and its cost."""
    line = re.sub(r" ?\([^)]*\)", "", line)
    return line.split(": ", 1)[-1]


def join_marks(lines: Sequence[str]) -> str:
    """The `Ability::says_you` and `Ability::joined` marks that join and address the
    instructions of `lines` as they are written. A sentence break alone is recorded only
    before words that the renderer could otherwise run on."""
    text = "\n".join(body(line) for line in lines)
    joins: list[str] = []
    for found in JOIN.finditer(text):
        # "Search your library for a card, then shuffle" is one instruction.
        then_shuffles = text[found.end() :].lower().startswith("shuffle")
        if then_shuffles and "search" in text[: found.start()].lower():
            continue
        kind = found.lastgroup or "stop"
        joins.append(
            {"stop_then": "StopThen", "stop": "Stop", "then": "Then"}.get(kind, "And")
        )
    marks = ""
    if YOU_SAID.search(text) and not YOU_UNSAID.search(text):
        marks += ".says_you()"
    # Full stops alone are what the renderer writes, but for the pairs it runs on.
    if any(join != "Stop" for join in joins[:MOST_JOINS]) or (
        joins and RUN_ON.search(text)
    ):
        listed = ", ".join(f"vellum_card::Join::{join}" for join in joins[:MOST_JOINS])
        marks += f".joined(&[{listed}])"
    return marks


def lines_saying(
    said: Sequence[str], text: str, context: render_diff.Context
) -> list[str]:
    """The lines of `text`, a face's Oracle text, that have a clause of `said`. A clause
    is normalized, so only the line itself shows how the card words an amount."""
    return [
        line
        for line in text.splitlines()
        if any(part in said for part in clauses(line, context))
    ]


def worded(ability: Ability, lines: Sequence[str]) -> Ability:
    """`ability` with the marks that word it as `lines`, its card's text, do:
    `Ability::where_x` for "loses X life, where X is ..." and `Ability::recipient_first`
    for "deals damage to target creature equal to ..."."""
    marks = ""
    if any("where x is" in line.lower() for line in lines):
        marks += ".where_x()"
    if any(RECIPIENT_FIRST.search(line) for line in lines):
        marks += ".recipient_first()"
    marks += join_marks(lines)
    return replace(ability, builder=ability.builder + marks) if marks else ability


def worded_apart(abilities: Sequence[Ability], lines: Sequence[str]) -> list[Ability]:
    """`abilities`, each marked by `worded`. A plain spell ability stays as it is: the
    spell's abilities merge into one, which is marked."""
    return [
        ability if ability.builder == SPELL else worded(ability, lines)
        for ability in abilities
    ]

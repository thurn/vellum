"""The marks that make a drafted ability word a clause as its card does, where Oracle text
words one definition in two ways."""

from __future__ import annotations

import re
from collections.abc import Sequence
from dataclasses import replace

from . import render_diff
from .draft_borrow import SPELL
from .phase_draft.build import Ability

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
SUBJECT = (
    r"(?:(?:you|that player|they|it|he|she|its controller|that creature's controller|~|that creature|defending player|"
    r"target (?:player|opponent)|each (?:opponent|player|other player)|"
    r"creatures you control) )?(?:may )?"
)
VERB = (
    r"(?:draws?|discards?|loses?|gains? (?=[^.]{0,40}?life\b)|gain control|puts?|creates?|scry|surveil|mills?|returns?|exiles?|"
    r"destroys?|sacrifices?|untaps?|taps?|shuffles?|attach|deals?|investigate|proliferate|"
    r"amass|venture|adds?|search|reveals?|chooses?|activate|transform|counters?|removes?|"
    r"double|assigns?|return|populate|incubate|manifest|blights?|takes? an extra|flips? a coin|gets?(?= (?:\{E|[+-]))|"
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
    rf"(?!put (?:it|them|that card|the rest)\b))"
    # "Put a counter on this creature and a counter on that one": one verb for two.
    r"|(?P<shared> and (?=(?:a|an|one|two|three) (?:[+-]\d/[+-]\d|[a-z]+) counters? on\b))"
    # What a creature that the first instruction changed can or does next.
    r"|(?P<bare>(?<=until end of turn) and (?=(?:can't|must|can)\b))"
    r"|(?P<also>,? and (?=(?:it|he|she|~|that creature) (?:gains|loses|can't)\b|it must\b|"
    r"you may choose new targets\b))",
    re.IGNORECASE,
)
# What a shared verb follows: "put a +1/+1 counter on target creature".
SHARED_BEFORE: re.Pattern[str] = re.compile(r"\bput\b.*\bcounters? on\b", re.IGNORECASE)
# Sentences that the renderer would run on with "and" or ", then", so that a full stop
# between them needs recording: a life change, damage or a counter, then what it brings.
RUN_ON: re.Pattern[str] = re.compile(
    r"(?:\blife\b|\bdamage\b|\bcounters? on\b)[^.]*\.[ \n](?:you )?(?:gain|draw|create|scry|untap)"
    r"|\.[ \n](?:amass|populate|put (?:a|two) [a-z]+ counters? on (?:it|each of them)\b|"
    r"it doesn't untap|you may choose new targets|exile that card|you lose|"
    r"draw (?:a|two) cards?\b|look at the top|you may shuffle|put a \+1/\+1 counter on ~)",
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


# The verbs that an instruction of yours may name "you" before.
YOURS = (
    r"(?:draw|discard|create|mill|lose|gain|scry|surveil|sacrifice|amass|get|put|destroy|"
    r"exile|return|search|look|regenerate|tap|untap|choose|shuffle|reveal|counter)"
)
# An instruction that names "you" for your part, or says the same without naming you.
# Gaining life names "you" by itself, so it is never listed.
SAID: re.Pattern[str] = re.compile(rf"(?:^|, |: |\. )[Yy]ou (?!gain){YOURS}\b")
UNSAID: re.Pattern[str] = re.compile(rf"(?:^|, |: |\. ){YOURS}\b", re.IGNORECASE)


def you_marks(text: str, bounds: Sequence[tuple[int, int]]) -> str:
    """The `Wording` mark for where `text` names "you", whose joins are at `bounds`: every
    instruction of yours, or those listed."""
    starts = [0] + [end for _, end in bounds]
    ends = [start for start, _ in bounds] + [len(text)]
    said: list[int] = []
    unsaid = False
    for n, (start, end) in enumerate(zip(starts, ends, strict=True)):
        part = text[start:end].strip()
        if SAID.search(part):
            said.append(n)
        elif UNSAID.search(part):
            unsaid = True
    after_condition = re.search(r"[Ii]f you do, you ", text) is not None
    if said and (unsaid or after_condition):
        return f".says_you_at(&[{', '.join(map(str, said))}])"
    if YOU_SAID.search(text) and not YOU_UNSAID.search(text):
        return ".says_you()"
    return ""


# The list of a face's wordings, up to the bracket that ends it: no word in it has one, but
# for the lists of one `Wording`.
WORDINGS: re.Pattern[str] = re.compile(
    r"\.wordings\(&\[(?:[^\[\]]|\[(?:[^\[\]])*\])*\]\)"
)


def same_but_for_wordings(one: str, other: str) -> bool:
    """Whether two card files' definitions differ only in the marks that word them and in how they
    are laid out. The marks change only the text, which the `card-text` check reads, so a draft
    that already renders its card stays as it is without them."""

    def bare(code: str) -> str:
        code = WORDINGS.sub("", re.sub(r"\s+", "", code))
        return re.sub(r",(?=[)\]}])", "", code)

    return bare(one) == bare(other)


def body(line: str) -> str:
    """What `line` has carried out: without its reminder text and its cost."""
    line = re.sub(r" ?\([^)]*\)", "", line)
    # A colon inside a quoted ability ends that ability's cost, not this line's.
    colon = line.find(": ")
    quote = line.find('"')
    if colon < 0 or 0 <= quote < colon:
        return line
    return line[colon + 2 :]


def join_marks(lines: Sequence[str], context: render_diff.Context | None = None) -> str:
    """The `Wording::says_you` and `Wording::joined` marks that join and address the
    instructions of `lines` as they are written. A sentence break alone is recorded only
    before words that the renderer could otherwise run on."""
    text = "\n".join(body(line) for line in lines)
    # "... and Axelrod Gunnarson deals 1 damage" says its subject by name.
    if context:
        text = render_diff.unify_self_reference(text, context)
    joins: list[str] = []
    bounds: list[tuple[int, int]] = []
    for found in JOIN.finditer(text):
        # "Search your library for a card, then shuffle" is one instruction.
        then_shuffles = text[found.end() :].lower().startswith("shuffle")
        if then_shuffles and "search" in text[: found.start()].lower():
            continue
        # "Look at the top three cards, then put them back in any order" is one too.
        if re.match(r"put (?:it|them) back\b", text[found.end() :], re.IGNORECASE):
            continue
        kind = found.lastgroup or "stop"
        if kind == "shared":
            sentence = text[: found.start()].rsplit(".", 1)[-1]
            if not SHARED_BEFORE.search(sentence):
                continue
        bounds.append(found.span())
        joins.append(
            {
                "stop_then": "StopThen",
                "stop": "Stop",
                "then": "Then",
                "shared": "AndShared",
                "bare": "AndShared",
            }.get(kind, "And")
        )
    you = you_marks(text, bounds)
    marks = you
    # Full stops alone are what the renderer writes, but for the pairs it runs on. A list
    # of the instructions that say "you" needs the renderer to keep them apart.
    if any(join != "Stop" for join in joins) or (
        joins and (RUN_ON.search(text) or "says_you_at" in you)
    ):
        listed = ", ".join(f"Join::{join}" for join in joins)
        marks += f".joined(&[{listed}])"
    return marks


# The nouns of `ReferenceNoun`, and the words that name an object again, as the renderer
# counts them (`words_at` in `vellum_card_text`'s `named.rs`).
NOUNS: tuple[str, ...] = (
    "Card",
    "Spell",
    "Permanent",
    "Token",
    "Creature",
    "Artifact",
    "Enchantment",
    "Land",
    "Planeswalker",
    "Equipment",
    "Aura",
    "Vehicle",
)
REFERENCE: re.Pattern[str] = re.compile(
    rf"(?<![\w'])(?:{render_diff.SELF}|(?P<pronoun>it|its|them|they)"
    rf"|(?P<attached>(?:enchanted|equipped) (?:{'|'.join(NOUNS)}))"
    rf"|(?:(?P<that>that)|(?P<those>those)|the) (?P<noun>{'|'.join(NOUNS)})(?P<s>s?))"
    r"(?![\w/+-])",
    re.IGNORECASE,
)


def reference_marks(lines: Sequence[str], context: render_diff.Context) -> str:
    """The `Wording::refers` mark that names objects as `lines` do. The renderer leaves out a
    word that could not mean the object its definition names there. A word that it chooses by
    itself on nearly every card is not recorded."""
    text = "\n".join(lines)
    for step in (
        render_diff.strip_reminder_text,
        render_diff.unify_punctuation,
        render_diff.unify_self_reference,
        render_diff.neuter_pronouns,
    ):
        text = step(text, context)
    # The renderer writes these pronouns itself, and a mark for one stops the sentences
    # of two abilities joining ("gets +0/+2 and assigns ...").
    text = text.replace("its toughness rather than its power", "toughness")
    listed: list[str] = []
    named = False
    before = ""
    for n, found in enumerate(REFERENCE.finditer(text)):
        if found["pronoun"]:
            word = "It"
            # The renderer calls an object it has just called "it" the same again, and "them"
            # what an instruction took, unless the card's name is a word it could use.
            known = not named and (before == "It" or found["pronoun"][:2] == "th")
        elif found["attached"]:
            word, known = "", True
        elif not found["noun"]:
            # It names the card where the text has named nothing, or something else.
            word, known, named = "Name", before not in ("Name", "It"), True
        elif bool(found["s"]) if found["that"] else found["those"] and not found["s"]:
            word, known = "", True
        else:
            which = "That" if found["that"] or found["those"] else "The"
            noun = found["noun"].capitalize()
            word, known = f"{which}(ReferenceNoun::{noun})", False
        if not known:
            listed.append(f"({n}, Reference::{word})")
        before = word
    return f".refers(&[{', '.join(listed)}])" if listed else ""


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


def worded(
    ability: Ability, lines: Sequence[str], context: render_diff.Context
) -> Ability:
    """`ability` with the marks that word it as `lines`, its card's text, do:
    `Ability::where_x` for "loses X life, where X is ...", `Ability::recipient_first`
    for "deals damage to target creature equal to ..." and its `Wording`."""
    marks = ""
    if any("where x is" in line.lower() for line in lines):
        marks += ".where_x()"
    if any(RECIPIENT_FIRST.search(line) for line in lines):
        marks += ".recipient_first()"
    wording = join_marks(lines, context) + reference_marks(lines, context)
    return replace(ability, builder=ability.builder + marks, wording=wording)


def worded_apart(
    abilities: Sequence[Ability], lines: Sequence[str], context: render_diff.Context
) -> list[Ability]:
    """`abilities`, each marked by `worded`. A plain spell ability stays as it is: the
    spell's abilities merge into one, which is marked."""
    marked = [
        ability if ability.builder == SPELL else worded(ability, lines, context)
        for ability in abilities
    ]
    # The words of a paragraph that says several abilities are numbered from its start, so
    # the first of them records them all.
    return [
        (
            ability
            if n == 0 or ability.builder == SPELL
            else replace(ability, wording=join_marks(lines, context))
        )
        for n, ability in enumerate(marked)
    ]


QUOTED: re.Pattern[str] = re.compile(r'"([^"]+)"')


def wordings(abilities: Sequence[Ability], grants: int = 0, text: str = "") -> str:
    """The `Face::wordings` call that lists the marks of a face's abilities, and of the one
    ability it grants, which `text`, its Oracle text, quotes, when that names "you"."""
    listed = [
        f"Wording::of({index}){ability.wording}"
        for index, ability in enumerate(abilities)
        if ability.wording
    ]
    quoted = QUOTED.findall(text)
    if grants == 1 and len(quoted) == 1 and ".says_you()" in join_marks(quoted):
        listed.append("Wording::of_grant(0).says_you()")
    return f".wordings(&[{', '.join(listed)}])" if listed else ""

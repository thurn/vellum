"""`card render [names | --all]`: each card's rendered rules text against its Oracle text.

A card's definition is data, and `vellum_card::render` turns it back into English. When the English
differs from the card's Oracle text in the card store, either the definition does something other
than the card says (a rules error, which is the reason this check exists) or a template words it differently.

Both texts go through the same normalizations first (`NORMALIZATIONS`, in order), each a named
function that absorbs one way Oracle text varies without changing what the card does. Then each
face's paragraphs (its lines) are compared, and a paragraph that differs is shown as a word diff:
`[-removed-]` for Oracle's words the render lacks and `{+added+}` for the render's own.

`--all` renders every card written in a file and prints the match rate, then the mismatches
grouped by cause, a cause being one changed run of words (`'him' -> 'it'`), so cards that a
single template words wrongly fall in one group.

`card check` runs `check` as its last step (card_check.render): a mismatch fails it.
"""

from __future__ import annotations

import argparse
import difflib
import json
import re
import subprocess
import sys
from collections.abc import Callable, Iterable
from dataclasses import dataclass, field
from pathlib import Path
from typing import cast

from . import card, card_store, paths, workspace

Json = card_store.Json


@dataclass(frozen=True)
class Face:
    """One face: its name and its rules text, one paragraph per line."""

    name: str
    text: str
    # Whether it is an instant or a sorcery, by its Oracle type line.
    spell: bool = False
    legendary: bool = False


@dataclass(frozen=True)
class Context:
    """What a normalization needs to know of the face being compared."""

    # The names the card refers to itself by, longest first.
    names: tuple[str, ...]
    # Whether the face is an instant or a sorcery, whose text is one spell ability.
    spell: bool = False


def context_of(
    card_name: str,
    faces: Iterable[str],
    spell: bool = False,
    *,
    legendary: bool = False,
) -> Context:
    """Collect the full names and abbreviated self-references used in Oracle text."""
    names: set[str] = set()
    for name in [card_name, *faces, *card_name.split(" // ")]:
        names.add(name)
        if ", " in name:
            names.add(name.split(", ")[0])
        elif legendary:
            first, epithet, _ = name.partition(" the ")
            if epithet and first and " " not in first:
                names.add(first)
    return Context(tuple(sorted(names, key=len, reverse=True)), spell)


def strip_reminder_text(text: str, context: Context) -> str:
    """Removes parenthesized reminder text (CR 207.2a).

    Keep standalone tap-for-mana text when Oracle prints it for a land's intrinsic
    mana abilities (CR 305.6). A land creature's explanation of its rules is
    still reminder text.
    """
    lines = text.split("\n")
    return "\n".join(
        (
            line[1:-1]
            if re.fullmatch(r"\(\{T\}: Add [^()]+\.\)", line)
            else re.sub(r" ?\([^()]*\)", "", line)
        )
        for line in lines
    )


SELF = "~"

# The words a card's rules text uses for the object it is printed on (CR 201.5), besides its
# name: "this creature", "this spell" and so on, by its card type.
SELF_WORDS: str = (
    r"this (?:artifact|battle|creature|enchantment|land|permanent|planeswalker|spell"
    r"|card|Equipment|Aura|Vehicle|Saga|Siege)"
)


def unify_self_reference(text: str, context: Context) -> str:
    """Writes every way the card names itself as `~`. Oracle uses the card's name on older
    cards and on legendary ones, and "this creature" (by type) on cards since 2024; the renderer
    picks one by rule. "Exile Rift Wave." (on a card named Rift Wave) and "Exile this spell." both become "Exile ~." A
    legendary card's short name counts too: "Ana" for "Ana, the Sky Sage". So does the name's
    possessive, as "this creature's" does: "Tarmogoyf's power" becomes "~'s power"."""
    names = "|".join(re.escape(n) for n in context.names)
    pattern = (
        rf"\b(?:{names})(?!\w)(?!'(?!s\b))|\b{SELF_WORDS}\b" if names else SELF_WORDS
    )
    return re.sub(pattern, SELF, text, flags=re.IGNORECASE)


# Typographic variants and their plain form: curly quotes, the minus sign Oracle prints on
# loyalty costs and the en dash, and the non-breaking space.
PLAIN: dict[str, str] = {
    "“": '"',
    "”": '"',
    "‘": "'",
    "’": "'",
    "−": "-",
    "–": "-",
    " ": " ",
}


def unify_punctuation(text: str, context: Context) -> str:
    """Writes quotes, dashes and spaces one way. Oracle prints a minus sign (U+2212) on loyalty
    costs and curly quotes in some printings, where a template might use '-' and '"': "−3:"
    becomes "-3:". An em dash keeps its spaces trimmed: "Evoke — Exile" becomes "Evoke—Exile".
    """
    for fancy, plain in PLAIN.items():
        text = text.replace(fancy, plain)
    return re.sub(r" *— *", "—", text)


def unify_token_ability(text: str, context: Context) -> str:
    """Uses one wording for the quoted ability of a creature token being created.

    Oracle may print 'creature token. It has "..."' or 'creature token with "..."'.
    Inside that ability, "this token" refers to the token the ability belongs to.
    """

    def ability(match: re.Match[str]) -> str:
        written = re.sub(r"\bthis token\b", SELF, match[2], flags=re.IGNORECASE)
        return f'{match[1]} with "{written}"'

    return re.sub(
        r'\b(creature tokens?)(?: with|\. It has|\. They have) "([^"\n]+)"',
        ability,
        text,
    )


def unify_whitespace(text: str, context: Context) -> str:
    """Collapses runs of spaces and trims each line, and drops empty lines: Oracle has none
    within a face, and the removal of reminder text can leave them. "Flying  \\n\\n" becomes
    "Flying"."""
    lines = (re.sub(r"[ \t]+", " ", line).strip() for line in text.split("\n"))
    return "\n".join(line for line in lines if line)


def strip_loyalty_brackets(text: str, context: Context) -> str:
    """Removes the brackets from loyalty prefixes such as Phase's `[+2]:`.

    Run after punctuation and whitespace normalization so the prefix starts
    the line and minus signs use the same spelling.
    """
    return re.sub(r"^\[([+-][0-9]+|-X|0)\](?=:)", r"\1", text, flags=re.M)


def strip_raid_word(text: str, context: Context) -> str:
    """Removes the raid ability word from the start of a paragraph. Ability words "have no
    special rules meaning" (CR 207.2c), and the ability's own "if you attacked this turn" says
    all that it does, so the renderer prints none for raid."""
    return re.sub(r"^Raid—", "", text, flags=re.M)


def unify_nonlegendary_copy(text: str, context: Context) -> str:
    """Writes the exception that a copied spell isn't legendary one way. Oracle says "except it
    isn't legendary if the spell is legendary" on some cards and "except the copy isn't
    legendary" on others: a copy of a spell that isn't legendary isn't either way. Both become
    "except it isn't legendary"."""
    return re.sub(
        r"\bexcept (?:it|the copy) isn't legendary(?: if the spell is legendary)?",
        "except it isn't legendary",
        text,
    )


# The personal pronouns Oracle uses for a named character, and the one a template uses for any
# object. "Her" is "its" before a noun ("her loyalty abilities") and "it" otherwise.
PRONOUNS: list[tuple[str, str]] = [
    (r"\b[Hh]er(?= [a-z])", "its"),
    (r"\b(?:him|her)\b", "it"),
    (r"\bhis\b", "its"),
    (r"\b(?:he|she)\b", "it"),
    (r"\b(?:He|She)\b", "It"),
    # A card named for several characters, such as Spiders-Man, is "they".
    (r"\bif they were cast\b", "if it was cast"),
]


def neuter_pronouns(text: str, context: Context) -> str:
    """Writes a character's pronouns as "it": Oracle calls a legendary planeswalker or creature
    "him" or "her", which no definition records, and the renderer says "it". "Exile Ana, then
    return him to the battlefield under his owner's control" becomes "... return it to the
    battlefield under its owner's control"."""
    for pattern, plain in PRONOUNS:
        text = re.sub(pattern, plain, text)
    return text


def drop_implied_control(text: str, context: Context) -> str:
    """Removes "under your control" after "to the battlefield tapped": an effect that puts an
    object onto the battlefield without saying whose it is makes it enter under its controller's
    control (CR 110.2a), so Oracle's "return it to the battlefield tapped" and the renderer's
    "... tapped under your control" say the same. "Return it to the battlefield tapped under your
    control" becomes "Return it to the battlefield tapped"."""
    return re.sub(r"(to the battlefield tapped) under your control", r"\1", text)


def sort_mana_choices(text: str, context: Context) -> str:
    """Puts the mana symbols an ability chooses among in WUBRG order: Oracle lists a land's
    colors in the order of its basic land types, where the renderer uses color order, and the
    choice is the same either way. "Add {G}, {W}, or {U}" becomes "Add {W}, {U}, or {G}".
    """

    def sort(match: re.Match[str]) -> str:
        found = re.findall(r"\{[^}]+\}", match.group(2))
        order = "WUBRGC"
        found.sort(key=lambda m: order.index(m[1]) if m[1] in order else -1)
        joiners = re.findall(r"\}([^{]*)\{", match.group(2))
        out = found[0]
        for joiner, symbol in zip(joiners, found[1:], strict=True):
            out += joiner + symbol
        return match.group(1) + out

    choices = r"(\{[^}]+\}(?:(?:, |,? or )\{[^}]+\})+)"
    return re.sub(rf"(\b[Aa]dd ){choices}", sort, text)


def unify_mana_symbols(text: str, context: Context) -> str:
    """Writes each mana symbol in upper case with its hybrid halves in WUBRG order and pulls it
    apart from the next one by a space, so the word diff compares symbols, not runs of them.
    "{t}" becomes "{T}", "{U/W}" "{W/U}" and "{2}{W}" "{2} {W}"."""

    def symbol(match: re.Match[str]) -> str:
        parts = match.group(1).upper().split("/")
        order = "WUBRGCS"
        parts.sort(key=lambda p: order.index(p) if p in order else -1)
        return "{" + "/".join(parts) + "}"

    text = re.sub(r"\{([^{}]+)\}", symbol, text)
    return re.sub(r"\}(?=\{)", "} ", text)


def lower_sentence_starts(text: str, context: Context) -> str:
    """Lower-cases the first letter of each sentence, which a template may capitalize where
    Oracle continues a sentence, or the other way round: "Draw a card." and "draw a card." are
    the same, and so are "A spell" and "a spell". A capital `~` start is already the same.
    """
    return re.sub(
        r'(^|[.:!?—"]\s*|\n)([A-Z])(?=[a-z]|(?<=A) )',
        lambda m: m.group(1) + m.group(2).lower(),
        text,
    )


# A keyword line: words, optionally with a cost or number, separated by commas, with no
# sentence punctuation. CR 702.1: "the object lists only the name of the ability as a
# “keyword”", some with a cost or number after it.
KEYWORD_PART = r"[a-z][a-z' ]*(?: [{}0-9A-Z/ ]+| [0-9]+| [a-z]+)*"
KEYWORD_LINE: re.Pattern[str] = re.compile(rf"^{KEYWORD_PART}(?:, {KEYWORD_PART})*$")


def sort_keyword_lines(text: str, context: Context) -> str:
    """Puts each keyword of a run of keyword lines on its own line, sorted. Oracle groups
    keywords on one line, "Flying, vigilance", in its own order, where the renderer writes one
    per line: "Flying, vigilance" and "vigilance\\nflying" become "flying\\nvigilance". It runs
    after `lower_sentence_starts`, so the keywords compare in lower case."""
    out: list[str] = []
    run: list[str] = []
    for line in [*text.split("\n"), ""]:
        if line and KEYWORD_LINE.match(line):
            run += line.split(", ")
            continue
        out += sorted(run)
        run = []
        out.append(line)
    return "\n".join(out[:-1])


def join_spell_paragraphs(text: str, context: Context) -> str:
    """Joins an instant's or sorcery's paragraphs, other than keyword lines, into one: they are
    one spell ability (CR 113.3a), and Oracle breaks them for reading, putting a closing "Draw
    a card." on its own line on recent cards. On a spell, "Return target spell to its owner's
    hand.\nDraw a card." becomes one paragraph."""
    if not context.spell:
        return text
    out: list[str] = []
    for line in text.split("\n"):
        joins = out and not KEYWORD_LINE.match(line) and not KEYWORD_LINE.match(out[-1])
        if joins:
            out[-1] += " " + line
        else:
            out.append(line)
    return "\n".join(out)


# "Creature spell or planeswalker spell": two kinds of spell, each with its own noun.
SPELL_PAIR: re.Pattern[str] = re.compile(r"\b(\w+) spell or (\w+) spell\b")


def share_spell_noun(text: str, context: Context) -> str:
    """Writes two kinds of spell with one "spell": Oracle says "target instant or sorcery
    spell" on most cards and "target creature spell or planeswalker spell" on some, for the
    same set of spells, and the renderer says the first. "Choose up to one target creature
    spell or planeswalker spell" becomes "... target creature or planeswalker spell"."""
    return SPELL_PAIR.sub(r"\1 or \2 spell", text)


# "Until end of turn," at the start of a sentence: at the start of the text, a line, or after
# an ability's cost or another sentence.
LEADING_DURATION: re.Pattern[str] = re.compile(r"(^|\n|[.:] )[Uu]ntil end of turn, ")


def trail_duration(text: str, context: Context) -> str:
    """Moves "until end of turn" from the start of a sentence to its end: Oracle writes
    "Until end of turn, creatures you control gain ..." on some cards and "... until end of
    turn" on most, and the renderer says the second. Both name the same duration of one
    continuous effect (CR 611.2a). The sentence ends at its first period outside quotation
    marks, so a quoted ability it grants stays whole. "Until end of turn, creatures you control
    gain "When this creature dies, draw a card."" becomes "creatures you control gain "When
    this creature dies, draw a card." until end of turn."""
    out: list[str] = []
    at = 0
    while match := LEADING_DURATION.search(text, at):
        out.append(text[at : match.start()] + match.group(1))
        quoted = False
        end = match.end()
        tail = ""
        while end < len(text) and text[end] != "\n":
            if text[end] == '"':
                quoted = not quoted
                if not quoted and text[end - 1] == ".":
                    # A quoted ability that ends the sentence: its period is inside the quote.
                    end += 1
                    tail = "."
                    break
            elif text[end] == "." and not quoted:
                break
            end += 1
        if not tail and (end >= len(text) or text[end] != "."):
            # No sentence end to move it to: leave the sentence as Oracle wrote it.
            out.append(text[match.start() + len(match.group(1)) : end])
        else:
            out.append(text[match.end() : end] + " until end of turn" + tail)
        at = end
    return "".join(out) + text[at:]


# "Tap target creature. Put a stun counter on it."
TAP_THEN_COUNTERS: re.Pattern[str] = re.compile(
    r"\b([Tt]ap (?:up to one )?(?:another |other )?target [^.\n]+)\. "
    r"Put ([^.\n]+ counters?) on it\b"
)


def join_tap_and_counters(text: str, context: Context) -> str:
    """Joins tapping one target and putting counters on it into one sentence: Oracle says "Tap
    target creature and put a stun counter on it" on most cards and "Tap target creature. Put
    two stun counters on it." on some, for the same two instructions in the same order, and
    the renderer says the second."""
    return TAP_THEN_COUNTERS.sub(r"\1 and put \2 on it", text)


# "Gets +1/+1 until end of turn for each creature you control"
DURATION_THEN_COUNT: re.Pattern[str] = re.compile(
    r"\b(gets? [+-]\w+/[+-]\w+) until end of turn (for each [^.,\"\n]+)"
)


def put_count_before_duration(text: str, context: Context) -> str:
    """Moves "until end of turn" after what a bonus counts: Oracle says "gets +1/+1 until end
    of turn for each creature you control" on most cards and "gets +1/+1 for each permanent
    card in your graveyard until end of turn" on some, and the renderer says the first. Both
    become "gets +1/+1 for each creature you control until end of turn"."""
    return DURATION_THEN_COUNT.sub(r"\1 \2 until end of turn", text)


# "You gain 2 life. Create a Lander token."
LIFE_THEN_TOKENS: re.Pattern[str] = re.compile(
    r"\b([Yy]ou gain \w+ life)\. [Cc]reate "
)


def join_life_and_tokens(text: str, context: Context) -> str:
    """Joins gaining life and creating tokens into one sentence: Oracle says "you gain 3 life
    and create two tokens" on some cards and "You gain 2 life. Create a token." on others, for
    the same two instructions in the same order, and the renderer says the first."""
    return LIFE_THEN_TOKENS.sub(r"\1 and create ", text)


# "there's a Lesson card in your graveyard"
ONE_CARD_IN_GRAVEYARD: re.Pattern[str] = re.compile(
    r"\bthere(?:'s| is) an? ((?:(?!\bcard\b)[^.,\n])*)card in your graveyard\b"
)


def count_one_card_in_graveyard(text: str, context: Context) -> str:
    """Oracle says "there's a Lesson card in your graveyard" on some cards and "there are one
    or more" cards on others, for the same count of at least one. The renderer says the
    second."""
    return ONE_CARD_IN_GRAVEYARD.sub(
        r"there are one or more \1cards in your graveyard", text
    )


EARTHBEND_COUNT: re.Pattern[str] = re.compile(
    r"\b([Ee]arthbend) X, where X is the number of\b"
)


def inline_earthbend_count(text: str, context: Context) -> str:
    """Uses the count directly when earthbend is the only instruction that reads X."""
    return "\n".join(
        (
            EARTHBEND_COUNT.sub(r"\1 the number of", line)
            if len(re.findall(r"\bX\b", line)) == 2
            else line
        )
        for line in text.split("\n")
    )


# "If you've gained 3 or more life this turn", up to the end of the turn it speaks of.
THIS_TURN = r"(?=[^.,\"\n]* this turn\b)"
IF_YOU = r"\b([Ii]f|[Aa]s long as|[Uu]nless) you"


def unify_turn_history(text: str, context: Context) -> str:
    """Writes one tense for what you did this turn: Oracle asks "if you gained 3 or more life
    this turn" on some cards and "if you've gained" on others, for the same life, and the same of
    life lost, permanents sacrificed and cards drawn. "If you sacrificed one or more permanents"
    is the same question as "if you sacrificed a permanent". The renderer says "you've drawn",
    "you gained", "you lost" and "you sacrificed a permanent"."""
    text = re.sub(
        rf"{IF_YOU}'ve (gained|lost|sacrificed)\b{THIS_TURN}", r"\1 you \2", text
    )
    text = re.sub(rf"{IF_YOU} drew\b{THIS_TURN}", r"\1 you've drawn", text)
    return re.sub(
        rf"{IF_YOU} sacrificed one or more permanents\b{THIS_TURN}",
        r"\1 you sacrificed a permanent",
        text,
    )


COUNTERS_ON_SELF: re.Pattern[str] = re.compile(
    r"\bthere are ((?:exactly )?(?!no\b)[\w-]+(?: or (?:more|fewer))? [^ .,]+ counters) on ~(?!')"
)


def say_what_self_has(text: str, context: Context) -> str:
    """Oracle says "~ has three or more quest counters on it" on some cards and "there are three
    or more quest counters on ~" on others. This writes the first."""
    return COUNTERS_ON_SELF.sub(r"~ has \1 on it", text)


# "As long as you control an artifact, ~ gets +2/+0.": one condition, then what it allows, with
# no quoted ability, whose own periods would end the sentence early.
LEADING_CONDITION: re.Pattern[str] = re.compile(
    r"^as long as ([^.,\"\n]+), ([^.\"\n]+)\.", flags=re.M | re.I
)


def trail_condition(text: str, context: Context) -> str:
    """Moves an "as long as" from the start of a static ability to its end: Oracle prints both
    "As long as you control an artifact, ~ has flying" and "~ has flying as long as you control
    an artifact", for the same effect (CR 611.3a). Where the condition names the card, "it"
    goes with the second mention: "As long as ~ is untapped, it has flying" becomes "~ has flying
    as long as it is untapped"."""

    def trail(match: re.Match[str]) -> str:
        condition, effect = match.groups()
        if re.match(r"~ ", condition):
            condition = "it" + condition[1:]
            effect = re.sub(r"^it's ", "~ is ", effect)
            effect = re.sub(r"^it ", "~ ", effect)
        return f"{effect} as long as {condition}."

    return LEADING_CONDITION.sub(trail, text)


# "Each creature you control with a +1/+1 counter on it has", at the start of an ability.
EACH_YOU_CONTROL: re.Pattern[str] = re.compile(
    r"^each ([^.,\"\n]+?) you control((?: with [^.,\"\n]+?)?) (has|gets|can't) ",
    flags=re.M | re.I,
)


def plural(noun: str) -> str:
    """The plural of a card type or subtype, formed as `words::plural` in the renderer does."""
    if noun in ("Equipment", "Fish", "Sheep", "Elk", "Plains", "Eldrazi"):
        return noun
    if noun in ("Elf", "Dwarf", "Wolf"):
        return noun[:-1] + "ves"
    if re.search(r"[^aeiou]y$", noun, flags=re.I):
        return noun[:-1] + "ies"
    return noun + ("es" if re.search(r"(?:s|ch|sh)$", noun) else "s")


def pluralize_each(text: str, context: Context) -> str:
    """Writes "each" permanent you control in the plural: Oracle says both "Each land and Ally
    you control has" and "Creatures and enchantments you control have" of an ability it gives
    to every one of them, and the renderer says the second."""

    def several(match: re.Match[str]) -> str:
        nouns, quality, verb = match.groups()
        nouns = " and ".join(plural(noun) for noun in nouns.split(" and "))
        quality = re.sub(r"\ban? (\S+ )?counter on it$", r"\1counters on them", quality)
        verb = {"has": "have", "gets": "get"}.get(verb, verb)
        return f"{nouns} you control{quality} {verb} "

    return EACH_YOU_CONTROL.sub(several, text)


Normalization = Callable[[str, Context], str]

# The normalizations, in the order they run.
NORMALIZATIONS: list[Normalization] = [
    strip_reminder_text,
    unify_punctuation,
    unify_whitespace,
    strip_loyalty_brackets,
    strip_raid_word,
    unify_self_reference,
    unify_token_ability,
    unify_nonlegendary_copy,
    neuter_pronouns,
    drop_implied_control,
    share_spell_noun,
    trail_duration,
    put_count_before_duration,
    join_tap_and_counters,
    join_life_and_tokens,
    count_one_card_in_graveyard,
    inline_earthbend_count,
    unify_turn_history,
    say_what_self_has,
    trail_condition,
    pluralize_each,
    sort_mana_choices,
    unify_mana_symbols,
    lower_sentence_starts,
    join_spell_paragraphs,
    sort_keyword_lines,
]


def normalize(text: str, context: Context) -> str:
    for step in NORMALIZATIONS:
        text = step(text, context)
    return text


def words(paragraph: str) -> list[str]:
    """The paragraph's words, each punctuation mark a word of its own."""
    return re.findall(r"\{[^}]*\}|[\w'+/~-]+|[^\w\s]", paragraph)


def word_diff(oracle: str, rendered: str) -> tuple[str, list[str]]:
    """`oracle` and `rendered` as one line with `[-removed-]` and `{+added+}` runs, and each
    run as a cause: `'removed' -> 'added'`."""
    a, b = words(oracle), words(rendered)
    out: list[str] = []
    causes: list[str] = []
    for op, i1, i2, j1, j2 in difflib.SequenceMatcher(
        a=a, b=b, autojunk=False
    ).get_opcodes():
        if op == "equal":
            out += a[i1:i2]
            continue
        old, new = " ".join(a[i1:i2]), " ".join(b[j1:j2])
        if old:
            out.append(f"[-{old}-]")
        if new:
            out.append(f"{{+{new}+}}")
        causes.append(f"{old!r} -> {new!r}")
    return " ".join(out), causes


@dataclass(frozen=True)
class Diff:
    """A card's comparison: the paragraphs that differ, as lines to print, and their causes."""

    lines: list[str]
    causes: list[str]
    # Each line's paragraphs after normalization, Oracle's and the rendered one, "" where one
    # side has none.
    pairs: list[tuple[str, str]] = field(default_factory=list)

    @property
    def matches(self) -> bool:
        return not self.lines


def compare(card_name: str, oracle: list[Face], rendered: list[Face]) -> Diff:
    """Compares each face of `oracle` with the rendered face of its name, paragraph by
    paragraph."""
    by_name = {f.name: f.text for f in rendered}
    lines: list[str] = []
    causes: list[str] = []
    pairs: list[tuple[str, str]] = []
    for face in oracle:
        if face.name not in by_name:
            lines.append(f"{face.name}: no rendered face")
            causes.append("no rendered face")
            pairs.append(("no rendered face", ""))
            continue
        context = context_of(
            card_name, [f.name for f in oracle], face.spell, legendary=face.legendary
        )
        a = normalize(face.text, context).split("\n")
        b = normalize(by_name[face.name], context).split("\n")
        a, b = [p for p in a if p], [p for p in b if p]
        for op, i1, i2, j1, j2 in difflib.SequenceMatcher(
            a=a, b=b, autojunk=False
        ).get_opcodes():
            if op == "equal":
                continue
            olds, news = a[i1:i2], b[j1:j2]
            # Pair the differing paragraphs in order; the rest are missing or extra.
            for k in range(max(len(olds), len(news))):
                old = olds[k] if k < len(olds) else ""
                new = news[k] if k < len(news) else ""
                shown, found = word_diff(old, new)
                lines.append(f"{face.name}: {shown}")
                causes += found
                pairs.append((old, new))
    return Diff(lines, causes, pairs)


def oracle_faces(record: Json) -> list[Face]:
    """The card's faces from the card store, each with its Oracle text."""
    return [
        Face(
            str(f["name"]),
            str(f.get("oracle_text", "")),
            bool(re.search(r"\b(?:Instant|Sorcery)\b", str(f.get("type_line", "")))),
            legendary=bool(re.search(r"\bLegendary\b", str(f.get("type_line", "")))),
        )
        for f in cast(list[Json], record["faces"])
    ]


Rendered = list[tuple[str, list[Face]]]


def render_command(names: list[str]) -> list[str]:
    """The command that prints each named card's rendered faces as a line of JSON, or every
    card written in a file's when `names` is empty. A double-faced card may be named as the
    store names it, "Front // Back"; its line names it by its front face, as Vellum does.
    """
    return [
        "cargo",
        "run",
        "--quiet",
        "-p",
        "vellum_cards",
        "--features",
        "scenarios",
        "--bin",
        "vellum_scenario",
        "--",
        "render",
        "--json",
        *names,
    ]


def parse(result: subprocess.CompletedProcess[str]) -> Rendered | str:
    """What `render_command` printed: each card's Vellum name and rendered faces, in the order
    named; else the error it printed."""
    if result.returncode != 0:
        return (
            result.stderr or result.stdout
        ).strip() or "vellum_scenario render failed"
    out: Rendered = []
    for line in result.stdout.splitlines():
        entry = cast(Json, json.loads(line))
        faces = [
            Face(str(f["name"]), str(f["text"]))
            for f in cast(list[Json], entry["faces"])
        ]
        out.append((str(entry["name"]), faces))
    return out


def test_build_binary() -> Path | str:
    """The `vellum_scenario` binary built by `cargo test <scope> --no-run` over the whole
    workspace (`workspace.BUILD_SCOPE`), or the error cargo printed. That command unifies the
    features of every package and their dev-dependencies, as the workspace's tests build
    them. `render_command` builds `vellum_cards` alone with only `scenarios`, a different
    feature set, so building it that way compiled the card crate and its binary a second time
    (about 20 s under load). The same `cargo test` command finds the binary already built.
    """
    scope = workspace.BUILD_SCOPE
    run = subprocess.run(
        ["cargo", "test", "--locked", *scope, "--no-run", "--message-format=json"],
        cwd=paths.ENGINE,
        env=paths.run_env(),
        capture_output=True,
        text=True,
        check=False,
    )
    if run.returncode != 0:
        return run.stderr.strip() or "cargo test --no-run failed"
    for line in run.stdout.splitlines():
        try:
            message = json.loads(line)
        except ValueError:
            continue
        target = message.get("target", {})
        if (
            message.get("reason") == "compiler-artifact"
            and target.get("name") == "vellum_scenario"
            and "bin" in target.get("kind", [])
            and not message.get("profile", {}).get("test")
            and message.get("executable")
        ):
            return Path(message["executable"])
    return "cargo test --no-run built no vellum_scenario binary"


def rendered(names: list[str], binary: Path | None = None) -> Rendered | str:
    """Runs `render_command` on `names`, or `binary`'s `render --json` when given, and parses
    what it printed."""
    command = (
        [str(binary), "render", "--json", *names] if binary else render_command(names)
    )
    return parse(
        subprocess.run(
            command,
            cwd=paths.ENGINE,
            env=paths.run_env(),
            capture_output=True,
            text=True,
            check=False,
        )
    )


# What renders cards for `run`: `rendered`, which tests replace.
Renderer = Callable[[list[str]], Rendered | str]


def report(name: str, faces: list[Face], diff: Diff) -> str:
    """A card's rendered text, then `match` or its differing paragraphs."""
    text = "\n".join(f"{f.name}\n{f.text}" for f in faces)
    verdict = "match" if diff.matches else "mismatch:\n" + "\n".join(diff.lines)
    return f"== {name}\n{text}\n-- {verdict}"


def run(
    args: argparse.Namespace,
    sources: card.Sources = card.Sources(),
    render: Renderer = rendered,
) -> int:
    with card_store.Store(sources.store) as store:
        records: list[Json] = []
        for asked in cast(list[str], args.names):
            found = card.find(asked, store)
            if isinstance(found, str):
                print(f"card render: {found}", file=sys.stderr)
                return 1
            records.append(found)
        if not args.all and not records:
            print("card render: name a card or pass --all", file=sys.stderr)
            return 1
        texts = render([str(r["name"]) for r in records])
        if isinstance(texts, str):
            print(f"card render: {texts}", file=sys.stderr)
            return 1
        if args.all:
            records = [cast(Json, store.card(n)) for n, _ in texts]
    diffs: dict[str, Diff] = {}
    for record, (_, faces) in zip(records, texts, strict=True):
        name = str(record["name"])
        diffs[name] = compare(name, oracle_faces(record), faces)
        if not args.all:
            print(report(name, faces, diffs[name]))
    matched = sum(d.matches for d in diffs.values())
    if args.all:
        print(f"{matched} of {len(diffs)} cards match their Oracle text")
        groups: dict[str, list[str]] = {}
        for name, diff in diffs.items():
            for cause in dict.fromkeys(diff.causes):
                groups.setdefault(cause, []).append(name)
        for cause, names in sorted(groups.items(), key=lambda g: (-len(g[1]), g[0])):
            print(f"{cause}: {', '.join(names)}")
        for name, diff in diffs.items():
            if not diff.matches:
                print(f"== {name}\n" + "\n".join(diff.lines))
    return 0 if matched == len(diffs) else 1


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = commands.add_parser(
        "render",
        help="the card's rendered rules text and its diff against its Oracle text",
    )
    p.add_argument("names", nargs="*", help="the cards' names or slugs")
    p.add_argument(
        "--all",
        action="store_true",
        help="every card written in a file: the match rate and the mismatches by cause",
    )
    p.set_defaults(func=run)

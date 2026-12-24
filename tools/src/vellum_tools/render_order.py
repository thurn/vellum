"""Normalizations of `render_diff` for one clause that Oracle text writes at either end of a
sentence: a condition, a time, or "instead". Each rewrites both texts to one form, and only where
both orders mean the same."""

from __future__ import annotations

import re
from typing import TYPE_CHECKING

from .render_amounts import (
    bonus_before_keyword,
    count_cost_change,
    count_mana,
    count_one_side,
    count_tokens_last,
    say_the_amount,
    share_where_x,
)

if TYPE_CHECKING:
    from collections.abc import Callable

    from .render_diff import Context

# "At end of combat, destroy it", after what made the delayed ability.
TIME_FIRST: re.Pattern[str] = re.compile(
    r"(?<=[,.:] )(at end of combat|at the beginning of the next end step), ([^.\"\n]+?)(?=\.|$)",
    flags=re.M | re.I,
)


def trail_time(text: str, context: Context) -> str:
    """Writes when a delayed ability (CR 603.7) happens after what it does: Oracle says "at end
    of combat, destroy it" on some cards and "destroy it at end of combat" on others."""
    return TIME_FIRST.sub(lambda m: f"{m[2]} {m[1].lower()}", text)


def trail_instead(text: str, context: Context) -> str:
    """Writes "instead" at the end of its sentence: "if it was kicked, instead draw three
    cards" and "... draw three cards instead" are one replacement (CR 614.1a)."""
    return re.sub(
        r"\b(if [^,.\"\n]+, )instead ([^.\"\n]+)", r"\1\2 instead", text, flags=re.I
    )


# "If [condition], [this]. Otherwise, [that]." of one sentence each.
EITHER: re.Pattern[str] = re.compile(
    r"(?P<lead>^(?:[^\n\"]*?, )?)if (?P<when>[^,.\"\n]+), (?P<then>[^.\"\n]+)\. "
    r"otherwise, (?P<else>[^.\"\n]+)\.$",
    flags=re.M | re.I,
)


def say_instead_for_otherwise(text: str, context: Context) -> str:
    """Writes "If [condition], [A]. Otherwise, [B]." of two forms of one instruction as "[B].
    If [condition], [A] instead.", which Oracle says of the same choice. Only where A and B
    begin with the same verb or subject, so that "instead" replaces what B does."""

    def instead(match: re.Match[str]) -> str:
        then, other = match["then"], match["else"]
        first, second = then.split(), other.split()
        # "Target player mills ten cards. Otherwise, that player mills three cards.": the
        # sentence that comes first names the target.
        if first[:1] == ["target"] and second[:1] == ["that"]:
            then, other = (
                " ".join(["that", *first[1:]]),
                " ".join(["target", *second[1:]]),
            )
        elif first[:1] != second[:1] and "mana was spent" not in match["when"]:
            return match[0]
        return f"{match['lead']}{other}. if {match['when']}, {then} instead."

    return EITHER.sub(instead, text)


def say_one_condition(text: str, context: Context) -> str:
    """Writes one form of conditions that Oracle words two ways: five or more mana spent, a
    full party (CR 700.8a: four creatures in it), and "unless you control X" or "if you control
    no Xs" for "if you don't control an X"."""
    text = re.sub(
        r"\bat least (\w+) mana was spent to cast it\b",
        r"\1 or more mana was spent to cast that spell",
        text,
        flags=re.I,
    )
    text = re.sub(
        r"\bthe number of creatures in your party is at least 4\b",
        "you have a full party",
        text,
        flags=re.I,
    )
    text = re.sub(r"\bunless you control\b", "if you don't control", text, flags=re.I)
    text = re.sub(
        r"\bunless you attacked this turn\b",
        "if you didn't attack this turn",
        text,
        flags=re.I,
    )
    text = re.sub(
        r"\bif you control no (\w+?)s\b",
        lambda m: (
            f"if you don't control {'an' if m[1][0] in 'AEIOUaeiou' else 'a'} {m[1]}"
        ),
        text,
        flags=re.I,
    )
    text = re.sub(
        r"(\bif you have a full party, )it (?=deals )", r"\1~ ", text, flags=re.I
    )
    text = re.sub(
        r"(\bcast ~ from your graveyard) as long as\b", r"\1 if", text, flags=re.I
    )
    return re.sub(
        r"(\btarget creature\b[^.\"\n]*?) if that creature is (\w+)\b",
        r"\1 if it's \2",
        text,
        flags=re.I,
    )


def trail_if(text: str, context: Context) -> str:
    """Writes the "if" of an activated ability, a modal choice or a cost change after what it
    allows: "{2}: draw a card if you have no cards in hand". None of these can have an
    intervening "if" (CR 603.4), so both orders ask as the instruction is carried out. A
    triggered ability's "if" is left where it stands."""
    text = re.sub(
        r"^((?:• |[^\n\"]*?\{[^\n\"]*?: ))if ([^,.\"\n]+), (draw a card)\.",
        lambda m: f"{m[1]}{m[3].capitalize()} if {m[2]}.",
        text,
        flags=re.M | re.I,
    )
    return re.sub(
        r"^if ([^,.\"\n]+), (~ costs \{[^}]+\} less to cast)\.",
        r"\2 if \1.",
        text,
        flags=re.M | re.I,
    )


ONLY_WHEN = r"(during your upkeep|during your turn|once each turn|as a sorcery)"


# A cost change of the card itself, and the line of a face-down keyword.
LEADING_LINE: re.Pattern[str] = re.compile(
    r"(?:[\w' ]+ ?[—-] ?)?~ costs \{[^}]+\} less to cast\b|(?:mega)?morph \{",
    flags=re.I,
)


def lead_with_costs(text: str, context: Context) -> str:
    """Puts the lines of a card's own cost change and of morph first: the order of a card's
    paragraphs of abilities says nothing about what they do (CR 113.2c), and Oracle text puts
    these before the others."""
    return "\n".join(
        sorted(text.split("\n"), key=lambda line: not LEADING_LINE.match(line))
    )


def order_activation_limits(text: str, context: Context) -> str:
    """Writes two limits on activating as "activate only if [condition] and only [when]": each
    must hold (CR 602.5b), so their order says nothing."""
    text = re.sub(
        rf"\bactivate only {ONLY_WHEN} and only if ([^.\"\n]+)",
        r"activate only if \2 and only \1",
        text,
        flags=re.I,
    )
    text = re.sub(
        rf"\bactivate only {ONLY_WHEN}\. activate only if ([^.\"\n]+)",
        r"activate only if \2 and only \1",
        text,
        flags=re.I,
    )
    text = re.sub(
        r"\b(activate only if [^.\"\n]+?) and it's during your upkeep\b",
        r"\1 and only during your upkeep",
        text,
        flags=re.I,
    )
    return re.sub(
        r"\ban opponent controls a creature with flying\b",
        "there are one or more creatures your opponents control with flying",
        text,
        flags=re.I,
    )


def trail_your_turn(text: str, context: Context) -> str:
    """Writes a static ability's "during your turn," as "as long as it's your turn" after what
    it does (CR 611.3a)."""
    if context.spell:
        return text

    def trail(match: re.Match[str]) -> str:
        also = f" and {match[1]}" if match[1] else ""
        return f"{match[2]} as long as it's your turn{also}."

    return re.sub(
        r"^during your turn, (?:as long as ([^,.\"\n]+), )?((?!you may )[^.\"\n]+)\.",
        trail,
        text,
        flags=re.M | re.I,
    )


def say_whenever(text: str, context: Context) -> str:
    """Writes a permanent's triggered ability that begins "When" with "Whenever": the two words
    introduce the same trigger (CR 603.1). A sentence about "this turn" keeps its word, since
    there "when" and "whenever" say how often a delayed ability triggers."""
    if context.spell:
        return text
    return re.sub(
        r"^((?:[\w' ]+ ?[—-] ?)?)when (?![^.\n]*\bthis turn\b)",
        r"\1whenever ",
        text,
        flags=re.M | re.I,
    )


def drop_idle_words(text: str, context: Context) -> str:
    """Removes words that change nothing: "also" of a second bonus or discard, "of their
    choice" of a sacrifice, which its player always chooses (CR 701.21a), and "total" of a
    count over all graveyards."""
    text = re.sub(
        r"\b(it|each opponent|you control) also (gets|gains?|discards)\b",
        r"\1 \2",
        text,
        flags=re.I,
    )
    text = re.sub(
        r"(\bsacrifices an? [^.,\"\n]+?) of their choice\b", r"\1", text, flags=re.I
    )
    return re.sub(r"\bcards total in all graveyards\b", "cards in all graveyards", text)


def join_bonus_and_gain(text: str, context: Context) -> str:
    """Joins a target's bonus and what it gains until end of turn into one sentence: "gets +1/+1
    until end of turn. It gains flying until end of turn." is "gets +1/+1 and gains flying until
    end of turn"."""
    return re.sub(
        r"(\bgets [+-]\w+/[+-]\w+) until end of turn\. it (gains [^.\"\n]+ until end of turn)",
        r"\1 and \2",
        text,
        flags=re.I,
    )


def drop_doubled_duration(text: str, context: Context) -> str:
    """Removes "until end of turn," before "whenever ... this turn": the ability already lasts
    for this turn (CR 603.7b)."""
    return re.sub(
        r"\buntil end of turn, (?=whenever [^.\n]* this turn,)", "", text, flags=re.I
    )


# "Until end of turn," at the start of a sentence: at the start of the text, a line, or after
# an ability's cost or another sentence.
LEADING_DURATION: re.Pattern[str] = re.compile(r"(^|\n|[.:,] )[Uu]ntil end of turn, ")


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


# "As long as you control an artifact, ~ gets +2/+0.": one condition, then what it allows, with
# no quoted ability, whose own periods would end the sentence early.
# It may follow an ability word, or open a quoted ability.
LEADING_CONDITION: re.Pattern[str] = re.compile(
    r"(^(?:[\w' ]+ ?[—-] ?)?|(?<=\"))as long as ([^.,\"\n]+), ([^.\"\n]+)\.",
    flags=re.M | re.I,
)


def trail_condition(text: str, context: Context) -> str:
    """Moves an "as long as" from the start of a static ability to its end: Oracle prints both
    "As long as you control an artifact, ~ has flying" and "~ has flying as long as you control
    an artifact", for the same effect (CR 611.3a). Where the condition names the card, "it"
    goes with the second mention: "As long as ~ is untapped, it has flying" becomes "~ has flying
    as long as it's untapped"."""

    def trail(match: re.Match[str]) -> str:
        lead, condition, effect = match.groups()
        if re.match(r"~ ", condition):
            condition = re.sub(r"^it is ", "it's ", "it" + condition[1:])
            effect = re.sub(r"^it's ", "~ is ", effect)
            effect = re.sub(r"^it ", "~ ", effect)
        return f"{lead}{effect} as long as {condition}."

    return LEADING_CONDITION.sub(trail, text)


# What only the comparison of a card's text reads as one. The drafter normalizes without these:
# it chooses a draft's wording marks by which of a card's words the draft says.
ONLY_COMPARED: frozenset[Callable[[str, Context], str]] = frozenset(
    {
        trail_your_turn,
        say_one_condition,
        trail_time,
        trail_instead,
        say_instead_for_otherwise,
        trail_if,
        order_activation_limits,
        drop_idle_words,
        say_whenever,
        drop_doubled_duration,
        join_bonus_and_gain,
        count_mana,
        count_cost_change,
        bonus_before_keyword,
        count_one_side,
        say_the_amount,
        count_tokens_last,
        share_where_x,
        lead_with_costs,
    }
)

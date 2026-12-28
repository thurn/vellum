"""Normalizations of `render_diff` for one amount that Oracle text writes as "for each", "where X
is" or "equal to". Each rewrites both texts to one form of the same number."""

from __future__ import annotations

import re
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

    from .render_diff import Context


def one_of(counted: str) -> str:
    """`counted` without the "s" that ends a word, so that "creatures you control" and
    "creature you control" compare equal."""
    return re.sub(r"(?<=[a-rt-z])(?<!\bthi)s\b", "", counted)


def of_lone_x(
    pattern: re.Pattern[str], rewrite: str | Callable[[re.Match[str]], str], text: str
) -> str:
    """`pattern` rewritten in each line whose only uses of X are one amount and its "where X
    is". A rewrite that drops the X would leave another use of it with no number."""
    return "\n".join(
        pattern.sub(rewrite, line) if len(re.findall(r"\bX\b", line)) == 2 else line
        for line in text.split("\n")
    )


def count_mana(text: str, context: Context) -> str:
    """Writes "add {R} for each X" as "add an amount of {R} equal to the number of X"."""

    def amount(match: re.Match[str]) -> str:
        return f"add an amount of {match[1]} equal to the number of {one_of(match[2])}"

    text = re.sub(
        r"\badd (\{\w\}) for each ([^.,\"\n]+)", amount, text, flags=re.IGNORECASE
    )
    return re.sub(
        r"\badd an amount of (\{\w\}) equal to the number of ([^.,\"\n]+)",
        amount,
        text,
        flags=re.IGNORECASE,
    )


def count_cost_change(text: str, context: Context) -> str:
    """Writes "costs {X} less to cast, where X is the number of creatures in your party" as
    "costs {1} less to cast for each creature in your party"."""

    def each(match: re.Match[str]) -> str:
        return f"{{1}} less to {match[1]} for each {one_of(match[2])}"

    text = of_lone_x(
        re.compile(
            r"\{X\} less to (cast|activate), where X is the number of ([^.,\"\n]+)",
            flags=re.IGNORECASE,
        ),
        each,
        text,
    )
    text = re.sub(
        r"\{1\} less to (cast|activate) for each ([^.,\"\n]+)",
        each,
        text,
        flags=re.IGNORECASE,
    )
    # Only what is on the battlefield attacks (CR 508.1a).
    return re.sub(
        r"(\bfor each (?:attacking creature|creature that attacked thi turn|creature that "
        r"attacked this turn)) on the battlefield\b",
        r"\1",
        text,
        flags=re.IGNORECASE,
    )


# "+X/+0 until end of turn, where X is the number of Slivers on the battlefield"
ONE_SIDE_X: re.Pattern[str] = re.compile(
    r"\+(X/\+0|0/\+X)( until end of turn)?, where X is the number of ([^.,\"\n]+?)"
    r"(?=\.|$| and (?:has|have|gains?)\b)",
    flags=re.MULTILINE,
)
ONE_SIDE_EACH: re.Pattern[str] = re.compile(
    r"\+(1/\+0|0/\+1) for each ([^.,\"\n]+?)( until end of turn)?"
    r"(?=\.|$| and (?:has|have|gains?)\b)",
    flags=re.MULTILINE,
)


def count_one_side(text: str, context: Context) -> str:
    """Writes a bonus to one of power and toughness, "+X/+0, where X is the number of ...", as
    "+1/+0 for each ...", and a falling side that stays at 0 as "-0"."""
    text = re.sub(r"-X/\+0\b", "-X/-0", text)
    text = re.sub(r"\+0/-X\b", "-0/-X", text)
    text = of_lone_x(
        ONE_SIDE_X,
        lambda m: f"+{m[1].replace('X', '1')} for each {one_of(m[3])}{m[2] or ''}",
        text,
    )
    return ONE_SIDE_EACH.sub(
        lambda m: f"+{m[1]} for each {one_of(m[2])}{m[3] or ''}", text
    )


def say_the_amount(text: str, context: Context) -> str:
    """Writes "incubate X, where X is its power" as "incubate its power", and so for the other
    instructions that take one number, and "draws X cards, where X is ..." as "draws cards
    equal to ..."."""
    text = of_lone_x(
        re.compile(
            r"\b(incubate|bolster|amass \w+) X, where X is (?=[^.\"\n])",
            flags=re.IGNORECASE,
        ),
        r"\1 ",
        text,
    )
    text = of_lone_x(
        re.compile(
            r"\b(mills|draws?) X cards, where X is ([^.,\"\n]+)", flags=re.IGNORECASE
        ),
        r"\1 cards equal to \2",
        text,
    )
    text = re.sub(
        r"\bgain X plus (\d+) life, where X is ",
        r"gain X life, where X is \1 plus ",
        text,
        flags=re.IGNORECASE,
    )
    text = re.sub(
        r"\bgain life equal to its power and draw cards equal to its power\b",
        "gain life and draw cards equal to its power",
        text,
        flags=re.IGNORECASE,
    )
    text = re.sub(
        r"\bsacrifice a creature for each creature you control\b",
        "sacrifice all creatures you control",
        text,
        flags=re.IGNORECASE,
    )
    return re.sub(
        r"\bsacrifices a number of permanents equal to the number of ([\w' ]+?) counters on ~",
        r"sacrifices a permanent for each \1 counter on ~",
        text,
        flags=re.IGNORECASE,
    )


def count_tokens_last(text: str, context: Context) -> str:
    """Writes "for each X, create a token" as "create a token for each X"."""

    def last(match: re.Match[str]) -> str:
        counted = re.sub(r"\bcounter on it\b", "counter on ~", match[1])
        return f"{match[2]} for each {counted}."

    return re.sub(
        r"(?<![^\n,.:] )\bfor each ([^,.\"\n]+), (create [^.\"\n]+)\.",
        last,
        text,
        flags=re.IGNORECASE,
    )


def share_where_x(text: str, context: Context) -> str:
    """Says "where X is" once after two instructions that use X: "you gain X life and each
    opponent loses X life, where X is ..." and "you gain X life, where X is .... Each opponent
    loses X life." take the same number."""

    def shared(match: re.Match[str]) -> str:
        second = match[2][0].lower() + match[2][1:]
        return f" and {second}{match[1]}."

    return re.sub(
        r"(, where X is [^.\"\n]+)\. (?:that player |~ )?"
        r"((?:each opponent loses|loses|put|deals) X [^.,\"\n]+|X damage to itself)\.",
        shared,
        re.sub(
            r"(\. )(?:that player (?=loses X\b)|~ deals (?=X damage to itself\b))",
            r"\1",
            text,
            flags=re.IGNORECASE,
        ),
        flags=re.IGNORECASE,
    )


def bonus_before_keyword(text: str, context: Context) -> str:
    """Writes "gains trample and gets +X/+0" as "gets +X/+0 and gains trample": one continuous
    effect does both (CR 611.2a)."""
    return re.sub(
        r"\b((?:gains?|has|have) [a-z][a-z ]*?) and (gets? [+-]X/[+-]\w+)\b",
        r"\2 and \1",
        text,
        flags=re.IGNORECASE,
    )
